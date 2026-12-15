---
summary: 'The server sends exactly one response: the byte 0 alone, after which the scope stays open; or the byte 1 and an error, the byte 2 alone when the server does not hold out expose, or the byte 3 alone when the identity exposes the path already, after any of which the finish follows.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/server/response/frame.rs
---

The server sends exactly one response on the scope. After the exposed
response the scope stays open, and the response finish ends it; after
a refusal the response finish follows at once. No frame bearing the
scope follows the finish.

```text
[0]                      once, alone: the path is exposed, and the scope stays open
[1][error JSON …]        once, and the finish follows
[2]                      once, alone, when the server does not hold out expose, and the finish follows
[3]                      once, alone, when the identity exposes the path already, and the finish follows
```

- **The sequence.** Exactly one response precedes the response
  finish. The byte `0` is the exposed response: the scope stays open,
  and the finish follows the client's cancel or the end of the
  client's connection. The byte `1`, the byte `2` and the byte `3`
  are refusals: the finish follows each, and nothing is exposed. A
  response finish that no response precedes states that the request
  was not served, as [Endpoints](../../) provides.
- **Exposed.** A payload that is the byte `0` and nothing else states
  that the path is exposed, from that response to the response
  finish of the scope. Bytes after it are not read.
- **The error.** A payload whose first byte is `1` carries, after
  that byte, exactly one JSON value in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  The value is `{"kind":"invalid"}` for a `path` that does not
  satisfy the path rule. This revision states no other value.
- **Unsupported.** A payload that is the byte `2` and nothing else
  states that the server does not hold out
  [`expose`](../../../06_Capabilities/#expose). Bytes after it are
  not read.
- **Already exposed.** A payload that is the byte `3` and nothing
  else states that the identity of the connection exposes the
  request's `path` already, on that connection or on another. Bytes
  after it are not read.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `3`, and a payload whose bytes after `1` do not
  parse as the stated JSON are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/server/response/frame.rs`:

```rust
{{ frame }}
```
