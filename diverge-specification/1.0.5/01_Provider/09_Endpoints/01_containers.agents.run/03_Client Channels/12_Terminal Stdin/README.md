---
summary: 'Tag 14: the client writes bytes to a held terminal; the server writes them and answers done.'
---

The client opens this channel to write to a held terminal's input.
The server writes the bytes through the proxy's
[stdin](../../../../08_Container%20Proxy%20Endpoints/09_terminal/03_Client%20Channels/01_Stdin/) channel and
answers once they are written.

- **The order.** The client opens the next terminal-stdin channel for
  a terminal only after the server finished the last one. The server
  writes the bytes of one channel whole.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
- **The run ends.** When the run scope ends, the server kills the
  shell of every terminal it holds on it.
