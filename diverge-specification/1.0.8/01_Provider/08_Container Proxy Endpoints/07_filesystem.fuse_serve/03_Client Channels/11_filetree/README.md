---
summary: 'Tag 10: the client asks for the tree of the served subtree; the server sends a snapshot of the subtree and one channel response per change in it, as the tree scope sends the tree of the container, until the scope ends.'
---

The client opens this channel to watch the served subtree.

- **The request.** The payload is the tag byte `10` and nothing more.
  [Request](01_Request/) states its form.
- **The response.** A snapshot and one channel response per change,
  until the scope ends.
  [Response](02_Response/) states the sequence.
- **As a tree scope.** The server watches and walks the subtree as
  [filesystem.tree](../../../04_filesystem.tree/) watches and walks the
  container: the watch armed before the walk, the snapshot first, one
  channel response per change in the order the changes were observed,
  a directory the server could not watch present with `changes` `0`
  and no change under it sent, and lost events answered by a fresh
  snapshot. The root of the tree is the directory the request named,
  and every `path` is a sequence of components from that root.
- **Left out.** `/proc`, `/sys` and `/dev` are left out of every
  subtree, as of every tree. No other path is left out: the paths a
  tree scope's request names do not apply to a FUSE serve.
- **Every channel is whole.** Each filetree channel begins with its
  own snapshot. Two filetree channels on one scope are two streams,
  and each reports every change.
- **Ended with the scope.** A filetree channel has no cancel of its
  own: the client ends it by ending the scope, and not otherwise. The
  scope's cancel ends the channel with the scope, and the server
  sends no channel response finish for the channel then, as
  [Cancels](../../../../03_Frames/06_Cancels/) provides.
