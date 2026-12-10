---
summary: 'Tag 15: the server asks the client to register the container, carrying the run’s id and the permissions the program declared, verbatim and with no dependencies; the client answers with exactly one channel response, deployed or an error, and the channel response finish; the server sends the id only after a deploy, and anything but a deploy is the run’s error.'
---

The server opens this channel when the `Begun` the proxy answered its
begin with carries one or more permissions: the grants the
container's program declared, when it was registered, that it holds over
the client. The client's answer decides whether the run goes on.

- **When.** After the begin has been answered and before the id is
  sent, beside the FUSE mounts. Exactly once per run, and never on a
  connect scope. The server opens no registration channel when the
  list of permissions is empty.
- **No dependencies.** A tool container declares no dependencies: the
  `dependencies` member of the request is absent on every
  registration channel of a tools-run scope, and a list the
  container's program answers its registration with is not carried.
- **The id.** The server mints the run's id before it opens the
  channel, and enters the container among those it runs before it
  asks: a [containers.fuse_serve](../../../03_containers.fuse_serve/) naming
  the id is answered while the channel is open. The id the request
  carries is the id the server sends as the response after the
  channel has ended, and no other. The
  container is listed by nothing and found by no connect before the
  response.
- **The request.** The tag byte `15` followed by the run's id and
  the permissions as JSON.
  [Request](01_Request/) states its form.
- **The response.** Exactly one channel response, deployed
  or an error, and the channel response finish.
  [Response](02_Response/) states the sequence.
- **Verbatim.** The server relays the permissions
  as the proxy sent them, and
  reads none of them.
