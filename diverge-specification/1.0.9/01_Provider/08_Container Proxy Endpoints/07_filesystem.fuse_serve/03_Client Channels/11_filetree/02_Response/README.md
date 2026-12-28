---
summary: 'The sequence of channel responses that answers the channel, what ends it, and what a finish with nothing before it means.'
files:
  filesystem_fuse_serve_server_channel_response_filetree_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/server/channel_response/filetree/frame.rs
  volumes_fuse_serve_server_channel_response_filetree_frame: diverge-sdk-rs/src/provider/endpoints/volumes/fuse_serve/server/channel_response/filetree/frame.rs
  response_frame: diverge-sdk-rs/src/shared/filetree/response/frame.rs
  node: diverge-sdk-rs/src/shared/filetree/response/node.rs
---

```text
[0][filetree frame, postcard …]      the snapshot, or one change
[1][error JSON …]                    last
```

- **The sequence.** The first channel response is the snapshot, or an
  error. Zero or more channel responses follow, each one change or a
  further snapshot. An error, when the server sends one, is the last
  channel response, and the channel response finish follows it. A
  stream that no error ends is ended by the scope: at the scope's
  cancel the server sends no channel response finish for the channel,
  as [Cancels](../../../../../03_Frames/06_Cancels/) provides. A
  channel response finish that no channel response precedes states
  that the server did not serve the watch.
- **The filetree frame.** After the byte `0`, the payload is one
  filetree frame, running to the end of the payload, in the form the
  [filetree](../../../../../09_Endpoints/01_containers.agents.run/03_Client%20Channels/02_Filetree/02_Response/)
  channel of a running container defines: the same four variants,
  the same nodes, the same paths, encoded as the postcard reading of
  [Notation](../../../../../09_Endpoints/#notation) provides. Every `path` is a
  sequence of components from the root of the served subtree.
- **The snapshot.** The first channel response of every filetree
  channel is a `Snapshot` carrying the tree of the subtree as the
  container holds it at that time. A further `Snapshot` is sent
  whenever the server has lost events. Every `Snapshot` replaces the
  tree whole. A `Directory` the server could not watch has `changes`
  `0`; every other has `changes` `1`.
- **A change.** After a snapshot, one channel response is sent for
  each change the server observes in the subtree, in the order it
  observes them, in the form the running container's filetree channel
  provides: an entry that appears is `Inserted` with the node
  complete, an entry that changes is `Modified` with the node's
  complete new value, an entry that goes is `Removed`, and a rename is
  `Removed` at the path it left and `Inserted` at the path it arrived
  at.
- **Order and repetition.** As the running container's filetree
  channel provides: a channel response for one change may be sent
  more than once, a `Snapshot` may be sent at any time, and every
  channel response places or clears exactly one place in the tree.
- **The tree the client holds.** The client applies each channel
  response as the running container's filetree channel provides.
- **The error.** After the byte `1`, exactly one JSON value in the
  form defined on the [volumes.list response](../../../../../09_Endpoints/04_volumes.list/02_Response/)
  page. The server sends it when it could not watch the subtree,
  could not walk it, or lost the watch.

The channel response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/server/channel_response/filetree/frame.rs`:

```rust
{{ filesystem_fuse_serve_server_channel_response_filetree_frame }}
```

and by `diverge-sdk-rs/src/provider/endpoints/volumes/fuse_serve/server/channel_response/filetree/frame.rs`:

```rust
{{ volumes_fuse_serve_server_channel_response_filetree_frame }}
```

and by `diverge-sdk-rs/src/shared/filetree/response/frame.rs`:

```rust
{{ response_frame }}
```

and by `diverge-sdk-rs/src/shared/filetree/response/node.rs`:

```rust
{{ node }}
```
