---
summary: 'Tag 21: the client sends the head of one HTTP request and a write id; the server takes the body on a write-bytes channel, sends the request through a frontend scope on the proxy, and relays the response as channel responses.'
---

The client opens this channel to send one HTTP request to the
program's frontend. The server opens a
[frontend](../../../../08_Container%20Proxy%20Endpoints/10_frontend/) scope on the
container's proxy with the request's head, and relays what the proxy
sends.

- **The request.** The tag byte `21` followed by the write id and the
  request's head as JSON. [Request](01_Request/) states its form.
- **The body.** The server opens a [write-bytes](../../04_Server%20Channels/04_Write%20bytes/) channel quoting
  the write id. The server sends each piece that arrives on it to the
  proxy as a [body](../../../../08_Container%20Proxy%20Endpoints/10_frontend/03_Client%20Channels/01_Body/) channel, in the order it arrives, and
  sends the proxy an [end](../../../../08_Container%20Proxy%20Endpoints/10_frontend/03_Client%20Channels/02_End/) channel when the write-bytes
  channel finishes. A write-bytes channel that ends in an error ends
  the request: the server opens the proxy's
  [cancel](../../../../08_Container%20Proxy%20Endpoints/10_frontend/03_Client%20Channels/03_Cancel/) channel.
- **The response.** The proxy's responses, and the channel response
  finish. [Response](02_Response/) states the sequence.
- **The cancel.** The channel's [frontend-cancel](../27_Frontend%20Cancel/), or the end of the scope, makes the server open the proxy's cancel channel.
