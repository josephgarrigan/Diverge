---
summary: 'Tag 0: the acceptor opens its half of a daemon connection the server announced, quoting the connection id; the server sends everything the connector sends on it, one message per channel response, and the channel response finish when the connector hangs up.'
---

The acceptor opens this channel as its half of a daemon connection
the server announced on a
[connection](../../04_Server%20Channels/01_Connection/) channel of
its own, quoting the connection id. Opening it takes the connection.
The server sends on it everything the connector sends.

- **The request.** The tag byte `0` followed by the connection id,
  four bytes.
  [Request](01_Request/)
  states its form.
- **The response.** The messages the connector sent, as channel
  responses, each one message of the relayed connection, and the
  channel response finish when the connector hangs up.
  [Response](02_Response/)
  states the sequence.
- **Taking the connection.** The connection is taken when the
  acceptor opens this channel: the server then answers the connect
  scope with the byte `0`. A connection the acceptor has not taken
  carries nothing.
- **One half per connection.** A connection id the server did not
  announce on this scope, an id whose half was already opened, and an
  id whose server's half the acceptor has finished are each answered
  by a channel response finish that no channel response precedes.
