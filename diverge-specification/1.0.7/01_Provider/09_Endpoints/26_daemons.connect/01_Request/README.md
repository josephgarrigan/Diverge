---
summary: 'The payload is the tag byte 25 followed by the acceptor’s identity as JSON.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/connect/client/request/frame.rs
---

The payload of the request is the tag byte followed by the request as
JSON, read as [Notation](../../#notation) provides:

```text
[25][connect JSON …]
```

- **`daemon`.** The identity an acceptor is known by on this server:
  the object the server answered that acceptor's
  [accept](../../25_daemons.accept/02_Response/), with exactly the
  members `issuer` and `subject`, each a string. The server compares
  both members with those of every identity under which an accept
  scope is open and does not otherwise read them.
- **Malformed.** A payload with no byte, a payload whose first byte
  is not `25`, and a payload whose bytes after the tag do not parse
  as the request are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/connect/client/request/frame.rs`:

```rust
{{ frame }}
```
