---
summary: 'Tag 6: the client asks what an entry of the served subtree is, how long, whose, with what mode, and when, by the path of the entry within the subtree, in the form the FUSE mount ask of the same tag has on a mount scope; the server answers with exactly one channel response, the kind, the size, the mode, the owner, the group and the three times, the absence of the entry, or an error, from the filesystem of the container.'
---

The client opens this channel to perform on the served subtree what a
program in a container performs on a FUSE mount: it is the last hop
of the [FUSE stat](../../../../09_Endpoints/03_containers.fuse_serve/03_Client%20Channels/07_FUSE%20stat/) channel of a
container FUSE serve. The ask names the entry by its path within the
subtree, and names no subtree: the scope is the subtree. It is, byte
for byte, the ask of tag `6` the server opens on a
[mount scope](../../../03_fuse.mount/), going the other
way, and the server answers it from the filesystem of the container.

- **The request.** The tag byte `6` followed by the ask.
  [Request](01_Request/) states its form.
- **The response.** Exactly one channel response and the channel
  response finish. [Response](02_Response/) states the
  sequence.
- **The meaning.** What the ask means, and what its answer means,
  [FUSE stat](../../../03_fuse.mount/03_Server%20Channels/07_FUSE%20stat/) states for the mount; the
  same holds here, the filesystem of the container standing where the
  client's storage stands there.
- **The filesystem answers.** The server answers from the filesystem
  of the container as it is at the time of the answer, and changes
  the container as the ask asks before it answers `ok`. A symbolic
  link is the link itself, a file. The server buffers nothing on the
  client's behalf.
- **Left out.** Under `/proc`, `/sys` and `/dev` nothing is answered:
  a path there, or a path with a component `.` or `..`, is answered
  as nothing at the path.
