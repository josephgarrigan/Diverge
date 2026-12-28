---
summary: 'The sequence of channel responses that answers the channel: zero or more pieces of the request’s body, exactly one end, and the channel response finish; and what a finish that no end precedes means.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_response/frame.rs
  input: diverge-sdk-rs/src/shared/containers/frontend/input.rs
---

```text
[0][bytes …]    zero or more: a piece of the request's body
[1]             once, last: the body is whole
```

- **The sequence.** Zero or more channel responses whose first byte
  is `0`, followed by exactly one channel response whose first byte
  is `1`, followed by the channel response finish.
- **The body.** After the byte `0`, the bytes of one piece of the
  body of the HTTP request, verbatim, running to the end of the
  payload. The pieces, concatenated in order, are the body the caller
  sent.
- **The end.** A payload that is the byte `1` and nothing else states
  that the body is whole. No channel response follows it.
- **No cancel.** The server sends no channel response whose first
  byte is `2`. The form the channel responses share with the body of
  a frontend request defines that byte, and the server never sends
  it.
- **The upgrade.** After the client has sent, on the server's
  [request](../../../04_Server%20Channels/01_Request/) channel, a
  head whose `status` is `101`, each channel response whose first
  byte is `0` carries bytes the caller sends on the switched
  connection, in order. The channel response whose first byte is `1`
  follows the last of the caller's bytes.
- **The caller gone.** A channel response finish that no channel
  response whose first byte is `1` precedes states that the caller is
  gone before the response is whole. The server sends the client no
  cancel.
- **A finish with nothing.** A channel response finish that no
  channel response precedes states that the id names no request
  whose half may be opened, or that the caller is gone before any
  piece of the body arrived.
- **The pace.** The server sends each channel response only while it
  holds room on the channel, as
  [Credits](../../../../../03_Frames/05_Credits/) provides.

The channel response is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/frontend/input.rs`:

```rust
{{ input }}
```
