---
summary: 'Tag 35: the client asks whether the container’s program authorizes one request of the civilization; the server relays the question to the proxy and answers with exactly one channel response, the program’s answer or an error, and the channel response finish.'
---

The client opens this channel to ask whether the container's program
authorizes one request of the civilization. The server relays the
question to the proxy on an
[authorizer](../../../../08_Container%20Proxy%20Endpoints/02_tools.begin/03_Client%20Channels/10_Authorizer/)
channel of the begin scope, and relays the answer.

- **The request.** The tag byte `35` followed by the question as
  JSON. [Request](01_Request/) states its form.
- **The response.** Exactly one channel response, the answer or an
  error, and the channel response finish.
  [Response](02_Response/) states the sequence.
- **One question.** The server puts the question to the program
  exactly once. The server sends no question a second time.
- **No time limit.** The server sets no limit on the time the program
  takes.
- **Not activity.** The channel is no exchange with the container's
  MCP server. The server sends neither `Active` nor `Inactive` for it.
- **No cancel.** The channel has no cancel.
