---
summary: 'The payload of the channel request the server sends: the connection as JSON, with no tag.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/channel_request/frame.rs
  connection: diverge-sdk-rs/src/shared/daemons/connection.rs
---

```text
[connection JSON …]
```

- **No tag.** The server opens one kind of channel on an accept
  scope, so its channel request carries no tag: the payload is the
  connection as JSON, read as [Notation](../../../../#notation)
  provides.
- **`connection_id`.** The id the server minted for the connection,
  an integer. The acceptor quotes it, as four bytes big-endian, in
  the channel request of its half.
- **`identity`.** The identity of the connection the connect scope
  was opened on, as the [authorization](../../../../../04_Authorization/) established
  it: an object with exactly the members `issuer` and `subject`, each
  a string, the `iss` and the `sub` claims of the token the connector
  presented.
- **`address`.** The peer IP address of that connection, as the
  server observed it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/accept/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/daemons/connection.rs`:

```rust
{{ connection }}
```
