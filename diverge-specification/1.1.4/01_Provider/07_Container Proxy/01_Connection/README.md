---
summary: 'The client opens exactly one connection to the server, for the life of the container; the begin scope comes first and once, and every other scope after it is answered; the connection ending ends every scope on it, and nothing is re-asked.'
---

The client opens the connection, and the connection is the life of
the container: every scope the client opens rides it, in the order
this page states, and nothing survives it.

- **The opening.** The client performs the WebSocket opening handshake
  against port `14979` of the container, at the path `/`. The server
  sends no frame before the client's first frame.
- **One connection.** The server accepts exactly one connection in its
  life. It refuses every later upgrade with HTTP status `409` before
  the upgrade, whether the first connection is open or has ended.
  There is no second connection to a proxy.
- **The first frame.** The first frame the client sends is a request,
  type `1`, opening the begin scope of the container's family:
  [agents.begin](../../08_Container%20Proxy%20Endpoints/01_agents.begin/) on an
  agent container, [tools.begin](../../08_Container%20Proxy%20Endpoints/02_tools.begin/)
  on a tool container. The client sends it exactly once on the
  connection and before any other request. A second begin is answered
  by exactly one error response and the response finish, and the
  first begin continues.
- **The rest.** After the begin has been answered, the client opens
  [filesystem.tree](../../08_Container%20Proxy%20Endpoints/04_filesystem.tree/),
  [filesystem.read](../../08_Container%20Proxy%20Endpoints/05_filesystem.read/),
  [filesystem.write](../../08_Container%20Proxy%20Endpoints/06_filesystem.write/),
  [exec](../../08_Container%20Proxy%20Endpoints/08_exec/),
  [terminal](../../08_Container%20Proxy%20Endpoints/09_terminal/),
  [frontend](../../08_Container%20Proxy%20Endpoints/10_frontend/) and
  [api](../../08_Container%20Proxy%20Endpoints/11_api/)
  scopes, and channels on the begin scope, in any order and in
  parallel. Neither party opens a channel on the begin scope before
  the server has sent its `Begun` response.
- **The end.** The connection ends when either party closes it, by
  the WebSocket closing handshake or otherwise. When it ends, every
  scope on it is over and every channel with it, without a finish.
  The server re-asks nothing that was in flight, and the client
  re-sends nothing: what was in flight when the connection ended is
  what was in flight when the container ended.
- **The server does not close.** The server closes the connection
  only on a frame of type `0`, and on a frame for which it gave no
  room, as [Credits](../../03_Frames/05_Credits/) states. It does not
  close the connection on a frame it cannot read, on a request it
  cannot read, or on a scope it cannot serve.
