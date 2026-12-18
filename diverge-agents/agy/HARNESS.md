# The `agy` harness — settled decisions

Operating rules and design decisions for `diverge-agents/agy`
(`diverge-agentic-loop-agy`), modeled on `diverge-agents/cc` and
`diverge-agents/codex`.

## 1. CLI installation & auto-update suppression

- `agy` is installed lazily at container startup via
  `https://antigravity.google/cli/install.sh` (`--skip-path --skip-aliases`)
  into `/root/.local/bin/agy`, memoized in a `OnceCell`.
- `AGY_CLI_DISABLE_AUTO_UPDATE=true` is set in both `Containerfile` and child
  process env so the CLI never spawns background self-updaters or trips
  `update.lock`.

## 2. Headless streaming protocol (`--input-format stream-json --output-format stream-json`)

- One `agy` subprocess serves a multi-turn Diverge `/run` + `/enqueue` session.
- Only `text` blocks are accepted by `agy --input-format stream-json`; images,
  audio, and binary resources are rejected upfront with `400 {"kind":"content",...}`
  both at `/run` and at `/enqueue` (and `prompt_modalities` is all `false`).
- `WRITER` holds `OpenWriter { stdin, pending_turns }`:
  - Initial `/run` sets `pending_turns = 1` and pushes `None` into `ECHOES`.
  - `POST /enqueue` locks `WRITER`, appends `Some(messages)` to `ECHOES`, writes
    the `{"event":"user",...}` NDJSON line, and increments `pending_turns`.
  - When `step_update` arrives with `step_type == "user_input"` and
    `state == "DONE"`, the reader pops from `ECHOES` and emits `user_parts` for
    any enqueued batch.
  - When `result` arrives, the reader decrements `pending_turns` under `WRITER`;
    when `pending_turns == 0`, `stdin` is dropped (`*WRITER = None`), triggering
    graceful exit (`0`) without racing late `/enqueue` requests.
- Tool calls in `step_update` (`step_type == "tool"`) mint UUID v4 call IDs
  keyed by `step_index`, stripping `diverge/` or `mcp__diverge__` prefixes on
  Diverge MCP tools.
- Cumulative token `usage` reported on `ResultPayload` is tracked as per-turn
  deltas in `Converter::record_usage_delta` (`diverge-sdk` `1.0.5` removed
  `UsageChunk` from `AgenticLoopChunk`).

## 3. Authentication & OAuth refresh persistence

- `Auth::GoogleOauth { files }` (primary): accepts base64-encoded files strictly
  under `.gemini/` or `.local/share/keyrings/`.
  - Before each run, `login::current` reads persisted rotated tokens from
    `agy_login` in `Database::Instance` (keyed by SHA-256 of canonical
    `auth.files` bytes) and writes them into `/root`.
  - `agy` runs under `dbus-run-session` with `gnome-keyring-daemon --unlock
    --components=secrets` so Linux Secret Service is active and unlocked headless.
  - After each run, `login::read_back` captures updated keyring/OAuth files and
    persists them via `login::keep`.
- `Auth::GeminiApiKey`: sets `modelProvider = "gemini"` in
  `/root/.gemini/antigravity-cli/settings.json` and exports `GEMINI_API_KEY`
  (plus optional `GOOGLE_GEMINI_BASE_URL`).
- `Auth::Adc`: writes `/root/.gemini/antigravity-cli/adc.json` and exports
  `AGY_ADC_AUTH=true`, `GOOGLE_APPLICATION_CREDENTIALS`, and optional
  `GOOGLE_CLOUD_QUOTA_PROJECT` / `GOOGLE_CLOUD_LOCATION`.
- `Auth::fmt::Debug` prints only the method name; credentials are never logged.

## 4. MCP & continuation

- `/root/.gemini/config/mcp_config.json` points `mcpServers.diverge.serverUrl`
  at `diverge_sdk::container_proxy::inside::mcp_url()`.
- `/root/.gemini/antigravity-cli/settings.json` pins
  `toolPermission = "always-proceed"`, `artifactReviewPolicy = "always-proceed"`,
  `enableTerminalSandbox = false`, and trusts `/`.
- `continuation.rs` snapshots `/root/.gemini/antigravity/conversations/<id>*`,
  `/root/.gemini/antigravity/brain/<id>/**`, and
  `/root/.gemini/antigravity-cli/cache/last_conversations.json` into the
  `continuation` table in `Database::Instance`, restoring them before launching
  `agy --conversation <id>`.
