---
summary: 'Tag 0: the client writes bytes to the terminal; the server writes them whole and answers with the channel response finish.'
---

The client writes to the terminal's input by opening this channel.
The server writes the bytes to the terminal whole, in the order the
channel requests arrived, and answers with the channel response finish
once they are written.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
