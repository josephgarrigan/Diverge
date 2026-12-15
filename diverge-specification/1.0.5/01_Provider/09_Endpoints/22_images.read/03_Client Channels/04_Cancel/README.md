---
summary: 'Tag 3: the client ends the scope; the server answers with the channel response finish, sends no answer to an ask still open, and sends the response finish of the scope.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `3` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  sends no answer to an ask still open on the scope, and sends the
  response finish of the scope. The server
  reads no further channel request on the scope.
- **The one end the client has.** A scope on which the server has sent
  the held answer does not end on its own. A client that is done ends the scope with
  this channel, or by ending its connection.
