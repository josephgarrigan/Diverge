---
summary: 'The sequence of channel responses the client answers with: exactly one head and zero or more pieces of the body, or exactly one error alone; what ends it, and what a finish that no head precedes means.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/client/channel_response/frame.rs
  output: diverge-sdk-rs/src/shared/containers/frontend/output.rs
---

```text
[0][head JSON …]      first: the response's head
[1][bytes …]          a piece of the response's body
[2][error JSON …]     alone: the request is not served
```

The form of each channel response is the form of a response of the
proxy's
[frontend](../../../../../08_Container%20Proxy%20Endpoints/10_frontend/02_Response/)
scope.

- **The sequence.** Exactly one channel response whose first byte is
  `0`, followed by zero or more channel responses whose first byte
  is `1`, followed by the channel response finish. Alternatively,
  exactly one channel response whose first byte is `2`, followed by
  the channel response finish.
- **The head.** After the byte `0`, exactly one JSON object of two
  members. `status` is an integer from `0` to `65535`: the status
  code of the response. `headers` is an array of two-element arrays
  of strings, each a header name and its value, in the order of the
  response.
- **The body.** After the byte `1`, the bytes of one piece of the
  response's body, verbatim, running to the end of the payload. The
  pieces, concatenated in order, are the response's body.
- **The error.** After the byte `2`, exactly one JSON value in the
  form defined on the
  [volumes.list response](../../../../04_volumes.list/02_Response/)
  page. It states that the client does not serve the request. The
  server sends the caller no part of it: where no head precedes it
  the server answers the caller with the status `502`, and where a
  head precedes it the server closes the caller's connection, as
  [expose.run](../../../#a-request-not-served) states.
- **The finish.** The client's channel response finish states that
  the response is whole.
- **Declined.** A channel response finish that no channel response
  whose first byte is `0` precedes states that the client declined
  the request. The server answers the caller with the status `502`,
  as [expose.run](../../../#a-request-not-served) states.
- **The upgrade.** After a head whose `status` is `101`, each channel
  response whose first byte is `1` carries bytes for the caller on
  the switched connection, in order, until either side ends.
- **The caller gone.** When the caller is gone before the response is
  whole, the server takes every channel response the client sends on
  the channel and discards each, until the client finishes the
  channel or the scope ends.

The channel response is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/client/channel_response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/frontend/output.rs`:

```rust
{{ output }}
```
