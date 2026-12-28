---
summary: 'The channels the client opens on a FUSE serve scope, by tag: the nine asks a FUSE mount makes, each answered by exactly one channel response from the filesystem of the container, the cancel that ends the scope, and the filetree that streams the tree of the served subtree.'
files:
  filesystem_fuse_serve_client_channel_request_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs
  volumes_fuse_serve_client_channel_request_frame: diverge-sdk-rs/src/provider/endpoints/volumes/fuse_serve/client/channel_request/frame.rs
  server_channel_request_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides, after the server's `Serving`.
The payload of the channel request begins with one tag byte
designating the channel; the remainder is the channel's request, which
names no subtree: the scope is the subtree. The channel request is,
byte for byte, the channel request of a
[volumes.fuse_serve](../../../09_Endpoints/09_volumes.fuse_serve/03_Client%20Channels/) scope: tags `0`
through `8` are the asks of a FUSE mount's scope on the container
proxy — the same tags, the same forms — tag `9` is the cancel, and tag
`10` is the filetree. The server answers each ask on its channel with
exactly one channel response and the channel response finish, answers
the filetree with a stream that ends with the scope, and answers a
channel request that does not decode by a channel response finish
that no channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [read](01_FUSE%20read/) |
| `1` | [write](02_FUSE%20write/) |
| `2` | [list](03_FUSE%20list/) |
| `3` | [remove](04_FUSE%20remove/) |
| `4` | [rename](05_FUSE%20rename/) |
| `5` | [mkdir](06_FUSE%20mkdir/) |
| `6` | [stat](07_FUSE%20stat/) |
| `7` | [truncate](08_FUSE%20truncate/) |
| `8` | [setattr](09_FUSE%20setattr/) |
| `9` | [cancel](10_cancel/) |
| `10` | [filetree](11_filetree/) |

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs`:

```rust
{{ filesystem_fuse_serve_client_channel_request_frame }}
```

and by `diverge-sdk-rs/src/provider/endpoints/volumes/fuse_serve/client/channel_request/frame.rs`:

```rust
{{ volumes_fuse_serve_client_channel_request_frame }}
```

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs`:

```rust
{{ server_channel_request_frame }}
```
