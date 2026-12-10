---
summary: 'Tag 11: the client names one command; the server runs it in the container through an exec scope on the proxy and relays its output and its end as channel responses, and the channel response finish.'
---

The client opens this channel to run one command in the container.
The server opens an [exec](../../../../08_Container%20Proxy%20Endpoints/08_exec/) scope on
the container's proxy, naming the command, and relays what the proxy
sends.

- **The request.** The tag byte `11` followed by the command as
  JSON. [Request](01_Request/) states its form.
- **The response.** The command's output and its end, or one error,
  and the channel response finish. [Response](02_Response/) states the
  sequence.
- **The kill.** The channel's [exec-cancel](../18_Exec%20Cancel/), or the end of the scope, makes the server cancel the proxy's command, which kills it.
