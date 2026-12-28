---
summary: 'The one channel response the server sends: the count in bytes, unsupported, or an error; the channel response finish follows it.'
files:
  frame: diverge-sdk-rs/src/shared/containers/usage/response/frame.rs
  usage: diverge-sdk-rs/src/shared/containers/usage/response/usage.rs
---

```text
[0][usage JSON …]     the count
[1]                   unsupported
[2][error JSON …]     not counted
```

```json
{"bytes":435595145}
```

The server sends exactly one channel response, followed by the channel
response finish. No channel response follows it.

- **The count.** After the byte `0`, exactly one JSON object of
  exactly one member, `bytes`, running to the end of the frame.
  `bytes` is a non-negative integer: the count, in bytes, as the
  server measured it for this channel.
- **Unsupported.** The byte `1` and nothing after it. The server does
  not hold out `containers.memory_usage`, and it measured nothing. A
  server that holds out `containers.memory_usage` never sends it.
- **The error.** After the byte `2`, exactly one JSON value in the form
  defined on the [volumes.list response](../../../../04_volumes.list/02_Response/) page.
  The server holds out `containers.memory_usage` and did not obtain the
  count. Among its causes is a container that has ended.

The channel response is defined by `diverge-sdk-rs/src/shared/containers/usage/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/usage/response/usage.rs`:

```rust
{{ usage }}
```
