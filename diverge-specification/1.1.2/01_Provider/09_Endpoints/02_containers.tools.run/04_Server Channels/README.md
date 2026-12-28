---
summary: 'The channels the server opens on the scope, by tag: what it asks the client for on its own account, and every ask of the container relayed as a channel.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as [Channels](../../../03_Frames/04_Channels/) provides, when its section states. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client answers on the channel; what the server does with the answer, its section states.

| Tag | Channel |
|-----|---------|
| `0` | [oci-manifest](01_OCI%20manifest/) |
| `1` | [oci-blob](02_OCI%20blob/) |
| `2` | [oci-has](03_OCI%20has/) |
| `3` | [write-bytes](04_Write%20bytes/) |
| `4` | [postgres](05_Postgres/) |
| `5` | [civilization](06_Civilization/) |
| `6` | [fuse-read](07_FUSE%20read/) |
| `7` | [fuse-write](08_FUSE%20write/) |
| `8` | [fuse-list](09_FUSE%20list/) |
| `9` | [fuse-remove](10_FUSE%20remove/) |
| `10` | [fuse-rename](11_FUSE%20rename/) |
| `11` | [fuse-mkdir](12_FUSE%20mkdir/) |
| `12` | [fuse-stat](13_FUSE%20stat/) |
| `13` | [fuse-truncate](14_FUSE%20truncate/) |
| `14` | [fuse-setattr](15_FUSE%20setattr/) |
| `15` | [registration](16_Registration/) |
| `16` | [oci-prove](17_OCI%20prove/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
