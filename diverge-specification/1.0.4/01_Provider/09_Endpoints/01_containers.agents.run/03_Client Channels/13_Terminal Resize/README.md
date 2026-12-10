---
summary: 'Tag 15: the client sets a held terminal size; the server sets it and answers done.'
---

The client opens this channel to set a held terminal's size. The
server sets it through the proxy's
[resize](../../../../08_Container%20Proxy%20Endpoints/09_terminal/03_Client%20Channels/02_Resize/) channel and
answers once it is set.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
- **The run ends.** When the run scope ends, the server kills the
  shell of every terminal it holds on it.
