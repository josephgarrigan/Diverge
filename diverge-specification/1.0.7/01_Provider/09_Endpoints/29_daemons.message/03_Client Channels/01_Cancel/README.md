---
summary: 'Tag 0: the client takes the message back; the server answers with the channel response finish, removes the message if it is still queued, and sends the response finish of the scope with no response before it.'
---

The client takes the message back by opening this channel. The server
answers with the channel response finish, and ends the scope as
[Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states its
  form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states
  the sequence.
- **The effect.** When the server receives the channel request, it
  removes the message from the receiver's mailbox if the message is
  still queued there, sends no response on the scope, and sends the
  response finish. A message removed is never received.
- **Nothing said of delivery.** The client is not told whether the
  message was removed or had already been sent to the receiver.
- **Once.** A cancel that arrives after the scope has ended changes nothing.
