---
summary: 'The payload of the channel request: the tag byte 12 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs
  session: diverge-sdk-rs/src/shared/mcp/session.rs
---

```text
[12]{"session": …}
```

- **The session.** The member `session` is the caller whose MCP
  session the exchange belongs to, as the civilization attests it: the
  object the key `diverge.network` holds on a request's `_meta`, an
  agent, a client or a tool. Two callers are one session when their
  agents have one template and one index, their clients one issuer,
  one subject and one `scope`, or their tools one template, one owner
  and one `scope`. A client's `scope` and a tool's `scope` are each a
  string. The server passes the session on to the container's proxy,
  which opens one MCP session to the container's server per session
  named, on the first channel request that names it, on
  the protocol version that [Client Channels](../../) states, and
  sends the exchange on that session.
- **Payload.** The remainder is one JSON object with exactly one
  member, `session`. The channel carries what the container's server
  sends to that session, on the session's listen stream or on the
  session itself, as [Client Channels](../../) states, and nothing it
  sends to another.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/mcp/notifications/request/request.rs`:

```rust
{{ request }}
```

and by `diverge-sdk-rs/src/shared/mcp/session.rs`:

```rust
{{ session }}
```
