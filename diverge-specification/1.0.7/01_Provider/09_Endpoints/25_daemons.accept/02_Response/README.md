---
summary: 'The server sends exactly one response: the byte 0 and the identity as JSON, after which the scope stays open; the byte 1 and an error, the byte 2 alone when an accept is open on the connection or under the identity already, or the byte 3 alone when the server relays no daemon connection, after any of which the finish follows.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/response/frame.rs
  accepting: diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/response/accepting.rs
---

The server sends exactly one response on the scope. After the
identity the scope stays open, and the response finish ends it; after
an error, the already-open response or the unsupported response the
response finish follows at once. No frame bearing the
scope follows the finish.

```text
[0][accepting JSON …]    once, the identity, and the scope stays open
[1][error JSON …]        once, and the finish follows
[2]                      once, alone, when an accept is open already, and the finish follows
[3]                      once, alone, when the server relays no daemon connection, and the finish follows
```

- **The sequence.** Exactly one response precedes the response
  finish. The byte `0` is the identity: the scope stays open, and
  the finish follows the acceptor's cancel or the acceptor's connection
  ending. The byte `1` is an error, and the byte `2` is the refusal
  of an accept already open, and the byte `3` is the refusal of a
  server that relays no daemon connection: the finish follows each
  of the three, and no connection is announced. A response finish that no response
  precedes states that the request was not served, as
  [Endpoints](../../) provides.
- **The identity.** A payload whose first byte is `0` carries, after
  that byte as JSON, an object with the member `identity`: the
  identity of the connection the scope was opened on, as the
  [authorization](../../../04_Authorization/) established it. The identity is an
  object with exactly the members `issuer` and `subject`, each a
  string: the `iss` and the `sub` claims of the token the acceptor
  presented. A connector names the acceptor by exactly this object.
- **The error.** A payload whose first byte is `1` carries, after
  that byte, exactly one JSON value in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  This revision prescribes nothing about its content.
- **Already open.** A payload that is the byte `2` and nothing else
  states that an accept scope is open already: on the connection, as
  [One open at a time](../../#one-open-at-a-time) provides, or
  under the identity on any connection, as
  [daemons.accept](../) provides. Bytes after
  it are not read.
- **Unsupported.** A payload that is the byte `3` and nothing else
  states that the server holds out no
  [`connections`](../../../06_Capabilities/#connections) object and
  relays no daemon connection. Bytes after it are not read. The
  server holds no accept scope open under the identity.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `3`, and a payload whose bytes after `0` or `1`
  do not parse as the stated JSON are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/response/accepting.rs`:

```rust
{{ accepting }}
```
