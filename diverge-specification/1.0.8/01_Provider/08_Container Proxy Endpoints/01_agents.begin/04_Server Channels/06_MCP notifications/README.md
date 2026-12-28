---
summary: 'Tag 5: the server subscribes, once, to the notifications of the caller’s MCP servers; the client answers with one channel response per notification, an error last, and the channel response finish, each relayed to the programs in the container.'
---

The server opens this channel at most once per connection, when a
program in the container first makes an MCP exchange of the server or
first opens a `subscriptions/listen` stream on it. Every channel
response is relayed, at the time it arrives, to every MCP session the
server serves that has initialized and to every open
`subscriptions/listen` stream, as
[MCP](../../../../../02_Images/05_Proxy/01_MCP/#the-notifications)
states. A listen stream carries only the change of the list of tools
and the change of the list of resources. A progress notification whose
`progressToken` belongs to a `tools/call` or a `resources/read` still
in flight is relayed to that request alone.

- **The request.** The tag byte `5` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** One channel response per notification, an error
  last when the client sends one, and the channel response finish.
  [Response](02_Response/) states the sequence.
- **Once.** The server does not open this channel a second time on the
  connection, however the first ended.
