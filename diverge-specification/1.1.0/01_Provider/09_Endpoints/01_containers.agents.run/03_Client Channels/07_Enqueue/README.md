---
summary: 'Tag 7: the client sends the agent a batch of one or more chat messages or exactly one structured decision, under an index that states its place among the scope’s enqueues; the server opens an enqueue channel on the container’s begin scope and relays exactly one channel response, the fate of the request, when the fate is known.'
---

The client opens this channel to send a batch of one or more messages
to the agent, in order. A batch sent while no loop runs starts one,
as its input; a batch sent while one runs is placed in its queue. The
server opens an enqueue channel on the begin scope of the container's
proxy with the batch, whole and unchanged, and relays the fate the
proxy answers. What the agent says in
reply is the main stream of the scope, as
[Response](../../02_Response/) states.

- **The request.** The tag byte `7` followed by the batch as JSON.
  [Request](01_Request/) states its form.
- **The response.** Exactly one channel response, sent when the fate
  of the batch is known, and the channel
  response finish. The fate is the fate of every message of the
  batch. [Response](02_Response/)
  states the sequence.
- **Two kinds.** A request is a batch of chat messages or exactly one
  structured decision, as its `type` states. The paragraph above
  states what a batch of chat messages does. A structured decision
  starts a run when the program has no run open, and is placed in the
  queue of a run that a structured decision started; it waits for any
  other run to end, and a batch of chat messages waits in the same way
  for a run that a structured decision started, as the proxy's
  [enqueue](../../../../08_Container%20Proxy%20Endpoints/01_agents.begin/03_Client%20Channels/02_Enqueue/)
  channel states.
- **Order.** The server never splits a batch and never reorders its
  messages. The server relays each enqueue channel apart from every
  other, verbatim, the `index` included. The order in which the
  program is handed the requests of a scope is the order of their
  `index`, as the proxy's
  [enqueue](../../../../08_Container%20Proxy%20Endpoints/01_agents.begin/03_Client%20Channels/02_Enqueue/)
  channel states, whether or not the client waits for one channel's
  answer before it opens the next.
