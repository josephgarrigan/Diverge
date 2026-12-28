---
summary: 'Tag 23: a client asks how much it may still use; the server sends exactly one response carrying, as JSON, five counts of bytes — the room for a new volume, the room in the Store, the memory and the overlay disk a container run could still reserve, and the overlay disk a FUSE serve of an ephemeral volume could still reserve — each the most the client could use as of the instant of the response, and the scope finishes.'
---

A client opens the scope with a request whose payload is the tag byte
`23` and nothing more. The server sends exactly one response, whose
payload is one JSON object carrying five members, `volumes_disk`,
`images_disk`, `container_memory`, `container_disk` and `fuse_disk`,
each a count
of bytes. The response finish follows the response, and no frame
follows the finish.

- **The request.** The request carries no parameter; the tag is the
  whole of it. [Request](01_Request/) states its
  form.
- **The response.** The response carries, as `volumes_disk`, the
  largest size in bytes a new volume of the client could have; as
  `images_disk`, the number of bytes the client could still add to
  the Store, as [Image sources](../#image-sources) defines
  it; as `container_memory`, the number of bytes
  of memory a container run of the client could still reserve; and
  as `container_disk`, the number of bytes of overlay disk a
  container run of the client could still reserve, for the container
  and for every `ephemeral` volume it mounts; and as `fuse_disk`, the
  number of bytes a FUSE serve of an `ephemeral` volume could still
  reserve.
  [Response](02_Response/) states its form.
- **What is reported.** Each member is the most of its resource that
  the client, as the identity of the connection, could use as of the
  instant the server sends the response, as the server allots it. A
  server that allots the client less of a resource than the server
  holds reports the client's allotment. A server that allots the
  client the whole of a resource reports the whole. A server reports
  no more of a resource than it would, at that instant, let the
  client use.
- **Nothing is reserved.** The response sets nothing aside. A request
  that relies on a member — a [volumes.create](../11_volumes.create/),
  an [images.build](../17_images.build/), an
  [images.push](../18_images.push/), a container run — is
  answered on its own terms, and the server may refuse it for want of
  room after a response that reported room for it.
- **Always answered.** The server answers every `capacity` request
  with exactly one response. No capability governs the endpoint. This
  endpoint defines no error frame and no refusal.
- **Members the server does not hold out.** The server sends every
  member in every response. Where the server holds out no volume
  mode object, `volumes_disk` carries any value, and a client does
  not read it. Where the server does not hold out `images.store`,
  `images_disk` carries any value, and a client does not read it.
  Where the server does not hold out `containers`, `container_memory`
  and `container_disk` each carry any value, and a client reads
  neither. Where the server does not hold out the `fuse_serve` of
  `volumes_ephemeral`, `fuse_disk` carries any value, and a client
  does not read it.
  [Capabilities](../../06_Capabilities/) states what the server holds out.
- **Reckoned by reservation.** `container_memory` is what remains of
  the memory the server lets its running containers reserve, after
  the `memory` of every running container's request. `container_disk`
  is what remains of the overlay disk the server lets its running
  containers reserve, after the `disk` of every running container's
  request and the `overlay_disk` of every mount of an `ephemeral`
  volume in a running container. `fuse_disk` is what remains of the
  quantity the server lets FUSE serves of `ephemeral` volumes
  reserve, after the `overlay_disk` of every such serve that is open.
  The two quantities are distinct: a reservation from one takes
  nothing from the other. The server reckons none of the three
  against the memory or the disk free on its host.
