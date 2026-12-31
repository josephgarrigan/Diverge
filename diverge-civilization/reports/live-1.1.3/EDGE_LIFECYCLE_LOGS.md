# Live 1.1.3: container lifecycle, messages, MCP, logs

Everything here comes from reading the source on `1-1-13-bug-fixes`. Nothing was run, so every bug below is suspected
until a live test shows it.

Path prefixes used below:

| Short | Directory |
|---|---|
| `civ/` | `diverge-civilization/src/` |
| `proxy/` | `diverge-container-proxy/src/` |
| `prov/` | `diverge-provider/src/` |
| `sdk/` | `diverge-sdk-rs/src/` |
| `spec/` | `diverge-specification/1.1.3/02_Images/` |
| `skill/` | `diverge-skills/` |

Three facts that shape the tests:

- **The provider stops a container by killing it**: `podman rm --force --time 0` (`prov/host/container_deployer/container.rs:52`).
  A program never sees SIGTERM. The time between "told to stop" and "gone" is podman's own, so any race in that window
  has to be hit by repetition, or by slowing podman down.
- **The records' and the logs' pools have 8 connections each and set no acquire timeout** (`civ/store/store.rs:14-17, 55-65`),
  so sqlx's default applies (30 s, from memory of sqlx; confirm in L70).
- **Start, register and stop have no timeouts anywhere**, which is a decision of the project. Bugs 1 and 2 are not about a
  missing timeout. They are about a wait that nothing, not even a delete, can end.

---

# Suspected bugs

## 1. A container whose program never answers `/register` cannot be stopped by anything but the provider

**Confidence: high on the code. Severity: high.**

Trace:
- The proxy's `POST /register` has no timeout (`proxy/program/register.rs`, `proxy/program/upstream.rs`). The same goes for asking a tool's server its name (`proxy/begin/tools.rs`, `tool::name`).
- The provider awaits that begin inside `setup::prepare` (`prov/protocol/endpoints/containers/run/setup.rs:144`). It watches the scope's end only later, in `serve` (`.../run/serve/serve.rs:55`), which is reached after the id is out (`.../run/handler.rs:74, 120`).
- When the connection drops, the provider drains its scopes and never aborts them (`prov/protocol/handle.rs:287-295`). The handler is still inside `prepare`, so the container stays even after the civilization is gone.
- On the civilization the start runs in a task of its own that nobody can cancel (`civ/containers/start.rs:36-63`), holding the agent's start lock (`:39`). The deleted-while-starting check comes only after the run is up (`:278-295`).
- `agents delete` does not take the start lock and does not see the start (`civ/serve/agents/delete.rs`), so it answers `deleted` and the container lives on, with its memory and disk reservation.
- `agents attach` and `agents detach` do take the lock (`civ/serve/agents/attach.rs:71`, `detach.rs:67`), so they hang too.

Repro: L10, L11, L12.

## 2. An enqueue that the provider cannot read leaves a hole in the index, and the agent takes no message again in that run

**Confidence: high on the hole's effect, medium-high that a client can cause one. Severity: high, rare.**

Trace:
- The outbox pump takes the run's next `index` before sending, whatever then happens to the request (`civ/containers/message.rs:299-304`).
- A single chat message larger than the batch limit is still sent, alone (`message.rs:270-283`), and a decision is not measured at all. No admission rule measures the content either (`civ/serve/agents/message/mod.rs:67-92`).
- The enqueue wraps the content in more bytes than the client's request did (a 36-character key, `messages`, `index`), so a request just within 64 MiB becomes an enqueue just over it.
- The receiver refuses a value over `MAX_VALUE_SIZE` (`sdk/wire/decode.rs:105`), and the provider finishes that channel with nothing (`serve.rs:60-63`). The index never reaches the proxy.
- The proxy hands batches over strictly by index, and one ahead of its turn waits in `arrived` with no way out (`proxy/agent/driver.rs:190-198`).
- So the large message gets an error, as it should. Every later message to that run hangs. Each also holds `pending`, so the idle clock never stops the run (`civ/containers/idle.rs:23-27`).

Way out: the run has to end (`agents delete`, the container dying, a restart).

Repro: L33.

## 3. A tool that is being stopped for idleness is counted as up

**Confidence: high on the code; the window is the length of one `podman rm`. Severity: medium-high.**

Trace:
- `idle_tool` says the end under the gate, then tells the container to stop (`civ/containers/idle.rs:233-234`). The run stays in the live set until its stream ends.
- `use_tool` handles this: it claims the run, or waits until it is gone and starts another (`civ/containers/tools.rs:38-46`).
- Three other places take any live run without claiming it: `deploy::served` (`civ/containers/deploy/served.rs:68`), `mcp::running` (`civ/containers/mcp/merge.rs:79-82`) and `deploy::tool::start` (`civ/containers/deploy/tool.rs:59-61`).
- So a message delivered in the window starts a loop with a tool that is going down, against rule 4 of the pump, "No loop begins with a tool the agent is served down" (`message.rs:183-192`). A call in the window is interrupted.
- The tool is not brought back while held, because the end was expected (`civ/containers/revive.rs:44-46`). The next call or message brings it back.

Repro: L18 and L19.

## 4. Runs that start while the civilization stops are missed by `stop_all`

**Confidence: high on the code. Severity: medium.**

Trace:
- `stop_all` reads the live runs once and stops them, agents first and then tools (`civ/containers/stop.rs:157-169`). Nothing marks the civilization as stopping for `containers::agent`, `deploy::tool` or the outbox pump.
- WebSocket sessions are not drained: they "live in detached tasks and end with the process" (`civ/serve/listen.rs`, doc of `listen`). New messages are still admitted during the stop.
- A start already under way is not in the live set yet, and its task goes on. Eager supervisors are aborted, but a start they spawned is not (`civ/containers/eager/stop_all.rs`, `start.rs:38`).
- A message waiting in an outbox when its agent is stopped starts that agent again.

Effect: after a clean stop, a log can end in `deployed` with no `undeployed`, and the next start closes it as `civilization_died` instead of `civilization_stopped`.

Repro: L23.

## 5. An agent stops hearing an eager tool's notifications after that tool restarts by itself

**Confidence: high. Severity: medium.**

Trace:
- The relay of a tool's notifications ends with the tool's run, and the relay supervisor looks again only when the served set's `generation` changes (`civ/containers/mcp/merge.rs:509-516`).
- For a lazy tool, `revive` rule 6 bumps it (`civ/containers/revive.rs:67-74`). The eager supervisor never does (`civ/containers/eager/supervise.rs:57-67`).
- `running`'s fast path does not bump it either (`merge.rs:79-82`). Only the next message's `deploy::served` (`served.rs:88`) or a change of the set does.

Effect: `notifications/tools/list_changed`, progress and logging from the restarted tool are lost for the rest of the loop. Rule 4 of `notifications` says a relay is kept in step at "every start of a served tool's run" (`merge.rs:408-413`).

Repro: L46; L45 is the lazy control.

## 6. While a tool is being attached, every message, file operation and connect to that running agent waits

**Confidence: high on the code. It may be intended; the skill does not say it. Severity: medium.**

Trace:
- `attach` holds the agent's start lock to its end, including the tool's whole deploy: image pull, register, name (`civ/serve/agents/attach.rs:71` and rule 7).
- `containers::agent` takes the same lock before it looks for a live run (`civ/containers/start.rs:39-40`), and the outbox pump calls it for every batch.

Effect: one slow pull blocks a healthy agent. With bug 1, a tool that hangs at register blocks it for good. `skill/diverge-agents/SKILL.md` ("Giving and taking tools") says attach is allowed whatever the agent is doing and mentions no such wait.

Repro: L12 and L52.

## 7. A container that registers and then exits is restarted with no pause, forever

**Confidence: high on the behaviour; whether it is a bug is a design question. Severity: medium.**

Trace: `RETRY` (5 s) applies only to a start that fails. After a run that came up, all three supervisors loop at once: `civ/containers/eager/supervise.rs:61-68`, `civ/containers/eager/agent.rs` (`supervise_agent`, the `Ok(run)` arm), `civ/containers/revive.rs:61-76` for a held lazy tool.

Effect: the log grows by at least two entries per turn. They are not errors, so they do not coalesce, and the provider creates containers continuously.

Repro: L16 and L17.

## 8. Log entries that waited for Postgres are written only when some other log is written to

**Confidence: high; documented as rule 5 of `Live`. Severity: medium.**

Trace:
- Nothing runs on a timer. A pass begins only after another write lands (`civ/logs/live.rs:201-209, 343-357`).
- `logs list` and `logs size` do not flush (`civ/serve/logs/list/send.rs`, `civ/serve/logs/size.rs:32-53`).
- While Postgres is down each write waits for the pool holding the log's lock (`live.rs:212-216`), so every entry an agent streams can cost a full acquire timeout.

Effect: after recovery, a first `logs list` can miss the entries of the outage. The request's own `command` entry normally triggers the pass, so a second read should be whole.

Repro: L70 and L71.

## 9. Postgres being down at the first structured decision of a run ends the run

**Confidence: high; documented (`civ/containers/pump.rs:191-196`). Severity: medium-low.**

Trace: `numbered` flushes the log and reads the highest id, and its failure ends the run as `failed` (`pump.rs:197-210`, and `107-110` for a decision, `117-120` for an answer). Chat in the same outage only queues.

Repro: L72.

## 10. Progress goes to the wrong MCP client when two clients in one agent container use the same `progressToken`

**Confidence: medium-high on the code. Severity: low-medium.**

Trace: the proxy keeps calls in flight in one map keyed by the token alone (`proxy/inside/mcp/peers.rs:104, 111`, rule 6). Tokens are chosen by each client, and a client that counts from a small number repeats another's. The second call replaces the first, and whichever ends first removes the entry, after which progress is broadcast.

Repro: L48.

## 11. A cancel is not acted on while `logs list` sends history

**Confidence: high. Severity: low.**

Trace: rule 2 of the module says sending ends when the client cancels (`civ/serve/logs/list/mod.rs:13-15`). The cancel is read only while looking for `last` and while waiting for a new entry (`send.rs:57-60, 85-89`), not in `read_through` (`send.rs:103-139`). The wire may drop the frames of a cancelled scope; the reading goes on regardless.

Repro: L62.

## 12. Smaller suspicions

| # | What | Where | Confidence |
|---|---|---|---|
| 12a | An interrupted `resources/read` reaches the agent as a plain `invalid_params` with no `data.interrupted`, unlike a call. The read then goes on to the next served tool. | `civ/containers/mcp/merge.rs:342-350`, against `289-292` | high on the code; no rule promises it for reads |
| 12b | A tool session's log reader that fails to open is never tried again in that run, so the tool log keeps no `notification` for that agent | `civ/containers/tool_log.rs:103-127` | medium |
| 12c | An eager tool's `error` entry can be lost: its supervisor may take the run down, aborting the pump, before the pump notes the failure | `civ/containers/eager/supervise.rs:65-67`, `stop.rs:137`, `pump_tool.rs:55-59` | low-medium |
| 12d | An eager tool's next `deployed` can come before the last run's `undeployed`, whose reason is then lost: `ended_tool` returns at once when another caller already took the run out | `civ/containers/stop.rs:113-118`, `lifecycle.rs:11-21` | low |
| 12e | A very short loop can be in the log without `last_active` or the watched list showing it, since a watch coalesces | `civ/containers/activity.rs:62-81` | low |
| 12f | An `unkeep` between spawning a supervisor and storing its handle leaves it running | `civ/containers/eager/keep.rs:24-25`, `eager/agent.rs:33-34` | low |

Documents that disagree with the code:
- `civ/containers/deploy/mod.rs:5-6` says providers are tried in random order; `civ/containers/provider.rs` takes the one with most room first.
- `skill/diverge-logs/references/log-entries.md:9` lists `admin` as a subject kind; `skill/diverge-logs/SKILL.md` has only `agent`, `tool` and `account`.

---

# Tests

**Priority:** 1 must, 2 should, 3 nice.

**Settings:** `idle_seconds: 3` unless stated. One admin account. "Up" means `deployed: true` in `agents get` or `tools get`.

**What the probe images must be able to do**

Agent probe (four images: lazy and eager, with `structured_decisions` on and off):
- by argument: refuse register with a status and body; never answer register; exit during register; exit N ms after registering; echo user parts or not;
- by message text: `say X`; `sleep N`; `call <tool> <json>`; `read <uri>`; `exit N`; `fatal`; `raw <chunk json>`; `listen` (print every MCP notification as assistant text); `civ <request>`;
- for enqueue: answer 204 at once, 204 after N s, 409, 422 or 500;
- for decisions: answer in a given order, with a given key, with none, twice, or never.

Tool probe (lazy and eager, each with scope `instance` and `template`), by argument:
- the server's name, and the same register faults as the agent.

Tool probe, by MCP tool:
- `echo`; `sleep N`; `fail` (`isError`); `rpc_error`; `exit`; `big N`; `progress N`; `add_tool` and `remove_tool` (send `list_changed`); `log N`; `res_updated uri`; `whoami` (the caller's `_meta`).

## Lifecycle

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L1 | Lazy agent, no tools: `agents create`, wait 5 s, `agents message` chat `say hi` with `watch` | After the create: not deployed, empty log. Then `deployed` (cause `message`), `active`, `user_text_content` with `key` and `sender`, `assistant_text_content`, `inactive`. The watch prints from the user part through `inactive` and ends | `civ/containers/lifecycle.rs:11-51`, `civ/serve/agents/message/watch.rs:16-43` | 1 |
| L2 | After L1, wait | `undeployed` about 3 s after `inactive`, no `reason`, `interrupted: false`. A second message gives a new `deployed` and the next numbers | `civ/containers/idle.rs:41-47` | 1 |
| L3 | Agent whose template lists a lazy `instance` tool and a lazy `template` tool: send one message | Both tools have `deployed` with cause `agent_deployed`, earlier than the agent's own `deployed` | `civ/containers/start.rs:115-118` | 1 |
| L4 | On a stopped agent run each of `exec`, `filetree`, `download`, `upload`, `terminal`, `agents connect list-tools` | Each starts it with its own name as cause (`connect` for the last). The agent never goes `active`. It stops 3 s after the use ends | `civ/serve/agents/connect.rs:39-45`, `skill/diverge-agents/SKILL.md` (lifecycle) | 1 |
| L5 | One at a time hold an idle agent for 10 s: `filetree` watch, open `terminal`, open connect scope, a stream its program opened on its civilization connection | Up and inactive throughout; `undeployed` 3 s after the hold ends | `civ/containers/idle.rs:19-40` | 1 |
| L6 | Eager agent: create; wait 10 s; message; `podman kill` its container; restart the civilization | Causes in order: `create`, then `restart` after the kill, then `restart` after the boot. Never stopped by idleness. The kill gives `undeployed` with reason `exited` | `civ/containers/idle.rs:14-18`, `civ/containers/eager/agent.rs:52-62` | 1 |
| L7 | Register refused: agent answers 422 `{"kind":"bad","x":1}`; repeat with a plain text body | The message answers `error` containing the program's own words. The log has one `error` of kind `start` and no `deployed`. No container is left on the provider | `civ/containers/start.rs:49-60`, `proxy/program/upstream.rs` (`status_error`) | 1 |
| L8 | The program exits during register; and an image whose program binds no port | Both are start errors, not hangs, and leave no container | `prov/protocol/endpoints/containers/run/setup.rs:94-96, 144-150` | 1 |
| L9 | An agent with one tool that refuses register and one good tool | The message's error names the bad tool: the first 8 characters of its template id, as it has never run. The good tool stays up until its idle time. The agent has no `deployed` | `civ/containers/start.rs:119-124`, `civ/containers/deploy/served.rs:26-31` | 1 |
| L10 | **Bug 1.** Agent that never answers register: message it, then `agents delete`, then list the provider's containers and its capacity | Should: the container goes with the agent. Suspected: `deleted` is answered, the container and its reservation stay, and the message never answers | `civ/containers/start.rs:278-295`, `setup.rs:144` | 1 |
| L11 | **Bug 1.** As L10, but kill -9 the civilization while register hangs, and look on the provider after a minute | Should: the container is removed when the connection ends. Suspected: it stays until the provider restarts | `prov/protocol/handle.rs:287-295` | 1 |
| L12 | **Bugs 1 and 6.** Running agent: `agents attach` of a tool that never answers register, then message the agent, then `agents detach` of another tool | Should: the message is delivered. Suspected: all three hang. Then `podman kill` the tool's container: the attach answers `error`, is undone, and the rest go on | `civ/serve/agents/attach.rs:41-55`, `civ/containers/start.rs:39` | 1 |
| L13 | Agent: message `sleep 30`, then `podman kill` its container after 5 s | `inactive`, then `undeployed` with reason `exited` and `interrupted: true`. The watch ends at that `inactive`. A lazy agent is not restarted; the next message starts it | `civ/containers/lifecycle.rs:44-51` | 1 |
| L14 | Lazy tool held by an active agent (`sleep 60`): `podman kill` the tool | The tool is up again at once with cause `restart` | `civ/containers/revive.rs:22-42` | 1 |
| L15 | The same with the agent up but idle (held by a `filetree` watch); then message the agent | The tool stays down after the kill. The message brings it back first, cause `agent_active` | `civ/containers/revive.rs:25-31`, `civ/containers/message.rs:183-192` | 1 |
| L16 | **Bug 7.** Eager agent that exits 200 ms after registering, for 60 s; count `deployed` entries and containers made | Records the rate. Suspected: many a second, with no pause | `civ/containers/eager/agent.rs` (`supervise_agent`) | 2 |
| L17 | **Bug 7.** Eager agent that refuses register, for 60 s | One `error` entry with `count` about 12 and `latest` moving; no `deployed` | `skill/diverge-logs/SKILL.md:120-125` | 1 |
| L18 | **Bug 3.** Agent kept up by a `filetree` watch, with a lazy tool. In a loop of 100: wait until the tool's idle deadline plus a random 0-500 ms, then message `call echo` | Every call answers. Suspected: some are interrupted or fail, and the tool log shows `undeployed` with no reason beside a `call_interrupted` | `civ/containers/deploy/served.rs:68`, `idle.rs:233-234` | 1 |
| L19 | **Bug 3.** The same window through `agents connect call-tool` on an open connect scope | As L18, by `running`'s fast path | `civ/containers/mcp/merge.rs:79-82` | 2 |
| L20 | An agent's own idle stop: 100 messages each sent at the deadline plus a random -200 to 300 ms | Every message is `delivered` and echoed once; none lost and none delivered twice | `civ/containers/idle.rs:48-54`, `message.rs:173-182` | 1 |
| L21 | Delete an agent: while `active`; while idle and up; while down; while it is starting with a slow register (5 s) | `active` and left alone; then `deleted` for the rest. For the starting one the container goes once register answers, and the message gets an error | `civ/serve/agents/delete.rs` (doc of `serve`), `start.rs:278-295` | 1 |
| L22 | Delete an idle agent that owns an `instance` tool with a call unanswered (through `agents connect call-tool sleep 20`) | `active`; after the call, `deleted`. The tool, its log and its database are gone; a shared `template` tool stays | `civ/serve/agents/delete.rs` (doc of `serve`), `skill/diverge-agents/SKILL.md:272-283` | 1 |
| L23 | **Bug 4.** Stop the civilization cleanly (`POST /stop`) while: one agent runs `sleep 60`; one is starting (register takes 5 s); a client sends messages in a tight loop. Start it again and read the logs | Every `undeployed` says `civilization_stopped`. Suspected: some say `civilization_died` | `civ/containers/stop.rs:154-169`, `civ/serve/run.rs:153-159` | 1 |
| L24 | kill -9 the civilization with one agent `active`, one idle, and a tool with two calls open; start again | Before anything is dialled: open calls get `call_interrupted` in the order asked, then `inactive`, then `undeployed` with `civilization_died`, `interrupted` true only for those working. Numbers continue. Eager ones start again. No container of the old process is left | `civ/integrity/mod.rs:15-29` | 1 |
| L25 | kill -9 the provider with an active agent and an idle one; start it again | Reason `provider_lost`, no `error` entry. The provider sweeps its old containers at its start. The next message works, and eager ones return by themselves | `civ/containers/pump.rs:33-39`, `prov/host/container_deployer/container_deployer.rs` (`sweep_all`) | 1 |
| L26 | Stop the provider cleanly, then message a lazy agent; then start the provider and message again | First: `error` for no provider, kept in the log as kind `start`. Second: delivered | `civ/containers/start.rs:157-159, 303` | 1 |
| L27 | `providers disable` with an agent up, then `enable`; the same with an edit of `ips` that no longer admits the connection | Reasons `provider_disabled` and `provider_edited` | `skill/diverge-logs/references/log-entries.md` (reasons) | 2 |
| L28 | Tool `exit` called by an agent whose program goes on; the tool is eager and `template`, with two agents that have it | Both agents' next calls work. The caller of `exit` gets an error with `data.interrupted: true` and a reason. The tool log has `call_interrupted`, `inactive`, `undeployed` `exited`, `deployed` `restart` | `civ/containers/run.rs:624-636`, `civ/containers/lifecycle.rs:44-51` | 1 |
| L29 | A lazy tool shared by two agents; one goes idle while the other stays active past the idle time | The tool stays up until the last hold ends, then stops 3 s later | `civ/containers/holding.rs:14-49`, `idle.rs:205-211` | 2 |
| L30 | Server names: `My Notes`; two tools both named `notes`; a name `***` | Prefixes `my-notes`, `notes`, `notes-2`, the same after a restart of the agent. `***` fails the start, saying why | `civ/containers/mcp/prefix.rs:9-19`, `civ/containers/start.rs:306-309` | 1 |

## Messages and decisions

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L31 | Cold agent (register takes 5 s): send 20 chat messages on one connection without waiting | All `delivered`. One `active` stretch holds all 20 in the order sent | `civ/containers/message.rs:168-172, 199-211` | 1 |
| L32 | Running `sleep 10`: send chat A, decision B, decision C, chat D at once | Runs in order: A joins the current loop; then a loop with B and C; then one with D. Indexes keep that order | `proxy/agent/driver.rs:63-80` | 1 |
| L33 | **Bug 2.** On an agent already up, send a chat whose request body is exactly 67108864 bytes. Then `say hi`, waiting 60 s | The large one is an `error`; the second is delivered. Suspected: the second never answers, and the agent never goes idle | `civ/containers/message.rs:270-304`, `driver.rs:190-198` | 1 |
| L34 | Two chats of 40 MiB each while the agent starts | Two enqueues, both delivered, in order | `civ/containers/message.rs:199-203` | 2 |
| L35 | The program answers `/enqueue` with: 204 after 10 s; 409; 422 with a body; 500 | Delivered after 10 s; delivered in the next loop, in order, for 409 and 500; `error` in the program's words for 422 | `proxy/agent/enqueue.rs` (`Outcome`), `spec/06_Agent/02_Enqueue` | 1 |
| L36 | `/enqueue` held unanswered, and the loop's stream then ended | The proxy lets the call go, and the message starts the next loop. Exactly one echo | `proxy/agent/driver.rs:140-146` | 1 |
| L37 | `/run` answered 422, and by a program that crashes on `/run` | An `error` for every message of the batch. After the 422 the agent is still up and takes the next message | `spec/06_Agent/01_Run` (The status) | 1 |
| L38 | A stream that breaks off mid-loop with the program still alive, and a `fatal` notification | Both end in `inactive`; the container stays; the next message works | `proxy/agent/run.rs` (`relay`), `spec/06_Agent/01_Run` | 2 |
| L39 | A program that does not echo: `message` with `watch` | One line, `dropped`, once the run ended or went idle twice | `civ/containers/run.rs:156-172` | 1 |
| L40 | A program that emits user parts with no key, with an unknown key, and with the right key a second time | The first two are kept without `key` and `sender`. The third keeps both | `civ/containers/run.rs:163-172`, `civ/containers/pump.rs:122-135` | 2 |
| L41 | Watch, then: cancel; drop the connection; delete the agent; kill the container; delete the log's entries under a client that reads slowly | Each ends the watch. The message is still delivered after a cancel. No task or connection is left on the civilization | `civ/serve/agents/message/watch.rs:41-50` | 1 |
| L42 | Decisions a, b, c in one run, answered: b; then a; then a again; then one with an unknown key; then one with no key; c never | Decision ids 0, 1, 2. Answers get 1, 0, then 3, 4, 5. A watch on a ends at its answer; a watch on c ends at `inactive` | `skill/diverge-logs/SKILL.md:137-145`, `civ/containers/run.rs:224-289` | 1 |
| L43 | Answer c in the next loop, after the `inactive` | It takes a fresh id, not 2 | `civ/containers/run.rs:229-233` | 1 |
| L44 | Refusals: chat to an image that does not chat; a decision to one that makes none; an image to a text-only one; questions with no items, a repeated id, one option, one level, empty instructions | `no_chat`, `no_structured_decisions`, `unsupported_modalities` naming where, and `error` of kind `questions` naming the question. Nothing is started and nothing is in the agent's log | `skill/diverge-agents/SKILL.md:339-344, 401-413` | 1 |

## MCP between agent and tool

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L45 | Agent in a loop with `listen`; kill its lazy tool; when it is back, call `add_tool` from a second agent on the same shared tool | The listening agent hears `tools/list_changed` | `civ/containers/revive.rs:40-42` | 1 |
| L46 | **Bug 5.** L45 with an eager tool | The same. Suspected: silence until the agent's next message | `civ/containers/eager/supervise.rs:57-67`, `merge.rs:408-416` | 1 |
| L47 | Agent `listen`; the tool sends 1000 `list_changed` and 100 progress for one call in a burst | Far fewer `list_changed` than 1000, at least one after the last change; progress in order | `civ/containers/mcp/outbox.rs:17-31` | 2 |
| L48 | **Bug 10.** Two MCP clients in one agent container, both calling `progress 20` with `progressToken` 1 at once | Each client hears only its own call's progress. Suspected: they mix | `proxy/inside/mcp/peers.rs` (rule 6) | 2 |
| L49 | Call `echo`, `fail`, `rpc_error`, an unknown tool of a real prefix, and an unknown prefix | `call` followed by exactly one answer: `call_result`, `call_result` with `isError`, `call_error`. The unknown prefix is an error and is not logged | `civ/containers/mcp/merge.rs:230-292` | 1 |
| L50 | Kill the tool under three calls and one read | Three `call_interrupted` and one `read_interrupted` in the order asked. The calls' errors carry `data.interrupted` and the reason; record what the read's error carries (12a) | `civ/containers/lifecycle.rs:44-51`, `merge.rs:289-292, 342-350` | 1 |
| L51 | The agent's container dies while its call `sleep 10` is in the tool | The call finishes in the tool's log as `call_result`; the tool is not stopped before that | `civ/containers/mcp/merge.rs:251-257` | 2 |
| L52 | **Bug 6.** On an active agent `attach` a tool whose image must be pulled (or whose register takes 20 s), and message the agent meanwhile | `attached` after the deploy, then `list_changed`, and the new tools are listed. Record how long the message waits | `civ/serve/agents/attach.rs:58-65`, `start.rs:39` | 1 |
| L53 | `detach` two tools, one with a call unanswered; again after it ends; and a call sent during the detach | `active` naming the one, and neither taken; then `detached`, `list_changed`, and the call fails as no such tool. A second attach gives the same tool with its log | `civ/serve/agents/detach.rs:37-50` | 1 |
| L54 | Attach a tool that fails to start, to an agent that is up and to one that is down | Up: `error`, the attach undone, no tool record left. Down: `attached`, then the next message fails naming it; after a detach it works | `civ/serve/agents/attach.rs:58-68`, `skill/diverge-tools/SKILL.md:128` | 1 |
| L55 | Tool answers of 63 MiB and of 65 MiB; arguments over 64 MiB with a small body around them | The first arrives whole and is logged; the second is an MCP error and `call_error`; the third is an error and not logged | `skill/diverge-tools/SKILL.md:318-322`, `civ/containers/mcp/merge.rs:271-274` | 2 |
| L56 | Read a URI only the third of three tools holds; a URI none holds | A `read` with `read_error` in the first two and `read_result` in the third; an event for the third alone. None: an error to the agent | `civ/containers/mcp/merge.rs:311-351` | 2 |
| L57 | `agents connect` open, with a call; then kill the agent's container; then try the same scope | The call is in the tool's log as the agent's; the agent's log has nothing and it never goes active. The scope ends with the container, which is not started again | `civ/serve/agents/connect.rs:39-54` | 1 |

## Reading logs

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L58 | On a log of 1000 entries: `logs_index_from` and `to`; `last` 5; `last` 5 with `include`; `last` with `logs_index_to`; `count` 0; `last` 0; `include` []; `include` with `exclude` | As the skill's table: always oldest first; the zeros send nothing; both filters together are refused | `skill/diverge-logs/SKILL.md:70-84` | 1 |
| L59 | `watch` with `last` 0 while the agent streams 5000 entries, started in the middle of the stream | One `watch` frame, then every entry once, with no gap and no repeat | `civ/serve/logs/list/mod.rs:9-20` | 1 |
| L60 | `watch` ended by `count`, by `logs_index_to`, by `created_to` 5 s ahead with nothing happening, and by deleting the subject | Each ends by itself. One that is over with the history sends no `watch` frame | `civ/serve/logs/list/mod.rs:13-20` | 1 |
| L61 | Watch the log of the agent of L17 | The same `logs_index` again with a rising `count`; it uses up nothing of the request's `count` | `civ/serve/logs/list/mod.rs:28-32` | 1 |
| L62 | **Bug 11.** `logs list` of a log of 200 MB without `watch`; cancel after the first entry; watch the civilization's database reads | Reading stops. Suspected: it goes on to the end | `civ/serve/logs/list/send.rs:103-139` | 3 |
| L63 | Ten clients that watch and never read their sockets, on an agent that streams | The agent and other watchers are not slowed | `civ/logs/live.rs:123-127` | 2 |
| L64 | Content with U+0000, a lone emoji, a 60 MiB text, numbers such as 1e308, and 100 levels of nesting in a tool result | Kept and read back. U+0000 comes back as U+FFFD. Nothing after it is stuck in the queue | `civ/logs/stored.rs:10-11` | 1 |
| L65 | Errors: the same three times; a different one; the first again; the first after another entry | Entries with counts 3, 1, 1, 1. `created` is the first time and `latest` the last | `civ/logs/append.rs:54-62` | 1 |
| L66 | `logs size` with no `of`; of one; of one named twice; of three mixed kinds; with one that does not exist; before and after a delete | Bytes. Twice equals once. Mixed equals the sum. `not_found` naming the missing one, with no size. The one's size drops, while the whole may not | `civ/serve/logs/size.rs:25-31`, `skill/diverge-logs/SKILL.md:244-249` | 1 |

## Postgres going away

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L70 | **Bug 8.** Agent streaming 1 entry a second; stop Postgres for 90 s; start it; the stream goes on | Every entry, in order, with its true `created`, none twice. Record how long the stream stalled and the acquire timeout seen | `civ/logs/live.rs:95-111` | 1 |
| L71 | **Bug 8.** As L70, but all agents finish during the outage and nothing is written after. When Postgres is back: `logs list` twice, 5 s apart | Record whether the first is short; the second is whole | `civ/logs/live.rs:201-209, 343-357` | 1 |
| L72 | **Bug 9.** Agent up; stop Postgres; send its first decision of the run over a connection already open; start Postgres | Record what the request answers. If it reaches the agent, the run ends as `failed` with an `error` of kind `run`; the next run numbers decisions on from the highest | `civ/containers/pump.rs:191-217` | 2 |
| L73 | Stop Postgres during tool calls | The calls are still answered to the agent. Afterwards the tool log has each `call` with its answer pointing at the right number | `civ/logs/live.rs:104-109, 222-232` | 1 |
| L74 | Stop Postgres, let entries queue, kill -9 the civilization, start both | The log is cut short, and closed with `civilization_died`; numbers have no repeat | `civ/integrity/mod.rs:15-29`, `civ/containers/lifecycle.rs:66-70` | 1 |
| L75 | Stop Postgres, let entries queue, start Postgres, stop the civilization cleanly at once | The queued entries are in the log after the restart | `civ/serve/run.rs:156-159` | 2 |
| L76 | Drop every civilization connection with `pg_terminate_backend`, repeatedly, while an agent streams and calls tools | No entry lost and none twice; errors are not counted twice | `civ/logs/append.rs:65-70` | 1 |
| L77 | Start the civilization with Postgres refusing, and with the logs table locked by another session | The start fails, or waits, before the port is open; nothing is dialled | `civ/serve/run.rs:79-85`, `civ/integrity/mod.rs:31-35` | 2 |

## Deleting logs

| id | Do | Expect | Rule | P |
|---|---|---|---|---|
| L80 | Delete the whole log of a stopped agent; message it; restart the civilization; message it | `deleted` with `skipped: 0`. New entries go on from the old number, also after the restart | `civ/logs/delete.rs:63-68` | 1 |
| L81 | Delete the whole log of an agent up and idle; let it stop; delete again | `skipped: 1`, its `deployed` left. The second delete takes all of it | `skill/diverge-logs/SKILL.md:227`, `civ/logs/delete.rs:48-52` | 1 |
| L82 | Tool log with overlapping calls 1 and 2, where 1 is unanswered: delete everything; then once 1 is answered | It stops before call 1, with `skipped` counting the rest; then all goes | `civ/logs/reach.rs:9-12`, `civ/logs/delete.rs:42-47` | 1 |
| L83 | Agent log: `logs_index_to` in the middle of a run of text; between a tool call and its response; between two parts of one sender; between a decision and its answer | Each stops before the block begins. The remaining log reads whole | `civ/logs/reach.rs:13-38` | 1 |
| L84 | Delete while the agent is mid-text and has an unanswered call; again after `inactive` | It stops before the open block; afterwards it goes like anything else | `civ/logs/reach.rs:34-38` | 1 |
| L85 | Delete decisions up to the highest id, restart the civilization, send a decision | Its id is one past the highest ever, not 0 | `civ/logs/delete.rs:63-68` | 1 |
| L86 | Two agents where one does not exist; one named twice; an empty list; a body with `logs_index_from` | `not_found` naming it, with nothing gone from the other; counted once; `error`; refused | `civ/serve/logs/agents/delete.rs:32-47` | 1 |
| L87 | `created_to` between an error's `created` and its `latest` | The error stays | `civ/logs/delete.rs:39-41` | 2 |
| L88 | `logs accounts delete` of the caller's own whole log | Everything goes but the delete's own entry, whose number does not restart | `civ/serve/logs/accounts/delete.rs:32-46` | 1 |
| L89 | Three clients delete one busy agent's log in a loop for two minutes while it streams, calls tools and is watched | No failure and no deadlock; the stream is not held up; numbers only rise; at the end the lifecycle entries still pair | `civ/logs/delete.rs:53-74` | 1 |
| L90 | Two deletes at once naming logs A, B and B, A; and an `agents delete` racing a `logs agents delete` of it | Both finish; the agent's log is gone whole | `civ/logs/delete.rs:69-74`, `civ/serve/logs/agents/delete.rs:47` | 2 |
| L91 | A message with `watch` to a slow client; delete the log past the `inactive` before the client reads it | The watch ends without it | `civ/serve/agents/message/watch.rs:46-50` | 2 |
| L92 | kill -9 the civilization in the middle of `agents delete` of an agent with a large log, 20 times; start again | The agent is either whole or gone. No log is left without an owner, and no database of a deleted record | `civ/integrity/mod.rs:17-19`, `civ/serve/run.rs:93-97` | 2 |

## Order of work

1. L1-L9, L13, L24, L25, L31, L49, L58, L80: the ground everything else stands on.
2. The bug tests: L10-L12, L18, L23, L33, L46, L52, L70-L72.
3. The rest by priority.

After each group, check that the provider has no container the civilization does not list, that every `deployed` has at
most one `undeployed` after it before the next `deployed`, and that every `call` and `read` of a stopped tool has
exactly one answer.
