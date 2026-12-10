---
summary: 'Tag 26: the client asks how many bytes of its own writable layer the container is using; the server answers exactly once with the count, with unsupported, or with an error.'
---

The client opens this channel to learn what the container has written to its own writable layer. The server
measures the container itself. The server sends no request to the
container proxy for this channel, and asks nothing of the program.

- **The capability.** The server serves this channel when it holds
  out [`containers.disk_usage`](../../../../06_Capabilities/#containersdisk_usage).
  A server that does not hold it out answers unsupported, as
  [Response](02_Response/) states, and measures nothing.
- **What is counted.** The count is the size of what the container
  has written to its own writable layer at the instant the server
  measures it. The count includes no byte of the container's image.
  The count includes no byte of a volume mounted into the container,
  and none of the layer of an ephemeral mount. This revision does not
  prescribe how the server measures.
- **One count for each channel.** The server answers once and
  finishes the channel. A client that wants a later count opens the
  channel again. The channel has no cancel.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
