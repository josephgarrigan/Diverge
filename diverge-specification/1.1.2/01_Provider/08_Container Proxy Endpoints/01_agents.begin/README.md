---
summary: 'Tag 0: the client begins its work on an agent container, once, first, and hands over the arguments, the template id and the image the container runs; the server answers Begun, carrying the dependencies the container declared, once the container holds them and, for the life of the connection, every loop of the agent on the scope — Active, every chunk the agent says, and Inactive; every channel of the container’s life rides this scope.'
---

The client opens the scope with a request whose payload is the tag
byte `0` followed by the request as JSON: the arguments, the id of
the template the container is made from, and the image the container
runs, which the client supplies. The server answers with
exactly one `Begun` response, carrying the dependencies the
container's program declared, once the
container holds its arguments, and after it sends every loop of the
agent's conversation as responses, for as long as the connection
lives; the server ends the scope by the response finish when the
server ends. This section states what the server does. It
states nothing about the client beyond the order
[Connection](../../07_Container%20Proxy/01_Connection/) provides.

- **The request.** [Request](01_Request/) states its form.
- **The response.** [Response](02_Response/) states the one response
  and the sequence of the main stream.
- **The channels.** The client opens the channels that
  [Client Channels](03_Client%20Channels/) defines; the server opens the
  channels that [Server Channels](04_Server%20Channels/) defines. Each channel is
  its own section. Neither party opens a channel on the scope before
  the `Begun` response.

## The order

1. **The server reads the request.** A request whose payload does not
   decode is answered by a response finish that no response precedes,
   as [Container Proxy Endpoints](../) provides. A begin on a
   connection that has begun is answered by exactly one response, the
   error, and the finish; the first begin continues.
2. **The server hands the arguments, the template id and the image
   to the container.** The three are held for the life of the container. A
   container that refuses them is answered by exactly one response,
   the error in the container's own words, and the finish; the
   connection has not begun.
3. **The server answers `Begun`.** Exactly once, and before any chunk,
   carrying what the container's program answered its registration
   with: the tool templates it declared as its dependencies and the
   permissions it declared. The server reads none of them.
4. **The server relays the conversation.** A loop starts on a message
   the client sends on an [enqueue](03_Client%20Channels/02_Enqueue/)
   channel, or on the program's own
   [`POST /autonomous`](../../../02_Images/06_Agent/06_Autonomous/),
   and on nothing else; only such a message or structured decision
   joins a loop's queue, each joining only a loop of its own kind. The
   server sends
   `Active` when a loop begins, each chunk the agent produces as one
   response, in the order produced, and `Inactive` when the loop
   ends.
5. **The scope ends with the server.** The server sends the response
   finish when it ends, and at no other time.

## The rules that hold throughout

- **One begin.** The server serves exactly one begin scope per
  connection.
- **Both directions.** The server opens channels on this scope for
  everything the container asks of the world outside it — its
  database connections, its tool calls outward, its civilization
  connections — and the
  client opens channels on it for the
  queue, its half of each
  database connection and its half of each civilization connection.
- **No error after `Begun`.** After `Begun`, the server sends no
  error response. A loop that ends, however it ends, is reported by
  `Inactive` and by nothing else on the scope.
