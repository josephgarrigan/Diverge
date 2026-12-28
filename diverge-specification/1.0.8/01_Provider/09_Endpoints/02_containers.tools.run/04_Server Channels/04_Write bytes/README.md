---
summary: 'Tag 3: the server asks the client for the content of a write the client opened, or for the body of a frontend or api request the client opened, quoting the write id; the client answers with the bytes in zero or more channel responses, an error last, and the channel response finish, which ends the content.'
---

The server opens this channel in answer to a [write](../../03_Client%20Channels/04_Write/)
channel, a [frontend](../../03_Client%20Channels/20_Frontend/) channel or an
[api](../../03_Client%20Channels/22_Api/) channel the client opened, quoting
the client's write id. What arrives on it is the content of the file,
or the body of the request.

- **The request.** The tag byte `3` followed by the write id,
  four bytes. [Request](01_Request/) states
  its form.
- **The response.** The content in zero or more channel responses,
  an error last, and the channel response finish.
  [Response](02_Response/) states the
  sequence.
- **What the server does with it.** For a write, the server streams
  each piece into the write scope it opened on the proxy for the path
  of the write, as it arrives, and ends the content when the channel
  finishes. After the content has ended, it answers
  the client's write channel. Content that ends in an error, or without a finish, is a
  write that did not happen. For a frontend or an api request, the
  server sends each piece to the proxy as the body of the request, as
  the [frontend](../../03_Client%20Channels/20_Frontend/) and
  [api](../../03_Client%20Channels/22_Api/) pages state.
