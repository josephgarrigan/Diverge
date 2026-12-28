---
summary: 'The server sends exactly one response: the byte 0 alone when it took the generation stated, or the byte 1 followed by the generation of the identity as JSON when the generation stated is less than it; the response finish follows the response, and after the finish that follows the byte 1 the server ends the connection.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/generation/server/response/frame.rs
---

The server sends exactly one response on the scope. The response
finish follows the response, and no frame follows the finish.

```text
[0]                  once, alone: the current response, and the finish follows
[1][stale JSON …]    once: the stale response, with the generation of the identity, and the finish follows
```

```json
{"generation":"1766200000000000"}
```

- **The sequence.** Exactly one response precedes the response
  finish, and nothing follows the finish. A response finish that no
  response precedes states that the request was not served, as
  [Endpoints](../../) provides: the server took no generation from
  the request, and ended no connection because of it.
- **Current.** A payload that is the byte `0` and nothing else states
  that the server took the generation stated. The connection is in
  that generation, that generation is the generation of the identity,
  and the server has begun to end every other connection of the
  identity that was in a lesser generation, as [generation](../)
  states. The
  server sends nothing after the byte `0`, and a client ignores every
  byte that follows it.
- **Stale.** A payload whose first byte is `1` carries, after that
  byte, one JSON object, read as [Notation](../../#notation)
  provides, with the member `generation`, running to the end of the
  payload. It states that the generation stated is less than the
  generation of the identity, that the server did not take it, and
  that the connection is in no generation. The server ends the
  connection after it has sent the response finish, as
  [generation](../) states.
- **`generation`.** A JSON string of one or more ASCII digits: the
  generation of the identity, in the form
  [Request](../01_Request/) defines. Its value is greater than the
  value of the generation stated. The server writes it with no
  leading zero: the string begins with a digit other than `0`.
- **No other member.** The object has the member `generation` and no
  other.
- **Malformed.** A payload with no byte, a payload whose first byte
  is neither `0` nor `1`, and a payload whose bytes after `1` do not
  parse as the stated JSON are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/generation/server/response/frame.rs`:

```rust
{{ frame }}
```

The generation the response carries is defined on the
[Request](../01_Request/) page, which includes its file.
