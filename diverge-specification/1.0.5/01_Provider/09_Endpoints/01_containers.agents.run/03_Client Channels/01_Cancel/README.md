---
summary: 'Tag 0: the client ends the scope; the server answers with the channel response finish, stops the container, and sends the response finish of the scope.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `0` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  ends the run: it stops the container, ends every channel task, and sends the response finish of the scope. The server reads no further channel request on the scope.
- **The volume and the mounts.** The cancel does not alter a volume
  or a mount.
