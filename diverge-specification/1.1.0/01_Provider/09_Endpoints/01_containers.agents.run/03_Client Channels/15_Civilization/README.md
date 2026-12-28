---
summary: 'Tag 18: the client opens its half of a civilization connection the server announced, quoting the connection id; the server sends everything the program sends on it, one client frame per channel response, and the channel response finish when the socket of the program ends.'
---

The client opens this channel as its half of a civilization connection the
server announced on a [civilization](../../04_Server%20Channels/22_Civilization/) channel of its own, quoting
the connection id. The server sends on it everything the program
sends.

- **The request.** The tag byte `18` followed by the connection id,
  four bytes. [Request](01_Request/) states its
  form.
- **The response.** The frames the program sent, as channel responses,
  each one client frame, and the channel response finish when the
  program's socket ends. [Response](02_Response/)
  states the sequence.
- **Nothing is lost.** The server reads nothing from the program
  before this channel opens, and sends what the program sends from the
  moment it does, in order.
- **One half per connection.** A connection id the server did not
  announce, and an id whose half was already opened, are answered by
  a channel response finish that no channel response precedes.
