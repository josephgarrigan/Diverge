---
summary: 'The channel response finish, with no channel response before it, and the response finish of the scope.'
---

The server sends no channel response on the cancel's channel. It sends
the channel response finish of the cancel's channel and the response
finish of the scope, as [Cancels](../../../../../03_Frames/06_Cancels/) provides.

- **Nothing else.** From the arrival of the cancel, the server sends
  no response on the scope, and no channel request and no channel
  response on any channel of the scope, other than these two
  finishes.
