---
summary: 'Tag 25: the client asks how many bytes of memory the container is using; the server answers exactly once with the count, with unsupported, or with an error.'
---

The client opens this channel to learn the memory the container is using. The server
measures the container itself. The server sends no request to the
container proxy for this channel, and asks nothing of the program.

- **The capability.** The server serves this channel when it holds
  out [`containers.memory_usage`](../../../../06_Capabilities/#containersmemory_usage).
  A server that does not hold it out answers unsupported, as
  [Response](02_Response/) states, and measures nothing.
- **What is counted.** The count is the memory the container holds at
  the instant the server measures it. The server may leave out of the
  count the file cache that the kernel releases when the memory is
  wanted. This revision prescribes neither whether the server leaves
  it out nor how the server measures.
- **One count for each channel.** The server answers once and
  finishes the channel. A client that wants a later count opens the
  channel again. The channel has no cancel.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the sequence.
