---
summary: 'Tag 0: the client ends the scope; the server answers with the channel response finish, alters no connection, and sends the response finish of the scope.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  ends the listing and sends the response finish of the scope. No
  connection is altered. The server reads no further channel request on
  the scope.
- **The one end the client has.** A listing does not end because no
  identity is announced. A client that has read what it wanted — the
  byte `2`, for a client that wanted the listing once — ends the
  scope with this, or by ending its connection.
