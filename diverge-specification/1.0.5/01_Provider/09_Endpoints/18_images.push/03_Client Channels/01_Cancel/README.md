---
summary: 'Tag 0: the client stops the push; the server answers with the channel response finish and ends the scope.'
---

The client stops the push by opening this channel. The server answers
with the channel response finish, and ends the scope as
[Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  sends nothing more on the scope except the channel response finish
  and the response finish of the scope. The server asks for no more of the image. The blobs it has stored are kept, and the image is not stored.
- **Once.** A cancel that arrives after the scope has ended changes
  nothing.
