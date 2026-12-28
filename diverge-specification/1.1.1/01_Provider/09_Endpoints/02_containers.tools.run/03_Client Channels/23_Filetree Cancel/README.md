---
summary: 'Tag 24: the client stops a filetree channel it opened on the scope; the server sends nothing more on that channel but its finish, and answers with the channel response finish.'
---

The client opens this channel to stop a [filetree](../02_Filetree/) channel it opened on the scope,
as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The tag byte `24` followed by the number of the
  channel it stops. [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  sends nothing more on the channel named except its channel response
  finish. The server ends the [filesystem.tree](../../../../08_Container%20Proxy%20Endpoints/04_filesystem.tree/) scope it holds on the proxy for that channel, and every watch the channel held.
- **What has ended.** A cancel that names a channel that has ended, or
  that the client never opened, changes nothing.
- **The scope.** The cancel ends no other channel and does not end the
  scope.
