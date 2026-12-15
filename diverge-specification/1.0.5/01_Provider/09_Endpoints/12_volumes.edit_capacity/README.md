---
summary: 'Tag 11: a client names a volume from its listing; the server sends exactly one response carrying the number of bytes by which the size of that volume could be increased at that time, or an error, and the scope finishes; the answer reserves nothing.'
---

A client opens the scope with a request whose payload is the tag byte
`11` followed by the name of a volume. The server sends exactly one
response, which carries either a number of bytes or an error. The
response finish follows the response, and no frame follows the
finish.

- **The request.** The request carries the name of one volume.
  [Request](01_Request/) states its
  form.
- **The volume named.** The client names a volume by the `name` its
  [volumes.list](../04_volumes.list/) listing gave it. The
  server resolves the name against the identity under which the
  connection was authorized, as [Authorization](../../04_Authorization/)
  provides. A name that is not in the client's listing is answered
  with an error. A client cannot name another client's volume.
- **The capacity.** The number is the number of bytes by which the
  size of the volume could be increased by a
  [volumes.edit](../13_volumes.edit/) request at the time of
  the response. It is the increase available, and not the size the
  volume would then have: the largest size the client could state in
  a `volumes.edit` request at that time is the volume's `bytes` plus
  the number. The number `0` states that the size of the volume
  cannot be increased at the time of the response. For a provided
  volume, as the
  [volumes.list response](../04_volumes.list/02_Response/)
  defines it, the number is `0` at every time: the size of a provided
  volume is not edited.
  [Response](02_Response/) states its
  form.
- **No reservation.** The answer is a fact about the time of the
  response and reserves nothing. A `volumes.edit` request stating a
  size not greater than the volume's `bytes` plus the number answered
  may be answered with insufficient capacity when the room has been
  taken between the two responses.
- **The error.** An error states that the server did not answer the
  question, and that nothing was determined about the capacity. An
  error is not the number `0`.
- **No volume at all.** A server that holds out none of the three
  mode objects of [Capabilities](../../06_Capabilities/#the-volume-modes)
  keeps no volume and answers every request of this endpoint with
  exactly one response, the byte `1` alone, and the response
  finish, before anything is looked up. Every other requirement of
  this page holds for a server that keeps volumes.
