---
summary: 'The server sends no response while the announce is open; the byte 0, alone and first, when an announce is open on the connection already; the byte 1, alone and first, when the server lists no identity; and the response finish.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/announce/server/response/frame.rs
---

```text
[0]   once, alone: an announce is open on the connection already
[1]   once, alone: the server lists no identity
```

- **The sequence.** No response, and the response finish when the
  client cancels. Or: exactly one response of the byte `0` or `1`
  and nothing else, and the response finish.
- **No response while open.** The server sends no response on a
  scope it serves. The scope being open is the server's whole answer:
  from the moment the server reads the request until the scope ends,
  the client's identity is in every
  [daemons.list](../../27_daemons.list/) listing, as
  [daemons.announce](../) provides.
- **Already open.** A payload that is the byte `0` and nothing else
  states that a daemons.announce scope is open on the connection
  already, as [One open at a time](../../#one-open-at-a-time)
  provides. It is the only response of the scope, sent before
  anything is listed; bytes after it are not read. The server lists
  nothing for the refused request, and the scope open already and its
  announcement are unchanged.
- **Unsupported.** A payload that is the byte `1` and nothing else
  states that the server holds out no
  [`discovery`](../../../06_Capabilities/#discovery) object and lists
  no identity. It is the only response of the scope; bytes after it
  are not read. The server lists nothing for the request.
- **No error.** No response of this endpoint states a failure. The
  bytes `0` and `1` are the two responses this endpoint defines, and
  each is a refusal.
- **A finish with nothing before it.** The client cancelled, or the
  request was not served, as [Endpoints](../../) provides: a
  request whose announcement is malformed is not served. The server
  does not say which.
- **Malformed.** A payload with no byte, and a payload whose first
  byte is neither `0` nor `1`, are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/announce/server/response/frame.rs`:

```rust
{{ frame }}
```
