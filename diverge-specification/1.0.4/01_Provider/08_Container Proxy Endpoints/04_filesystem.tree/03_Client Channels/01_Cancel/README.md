---
summary: 'The client ends the tree by opening one channel on the scope; the server answers with the channel response finish and the response finish of the scope.'
---

The client ends the tree by opening one channel on the scope, as
[Channels](../../../../03_Frames/04_Channels/) provides. The channel request is the
cancel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload of the channel request is empty. Every
  channel request the client sends on this scope is the cancel,
  whatever its payload. [Request](01_Request/) states
  its form.
- **The response.** The server sends no channel response on the
  channel. It sends the channel response finish, sends no response on
  the scope after it receives the cancel, and sends the response
  finish of the scope. [Response](02_Response/) states
  the sequence.
- **One cancel.** A channel request that arrives after the cancel
  names a scope that has ended, and changes nothing.
- **The filesystem.** The cancel does not alter the filesystem of the
  container, or any other tree on the connection.
