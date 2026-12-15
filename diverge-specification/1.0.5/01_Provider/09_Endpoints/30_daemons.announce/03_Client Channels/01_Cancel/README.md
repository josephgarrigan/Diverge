---
summary: 'Tag 0: the client ends the scope; the server answers with the channel response finish, removes the client’s identity from the listing, and sends the response finish of the scope.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states
  its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/)
  states the sequence.
- **The effect.** When the server receives the channel request, it
  removes the client's identity from the listing, sends the identity
  as removed on every [daemons.list](../../../27_daemons.list/) scope
  on which it was sent as added, as
  [daemons.announce](../../) provides, and
  sends the response finish of the scope. The identity leaves the
  listing before the server sends the response finish. The server
  reads no further channel request on the scope.
- **No other scope.** The cancel ends no
  [daemons.accept](../../../25_daemons.accept/) scope, closes no
  [daemons.listen](../../../28_daemons.listen/) mailbox, and alters
  no connection.
- **Once.** A second cancel changes nothing. A cancel of a scope
  that has finished changes nothing.
- **The one end the client has.** An announce has no end of its own.
  A client ends the scope with this, or by ending its connection.
