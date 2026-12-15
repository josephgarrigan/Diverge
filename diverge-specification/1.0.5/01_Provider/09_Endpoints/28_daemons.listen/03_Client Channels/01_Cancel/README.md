---
summary: 'Tag 0: the client ends the scope; the server answers with the channel response finish, closes the mailbox, and sends the response finish of the scope.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states
  its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states
  the sequence.
- **The effect.** When the server receives the channel request, it
  sends no further message, closes the mailbox as
  [daemons.listen](../../) provides, and sends
  the response finish of the scope. The server reads a cancel before
  it sends the next message queued. The server reads no further
  channel request on the scope.
- **Not a recall.** A response the server sent before it received the
  channel request precedes the response finish.
- **The one end the client has.** A listen does not end because no
  message is queued. A client ends the scope with this, or by ending
  its connection.
