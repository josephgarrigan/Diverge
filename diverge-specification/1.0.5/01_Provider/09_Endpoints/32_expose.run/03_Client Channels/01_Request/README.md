---
summary: 'Tag 0: the client opens its half of a request the server forwarded, quoting the request id; the server sends the request’s body on it, zero or more pieces and exactly one end, and the channel response finish.'
---

The client opens this channel as its half of an HTTP request the
server forwarded on a
[request](../../04_Server%20Channels/01_Request/) channel of its
own, quoting the request id. The server sends on it the body of the
request.

- **The request.** The tag byte `0` followed by the request id, four
  bytes.
  [Request](01_Request/)
  states its form.
- **The response.** The body of the request, as channel responses,
  each one piece or the end, and the channel response finish.
  [Response](02_Response/)
  states the sequence.
- **At most one half per request.** A request id that names no
  request in flight on the scope, and an id whose half is open
  already, are each answered by a channel response finish that no
  channel response precedes.
- **A request with no half.** The client opens at most one half for a
  request, and may open none. The server sends the body of a request
  for which the client opens no half to no party.
- **No cancel.** The channel has no cancel of its own. The client
  stops a request by finishing the server's
  [request](../../04_Server%20Channels/01_Request/) channel, and
  every request by the scope's [cancel](../02_Cancel/).
