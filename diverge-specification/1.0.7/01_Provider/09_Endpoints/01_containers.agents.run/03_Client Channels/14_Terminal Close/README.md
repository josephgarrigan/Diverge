---
summary: 'Tag 16: the client closes a held terminal; the server kills its shell, forgets the id, and answers done.'
---

The client opens this channel to close a held terminal. The server
cancels the proxy's terminal scope through its
[cancel](../../../../08_Container%20Proxy%20Endpoints/09_terminal/03_Client%20Channels/03_Cancel/) channel, which
kills the shell, forgets the id, and answers.

- **After the close.** The id names no terminal. A later channel that
  names it is answered with an error.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
- **The run ends.** When the run scope ends, the server kills the
  shell of every terminal it holds on it.
