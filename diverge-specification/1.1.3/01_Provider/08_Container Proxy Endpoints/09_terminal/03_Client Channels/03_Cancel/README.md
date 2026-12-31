---
summary: 'Tag 2: the client kills the shell; the server answers with the channel response finish and finishes the scope.'
---

The client kills the shell by opening this channel. The server kills
every process of the shell's session with the signal `SIGKILL`, answers with the
channel response finish, and finishes the scope.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
