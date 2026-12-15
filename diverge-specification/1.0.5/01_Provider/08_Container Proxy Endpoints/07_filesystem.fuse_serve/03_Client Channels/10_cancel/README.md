---
summary: 'Tag 9: the client ends the FUSE serve; the server sends no answer to an ask still open, sends the response finish on the scope, and answers the cancel with the channel response finish.'
---

The client opens this channel to end the FUSE serve. The server serves no
ask opened after the cancel, sends no answer to an ask still open, answers the cancel with the channel response finish, and sends the response finish on the scope. The server drops every watch the scope held and changes
nothing in the container.

- **The request.** The tag byte `9` and nothing after it.
  [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it. [Response](02_Response/)
  states the sequence.
- **Once.** A cancel that arrives after the scope has ended changes nothing.
