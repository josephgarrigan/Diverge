---
summary: 'The payload of the channel request: the tag byte 0, the connection id and the scope.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs
  connect: diverge-sdk-rs/src/shared/containers/postgres/request/connect.rs
---

```text
[0][connection_id: u32, big-endian][scope: u8]
```

- **Five bytes.** The payload that follows the tag byte is exactly
  five bytes: the connection id, followed by the scope.
- **`connection_id`.** Four bytes, big-endian, the id of the
  connection.
- **`scope`.** One byte, which names the scope of the connection:
  which of the container's three
  [compartments](../../../../../../02_Images/05_Proxy/03_Postgres/#the-three-scopes)
  the connection reaches. It is exactly one of the three values that
  the table below states.

| Byte | Scope |
|------|-------|
| `0` | `instance` |
| `1` | `template` |
| `2` | `image` |

- **The port chooses it.** The byte names the scope of the port
  the program's driver dialed: port `81` is `instance`, port `82` is
  `template`, and port `83` is `image`, as
  [Postgres](../../../../../../02_Images/05_Proxy/03_Postgres/#the-addresses)
  states. The server reads no byte of the connection to choose it.
- **No user.** The request names no user. The server reads no byte
  of the connection to learn it.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/agents/begin/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/postgres/request/connect.rs`:

```rust
{{ connect }}
```
