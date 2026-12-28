---
summary: 'The channels the server opens on the scope, by tag: what it asks the client for on its own account, and every ask of the container relayed as a channel.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as [Channels](../../../03_Frames/04_Channels/) provides, when its section states. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client answers on the channel; what the server does with the answer, its section states.

| Tag | Channel |
|-----|---------|
| `0` | [oci-manifest](01_OCI%20manifest/) |
| `1` | [oci-blob](02_OCI%20blob/) |
| `2` | [oci-has](03_OCI%20has/) |
| `3` | [registration](04_Registration/) |
| `4` | [write-bytes](05_Write%20bytes/) |
| `5` | [postgres](06_Postgres/) |
| `6` | [mcp-list-tools](07_MCP%20list%20tools/) |
| `7` | [mcp-list-resources](08_MCP%20list%20resources/) |
| `8` | [mcp-call-tool](09_MCP%20call%20tool/) |
| `9` | [mcp-read-resource](10_MCP%20read%20resource/) |
| `10` | [mcp-notifications](11_MCP%20notifications/) |
| `11` | [fuse-read](12_FUSE%20read/) |
| `12` | [fuse-write](13_FUSE%20write/) |
| `13` | [fuse-list](14_FUSE%20list/) |
| `14` | [fuse-remove](15_FUSE%20remove/) |
| `15` | [fuse-rename](16_FUSE%20rename/) |
| `16` | [fuse-mkdir](17_FUSE%20mkdir/) |
| `17` | [fuse-stat](18_FUSE%20stat/) |
| `18` | [fuse-truncate](19_FUSE%20truncate/) |
| `19` | [fuse-setattr](20_FUSE%20setattr/) |
| `20` | [oci-prove](21_OCI%20prove/) |
| `21` | [civilization](22_Civilization/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
