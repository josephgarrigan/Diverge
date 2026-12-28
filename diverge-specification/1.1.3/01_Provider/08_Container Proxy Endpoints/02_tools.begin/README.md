---
summary: 'Tag 1: the client begins its work on a tool container, once, first, and hands over the arguments, the template id and the image the container runs; the server asks the container’s MCP server its name with exactly one server/discover on 2026-07-28, or else exactly one initialize on 2025-11-25, each of no caller, and answers Begun, carrying that name and the permissions the container declared, once the container holds them and, for the life of the connection, Active whenever an MCP exchange is in flight where none was and Inactive whenever the last in flight is answered; every channel of the container’s life rides this scope.'
---

The client opens the scope with a request whose payload is the tag
byte `1` followed by the request as JSON: the arguments, the id of
the template the container is made from, and the image the container
runs, which the client supplies. The server answers with
exactly one `Begun` response, carrying the name the container's MCP
server gives itself and the permissions the container's program
declared, once the container holds its arguments; after it
sends `Active` and `Inactive` as the container's MCP exchanges begin
and end, for as long as the connection lives; and it ends the scope
by the response finish when the server ends. This section
states what the server does. It states nothing about the client
beyond the order [Connection](../../07_Container%20Proxy/01_Connection/) provides.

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
3. **The server asks the container's MCP server its name.** When the
   container's program has answered its registration, the server
   sends the container's MCP server exactly one `server/discover` on
   the protocol version `2026-07-28`, which states no caller, and
   reads the `name` of the server information of the answer. A server
   that does not answer that `server/discover`, or whose answer
   carries no name, is sent exactly one `initialize` on the protocol
   version `2025-11-25`, which states no caller, and the server reads
   the `name` of the `serverInfo` of its answer. The server closes
   each session it opened to ask, as [Response](02_Response/) states.
   A server that answers neither, and an answer with no name or with
   a name that holds no ASCII letter and no ASCII digit, are each
   answered by exactly one response, the error, and the finish; the
   connection has not begun.
4. **The server answers `Begun`.** Exactly once, and before any
   channel is served, carrying the name of step 3 and the permissions
   the container's program answered its registration with, in the
   order it declared them. A tool container declares no dependencies:
   a list its program answers its registration with is not read and
   not carried.
5. **The server marks the activity.** An exchange is one
   [mcp-list-tools](03_Client%20Channels/03_MCP%20list%20tools/),
   [mcp-list-resources](03_Client%20Channels/04_MCP%20list%20resources/),
   [mcp-call-tool](03_Client%20Channels/05_MCP%20call%20tool/) or
   [mcp-read-resource](03_Client%20Channels/06_MCP%20read%20resource/)
   channel from its request to its answer; an
   [mcp-notifications](03_Client%20Channels/07_MCP%20notifications/)
   channel is no exchange. The server counts the exchanges in flight.
   It sends `Active` when the count goes from none to one, before
   that exchange is delivered, and `Inactive` when the count goes
   from one to none, after the last exchange is answered.
6. **The scope ends with the server.** The server sends the response
   finish when it ends, and at no other time.

## The rules that hold throughout

- **One begin.** The server serves exactly one begin scope per
  connection.
- **Both directions.** The server opens channels on this scope for
  everything the container asks of the world outside it — its
  database connections, its civilization connections — and the
  client opens channels on it for the
  four MCP exchanges into the container's own MCP server and its
  notifications, the cancel of a notifications channel, the close
  of a caller's MCP session, and its half of each database
  connection and of each civilization connection.
- **No tool call outward.** A tool container makes no tool call
  outward: the server opens no MCP channel on this scope, and
  answers the container's program with an error when it calls.
- **The two words.** After `Begun`, the server sends `Active` and
  `Inactive`, and no other response on the scope.
