---
summary: 'The channels the server opens on an agent container’s begin scope, by tag: everything the container asks of the world outside it — its database connections, its tool calls outward, its civilization connections — each relayed by the client to its client as a channel of its own.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides, when its section states. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The server opens no channel on the scope before it has sent the `Begun` response.
The client answers on the channel; what the server does with the
answer, its section states.

| Tag | Channel |
|-----|---------|
| `0` | [postgres](01_Postgres/) |
| `1` | [mcp-list-tools](02_MCP%20list%20tools/) |
| `2` | [mcp-list-resources](03_MCP%20list%20resources/) |
| `3` | [mcp-call-tool](04_MCP%20call%20tool/) |
| `4` | [mcp-read-resource](05_MCP%20read%20resource/) |
| `5` | [mcp-notifications](06_MCP%20notifications/) |
| `6` | [civilization](07_Civilization/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
