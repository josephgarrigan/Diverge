---
summary: 'The sequence of channel responses the client answers with, what ends it, what a finish with nothing before it means, and what the server does with the answer.'
files:
  write_bytes_frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_response/write_bytes/frame.rs
  response_frame: diverge-sdk-rs/src/shared/containers/write_bytes/response/frame.rs
---

```text
[0][bytes …]         zero or more, the content
[1][error JSON …]    last, the content was not streamed whole
```

- **The sequence.** Zero or more channel responses whose first byte
  is `0`, each a piece of the content, in order; the pieces
  concatenated are the file, or the body of the request. An error,
  when the client sends one, is the last channel response, and the
  write does not happen, or the request is ended. The channel
  response finish ends the content. A channel response finish that
  no channel response precedes is a content of zero bytes.
- **The error.** After the byte `1`, exactly one JSON value in the form defined on the [volumes.list response](../../../../04_volumes.list/02_Response/) page. The server
  relays it as the error of the client's write channel; for a
  frontend or an api request it ends the request, as those pages
  state.

The channel response is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/client/channel_response/write_bytes/frame.rs`:

```rust
{{ write_bytes_frame }}
```

and by `diverge-sdk-rs/src/shared/containers/write_bytes/response/frame.rs`:

```rust
{{ response_frame }}
```
