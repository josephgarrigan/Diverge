---
summary: 'Tag 27: the client stops a terminal-open or terminal-attach channel it opened on the scope; the server sends nothing more on that channel but its finish, and answers with the channel response finish.'
---

The client opens this channel to stop a [terminal-open](../15_Terminal%20Open/) or [terminal-attach](../16_Terminal%20Attach/) channel it opened on the scope,
as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The tag byte `27` followed by the number of the
  channel it stops. [Request](01_Request/) states its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states the sequence.
- **The effect.** When the server receives the channel request, it
  sends nothing more on the channel named except its channel response
  finish. The server ends the attach that channel holds, and nothing else: the terminal and its shell go on, the terminal's output goes to its scrollback again, and a [terminal-attach](../16_Terminal%20Attach/) channel or a [terminal-close](../19_Terminal%20Close/) channel may follow.
- **What has ended.** A cancel that names a channel that has ended, or
  that the client never opened, changes nothing.
- **The scope.** The cancel ends no other channel and does not end the
  scope.
