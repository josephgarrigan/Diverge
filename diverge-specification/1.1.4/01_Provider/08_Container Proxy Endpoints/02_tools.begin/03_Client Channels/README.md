---
summary: 'The channels the client opens on a tool container’s begin scope, by tag: its half of a database connection, its half of a civilization connection, the four MCP exchanges into the container’s own MCP server and its notifications, the close of a caller’s MCP session, the cancel of a notifications channel, and the question put to a tool that is an authorizer.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client opens no channel on the scope before the `Begun` response. The server serves each as
its section states, and answers a channel request that does not decode
by a channel response finish that no channel response precedes.

Each of the five MCP channels names the caller whose MCP session it
belongs to. The proxy holds one MCP session to the container's server
per caller, opened on the protocol version that the following rules
state; it sends each exchange on its caller's session, and a
notifications channel carries what the server sends to its own
session alone. The mcp-close-session channel names a caller, and the
server removes and closes that caller's MCP session.

- **`2026-07-28` first.** The proxy dials each caller's session first
  on the protocol version `2026-07-28`, by `server/discover`, and
  sends no `initialize` on it. On that version the caller travels
  under the `_meta` of every exchange, where the civilization set it.
- **A server without `2026-07-28`.** A server that does not answer
  that `server/discover` on `2026-07-28` is dialled by an `initialize`
  that asks for the protocol version `2025-11-25` and carries the
  caller under `_meta`.
- **The list changes the server advertises.** Where the capabilities
  of the server's answer advertise `tools.listChanged`,
  `resources.listChanged` or `prompts.listChanged`, the proxy opens
  exactly one `subscriptions/listen` stream on the session for exactly
  the list changes advertised. A server that advertises none of the
  three stays on `2026-07-28`, and the proxy opens no listen stream to
  it.
- **A listen stream refused.** A server that answers
  `subscriptions/listen` with the error method not found is probed.
  The proxy opens a session on `2025-11-25` by an `initialize` that
  carries the caller under `_meta`, asks for that session's standing
  stream by a `GET`, and ends that session. Where the standing stream
  opened, the proxy ends the `2026-07-28` session and dials the
  caller's session instead by the `initialize` on `2025-11-25` that
  carries the caller under `_meta`. Where it did not open, the session
  stays on `2026-07-28`, and the proxy opens no listen stream to it.
- **The probe.** An answer to the probe's `initialize` that carries
  no `mcp-session-id` header is a standing stream that did not open.
  The proxy waits at most ten seconds for each request of the probe;
  an `initialize` or a `GET` not answered in that time is a standing
  stream that did not open.
- **Another refusal.** A `subscriptions/listen` that the server
  refuses with any other error leaves the session on `2026-07-28`, and
  the proxy opens no listen stream to it.
- **A listen stream that ends.** A listen stream that ends while the
  client of its session lives is opened again. The proxy waits at
  least one second and at most thirty seconds before each attempt,
  and attempts until the stream opens or the client ends.
- **What a notifications channel carries.** A notifications channel
  carries every notification the proxy receives from the container's
  server on the session of its caller: on that session's listen
  stream, or on that session on `2025-11-25`.

| Tag | Channel |
|-----|---------|
| `0` | [postgres](01_Postgres/) |
| `1` | unused |
| `2` | [civilization](02_Civilization/) |
| `3` | [mcp-list-tools](03_MCP%20list%20tools/) |
| `4` | [mcp-list-resources](04_MCP%20list%20resources/) |
| `5` | [mcp-call-tool](05_MCP%20call%20tool/) |
| `6` | [mcp-read-resource](06_MCP%20read%20resource/) |
| `7` | [mcp-notifications](07_MCP%20notifications/) |
| `8` | unused |
| `9` | [mcp-close-session](08_MCP%20close%20session/) |
| `10` | [mcp-notifications-cancel](09_Mcp%20Notifications%20Cancel/) |
| `11` | [authorizer](10_Authorizer/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
