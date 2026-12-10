---
summary: 'Tag 1: the client ends the scope; the server answers with the channel response finish, drops every request to the exposure that is in flight, ends the exposure, and sends the response finish.'
---

The client ends the scope by opening this channel. The server answers with the channel response finish, and ends the scope as [Cancels](../../../../03_Frames/06_Cancels/) provides.

- **The request.** The payload is the tag byte `1` and nothing more.
  [Request](01_Request/) states
  its form.
- **The response.** The channel response finish, and nothing before it.
  [Response](02_Response/) states
  the sequence.
- **The effect.** When the server receives the channel request, it
  drops every request to the exposure that is in flight, answering
  each caller as
  [A request not served](../../#a-request-not-served) states. The
  server ceases to forward to the exposure, and sends the response
  finish of the scope. The server reads no further channel request on
  the scope.
- **The scope's cancel alone.** The cancel is the scope's. No channel
  of the scope has a cancel of its own.
