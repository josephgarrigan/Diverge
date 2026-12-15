---
summary: 'The sequence of channel responses the server sends, what ends it, and what a finish with nothing before it means.'
files:
  write_path_frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_response/write_path/frame.rs
  response_frame: diverge-sdk-rs/src/shared/containers/write_path/response/frame.rs
---

```text
[0]                  the file is at the path
[1][error JSON …]    it is not
```

- **The sequence.** Exactly one channel response, followed by the
  channel response finish. The server sends it after the content has
  ended and the proxy has answered. A channel response finish that
  no channel response precedes states that the proxy did not serve
  the write.
- **Written.** The byte `0` and nothing after it: the proxy answered
  that the file is at the path, whole.
- **The error.** After the byte `1`, exactly one JSON value in the form defined on the [volumes.list response](../../../../04_volumes.list/02_Response/) page: the error the
  client sent on the content channel, the proxy's refusal, or the
  server's own. The destination is as it was before the write.

The channel response is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_response/write_path/frame.rs`:

```rust
{{ write_path_frame }}
```

and by `diverge-sdk-rs/src/shared/containers/write_path/response/frame.rs`:

```rust
{{ response_frame }}
```
