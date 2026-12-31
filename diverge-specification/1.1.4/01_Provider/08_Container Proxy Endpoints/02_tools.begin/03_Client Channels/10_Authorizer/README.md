---
summary: 'Tag 11: the client asks whether the container’s program authorizes one request of the civilization; the server puts the question to the program and answers with exactly one channel response, the program’s answer or an error, and the channel response finish.'
---

The client opens this channel to ask whether the container's program
authorizes one request of the civilization. The server sends the
program's server exactly one `POST /authorizer`, as
[Authorizer](../../../../../02_Images/07_Tool/05_Authorizer/) of the
Images part states, and answers with what the program answered.

- **The request.** The tag byte `11` followed by the question as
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
