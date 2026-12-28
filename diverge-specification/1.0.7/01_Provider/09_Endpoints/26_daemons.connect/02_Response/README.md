---
summary: 'The server sends the byte 0 once when the acceptor takes the connection, then one response per message the acceptor sends, the byte 2 before each; exactly one error, the byte 1, and the finish; or the byte 3 alone, when the server relays no daemon connection, and the finish.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/daemons/connect/server/response/frame.rs
---

The server sends the byte `0` once, when the acceptor takes the
connection, and from then on one response per message the acceptor
sends; or exactly one error and the response finish; or exactly one
response of the byte `3` and the response finish. No frame bearing
the scope follows the finish.

```text
[0]                  once, when the acceptor took the connection
[1][error JSON …]    once, when it did not, and the finish follows
[2][message …]       per message of the acceptor's, after the byte 0
[3]                  once, alone, when the server relays no daemon connection, and the finish follows
```

- **The sequence.** The first response is the byte `0`, an error, or
  the byte `3`. An error is followed by the response finish, and the
  connection never opened. The byte `3` is followed by the response
  finish, and the connection never opened. After the byte `0`, the server sends zero or more
  frame responses, then the finish, and the finish carries no error:
  the acceptor hung up, the connector hung up, the accept scope
  ended, or the connector's connection ended. A response finish that
  no response precedes states that the request was not served, as
  [Endpoints](../../) provides.
- **The error.** A payload whose first byte is `1` carries, after
  that byte, exactly one JSON value in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  The server sends `{"kind":"missing"}` for an identity no accept
  scope is open under and `{"kind":"denied"}` for an acceptor that
  declined the connection or whose accept scope ended before it took
  the connection.
- **The message.** A payload whose first byte is `2` carries, after
  that byte, exactly one message of the relayed connection, verbatim
  as the acceptor sent it. The first such message is the acceptor's
  authorization frame, the answer, as
  [Authorization](../../../04_Authorization/) states. Every later one is one
  frame of the acceptor's, sealed under the relayed connection's
  keys, as [Sealing](../../../05_Sealing/) states. The server reads no message,
  and requires no form of one.
- **Unsupported.** A payload that is the byte `3` and nothing else
  states that the server holds out no
  [`connections`](../../../06_Capabilities/#connections) object and
  relays no daemon connection. It is the only response of the scope;
  bytes after it are not read. The server looks up no acceptor.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `3`, and a payload whose bytes after the
  byte `1` do not parse as one JSON value are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/daemons/connect/server/response/frame.rs`:

```rust
{{ frame }}
```
