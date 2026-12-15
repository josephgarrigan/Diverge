---
summary: 'Tag 4: the server relays an MCP `resources/read` exchange a program in the container asked of the caller’s MCP servers, its params as the program sent them; the client answers with exactly one channel response, the result or the MCP error, which the server relays to the program.'
---

The server opens this channel when a program in the container asks
for one resource of the MCP servers of the caller, read. The params are sent as the program sent them; the client's one
answer is relayed back.

- **The request.** The tag byte `4` followed by the params of the
  MCP method `resources/read` as JSON. [Request](01_Request/)
  states its form.
- **The response.** Exactly one channel response, the result or an
  error, and the channel response finish.
  [Response](02_Response/) states the sequence.
- **No repetition.** The server sends the exchange exactly once. A
  channel that ends without a finish is not asked again.
- **The meaning.** What the exchange is,
  [MCP read resource](../../../../09_Endpoints/01_containers.agents.run/04_Server%20Channels/10_MCP%20read%20resource/) states.
