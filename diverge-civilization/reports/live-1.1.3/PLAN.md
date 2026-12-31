# Live test of the unreleased 1.1.3

What is tested is the branch `1-1-13-bug-fixes`: `main` with the volumes removed, the authorizers and the logs family,
none of which had run outside a compiler.

## The rig

Everything is under one folder of the test host, and goes with it.

| Part | What it is |
|---|---|
| Issuer | `rig issuer`: an OpenID Connect provider on the loopback, made for this. It signs with ML-DSA-87, binds to the DPoP proof's key, grants every login, and can be told to refuse a subject, answer nothing, or give tokens of a few seconds. No real identity is used |
| Provider A | Debug build, its own root, its podman data on an XFS file of its own with project quotas, exposing on the loopback |
| Civilizations A and B | Debug builds, a root and a local Postgres each, `idle_seconds` 5; both use provider A, and each may record the other |
| Accounts | `admin` (administrator), `alice`, `bob` |
| Pusher | `rig push`: the SDK's `images push` with the bytes on the client's side; it can also lie in the proof or cut a blob short |
| Raw client | `rig raw`: any tag with any payload, many scopes on one connection |
| Probe | One program for every image. A template's `arguments` say how it registers and how it authorizes; a message or a call carries a list of operations: say, call a tool, sleep, crash, allocate, write, ask the civilization, query Postgres, emit any chunk at all |
| Images | The probe over a Debian base, with twenty documents: lazy and eager, each scope, with and without a frontend, an API and an authorizer, and the broken ones |
| Driver | Python over the CLI: every answer is a line of JSON, checked against what the rule says |

## Order

1. The cases of [EDGE_LIFECYCLE_LOGS](EDGE_LIFECYCLE_LOGS.md) (L), [EDGE_RECORDS_ACCESS](EDGE_RECORDS_ACCESS.md) (R) and
   [EDGE_PROVIDER_WIRE](EDGE_PROVIDER_WIRE.md) (P): the ground first, then the suspected bugs, then the rest by priority,
   the ones that kill programs last.
2. A bug found is fixed on the branch, in its own commit, and its case is run again.
3. Then a round: a report of what was not tested, and those cases run. Five rounds at most.
4. The host is put back as it was, and compared with what was recorded before.

## What a failure is

- A rule the specification, a doc comment or a skill states, not kept.
- Something that hangs with no way out, a leak (container, reservation, connection, lock, descriptor), lost or doubled
  data, a wrong answer.
- Not: a rule that could have been another. Those are listed, not changed.

After each group: no container the civilizations do not know, capacity whole, no advisory lock at rest, every `deployed`
with one `undeployed` before the next, every call with one answer.

Results are in `RESULTS.md`.
