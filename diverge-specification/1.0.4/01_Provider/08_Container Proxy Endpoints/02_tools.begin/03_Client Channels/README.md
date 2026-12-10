---
summary: 'The channels the client opens on a tool container’s begin scope, by tag: its half of a database connection, its half of a daemon connection, the five MCP exchanges into the container’s own MCP server, and the close of a caller’s MCP session.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client opens no channel on the scope before the `Begun` response. The server serves each as
its section states, and answers a channel request that does not decode
by a channel response finish that no channel response precedes.

Each of the five MCP channels names the caller whose MCP session it
belongs to. The proxy holds one MCP session to the container's server
per caller, opened by an `initialize` that carries the caller under
`_meta`; it sends each exchange on its caller's session, and a
notifications channel carries what the server sends on its own session
alone. The mcp-close-session channel names a caller, and the server
removes and closes that caller's MCP session.

| Tag | Channel |
|-----|---------|
| `0` | [postgres](01_Postgres/) |
| `1` | unused |
| `2` | [daemon](02_Daemon/) |
| `3` | [mcp-list-tools](03_MCP%20list%20tools/) |
| `4` | [mcp-list-resources](04_MCP%20list%20resources/) |
| `5` | [mcp-call-tool](05_MCP%20call%20tool/) |
| `6` | [mcp-read-resource](06_MCP%20read%20resource/) |
| `7` | [mcp-notifications](07_MCP%20notifications/) |
| `8` | unused |
| `9` | [mcp-close-session](08_MCP%20close%20session/) |
| `10` | [mcp-notifications-cancel](09_Mcp%20Notifications%20Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
