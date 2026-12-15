---
summary: 'No tag: the server forwards one HTTP request it received at the exposure, under a request id it minted, with the request’s head; the client answers with the response, one head and its body or one error alone, and its channel response finish ends the response.'
---

The server opens this channel when it receives an HTTP request at the
URL of an exposure, or at a URL
beneath it. It is the server's half of the request; the client's half
is a [request](../../03_Client%20Channels/01_Request/) channel the
client opens, quoting the same id.

- **The request.** The request id the server minted and the head of
  the HTTP request, as JSON.
  [Request](01_Request/)
  states its form.
- **The response.** The response the client gives the request, as
  channel responses, and the channel response finish, which ends the
  response.
  [Response](02_Response/)
  states the sequence.
- **One channel per request.** The server opens exactly one channel
  for each HTTP request it forwards to the client.
- **The id.** The server chooses the id and keeps it unique among the
  requests of the scope that are not over.
- **The header removed.** No header of the head the server sends is
  named `diverge.network`, compared without regard to case, as
  [expose.run](../../#the-rules-that-hold-throughout) provides.
- **Declined.** A channel response finish that no head precedes
  states that the client declined the request. The server answers
  the caller with the status `502`, as
  [expose.run](../../#a-request-not-served) states.
- **Stopped by its finish.** The client stops one request by
  finishing this channel. The server sends no cancel on it and takes
  none for it.
- **The caller gone.** When the caller is gone before the response is
  whole, the server finishes the client's half with no end before the
  finish, takes every channel response the client still sends on this
  channel, and discards each, until the client finishes the channel
  or the scope ends.
