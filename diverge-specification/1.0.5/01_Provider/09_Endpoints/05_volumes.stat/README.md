---
summary: 'Tag 4: a client names a volume from its listing; the server sends exactly one response carrying the volume as the listing reports it, its bytes in use and the hash of its content, or an error, and the scope finishes.'
---

A client opens the scope with a request whose payload is the tag byte
`4` followed by the name of a volume. The server sends exactly one
response, which is the volume examined, a refusal, or an error. The
response finish follows the response, and no frame follows the
finish.

- **The request.** The request carries the name of one volume.
  [Request](01_Request/) states its form.
- **The volume named.** The client names a volume by the `name` its
  [volumes.list](../04_volumes.list/) listing gave it. The
  server resolves the name against the identity under which the
  connection was authorized, as [Authorization](../../04_Authorization/)
  provides. A name that is not in the client's listing is answered
  with an error. A client cannot name another client's volume.
- **The answer.** The answer carries the four fields the listing
  reports for the volume, and two more: the number of bytes in use
  and the hash of the content.
  [Response](02_Response/) states its form.
- **At the time of the response.** The bytes in use and the hash are
  those of the volume at the time of the response. No frame of this
  specification reports a change in either; a client that needs the
  current values sends another request.
- **A held volume is not examined.** The server does not examine a
  volume that a running container of the client holds, that a
  [volumes.fuse_serve](../09_volumes.fuse_serve/) of the
  client holds, or that is under a
  [volumes.stat](./),
  [volumes.read](../06_volumes.read/),
  [volumes.write](../07_volumes.write/),
  [volumes.filetree](../08_volumes.filetree/),
  [volumes.edit](../13_volumes.edit/) or
  [volumes.delete](../14_volumes.delete/), at the time of the
  request. A request naming such a volume is answered with the
  refusal the [response](02_Response/) states for who holds it —
  `Mounted`, `FuseServed` or `Held` — decided in the order
  [Capabilities](../../06_Capabilities/#the-hold) states for an operation,
  and nothing is changed. The server holds the volume to itself from
  the moment it accepts the request until the response finish, and
  a run, a FUSE serve or another operation naming the volume is
  refused for as long as it does.
- **The error.** An error states that the volume was not examined,
  and that nothing was determined about it. A volume absent from the
  client's listing is answered with an error. A volume that something
  holds is answered with the refusal the response states, which is
  not an error.
- **No volume at all.** A server that holds out none of the three
  mode objects of [Capabilities](../../06_Capabilities/#the-volume-modes)
  keeps no volume and answers every request of this endpoint with
  exactly one response, the byte `4` alone, and the response
  finish, before anything is looked up. Every other requirement of
  this page holds for a server that keeps volumes.
