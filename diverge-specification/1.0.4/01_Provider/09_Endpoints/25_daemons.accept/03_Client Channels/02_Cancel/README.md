---
summary: 'Tag 1: the acceptor ends the scope; the server answers with the channel response finish, ends every connection on the scope, releases the identity, and sends the response finish.'
---

The acceptor ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `1` and nothing more.
  [Request](01_Request/) states
  its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states
  the sequence.
- **The effect.** When the server receives the channel request, it
  finishes every half of every connection open on the scope, finishes
  every connect scope relayed to it, releases the identity, and sends
  the response finish of the scope. The server reads no further
  channel request on the scope.
