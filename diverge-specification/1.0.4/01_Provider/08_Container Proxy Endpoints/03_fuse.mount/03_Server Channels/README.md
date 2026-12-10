---
summary: 'The channels the server opens on a mount scope, by tag: the nine asks a mount makes of the client, each answered by exactly one channel response.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides, when its section states. The payload of the channel request begins with one tag byte designating the ask; the remainder is the ask, which names no mount: the scope is the mount.
The client answers on the channel; what the server does with the
answer, its section states.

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

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/fuse/mount/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
