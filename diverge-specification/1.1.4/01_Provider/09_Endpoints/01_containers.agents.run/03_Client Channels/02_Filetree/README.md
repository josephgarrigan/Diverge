---
summary: 'Tag 1: the client asks for the filesystem of the container, watched; the server sends a snapshot of the whole tree but `/proc`, `/sys` and `/dev`, and one channel response per change, until the scope ends.'
---

The client opens this channel to watch the filesystem of the
container.

- **The request.** The payload is the tag byte `1` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** A snapshot, one channel response per change, and
  the channel response finish when the scope ends.
  [Response](02_Response/) states the
  sequence.
- **What the tree leaves out.** `/proc`, `/sys` and `/dev`, and
  nothing else. The tree the client receives contains none of the
  three and reports no change under one.
- **What has a node.** A directory, a regular file and a symbolic link.
  A named pipe, a socket and a device have no node, and no change to
  one is reported.
- **Every channel is whole.** Each filetree channel is its own tree
  scope on the proxy, beginning with a snapshot. Two filetree
  channels are two scopes.
- **Stopped with the scope.** When this scope ends, the server stops
  the tree scope it opened for the channel.
