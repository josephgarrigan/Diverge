---
summary: 'Tag 4: the server announces a database connection the container opened, under a connection id it minted and with the scope the proxy named; the client answers with everything the database says, which the server relays onto the proxy’s channel, and its channel response finish finishes it.'
---

The server opens this channel when the container's proxy announces a
database connection, its own half of it, on the begin scope. It is
the server's half of the
connection; the client's half is a [postgres](../../03_Client%20Channels/06_Postgres/)
channel the client opens, quoting the same id.

- **The request.** The tag byte `4`, followed by a connection id of
  four bytes that the server minted and by one byte that names the
  scope the proxy named for the connection.
  [Request](01_Request/) states its form.
- **The response.** What the database says, as channel responses,
  and the channel response finish, which closes the container's
  socket. [Response](02_Response/) states the
  sequence.
- **The id.** The server chooses the id and keeps it unique among the
  connections open on the scope. It may reuse an id after both
  halves of its connection have finished.
- **The scope.** The client takes the scope of the connection from
  the request of this channel, and from nothing the driver writes.
- **The user.** The request names no user. The client reads the user
  of the connection from the startup message the driver writes, which
  the server sends first on the client's half. The user chooses the
  role of the session, as
  [Postgres](../../../../../02_Images/05_Proxy/03_Postgres/#the-roles) states.
- **A user that the rules refuse.** A startup message that names no
  user, or that names a user the rules of
  [Postgres](../../../../../02_Images/05_Proxy/03_Postgres/#the-roles) do not admit, is
  refused. The client answers it with channel responses that carry
  exactly one ErrorResponse whose SQLSTATE is `28000`, and the channel
  response finish follows them.
- **A compartment that does not exist.** A request that names the
  scope `instance` for the program of a dependency whose image states
  the `scope` `template` names a compartment that does not exist. The client answers
  it with channel responses that carry exactly one ErrorResponse whose
  SQLSTATE is `3D000`, and the channel response finish follows them.
- **What the server holds.** From the moment it opens this channel,
  the server holds every byte the container's driver writes until
  the client opens its half, and sends them on that half first, in
  order.
- **The conduit.** The server relays each channel response into the
  container's socket verbatim and in order, and does not read it.
