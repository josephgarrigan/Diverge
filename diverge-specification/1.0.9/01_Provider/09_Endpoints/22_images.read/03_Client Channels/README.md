---
summary: 'The ten channels the client opens on an images.read scope, by tag: the manifest and blob asks of a run scope with the client and the server exchanged, the proof of Possession over the scope’s image, the cancel that ends the scope, the image’s /.diverge/DIVERGE.md, its three icons, the word that the client needs no more looked for, and the cancel of one blob ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs
---

The client opens each of these channels on the scope, as
[Channels](../../../03_Frames/04_Channels/) provides. The payload of the channel
request begins with one tag byte designating the channel; the
remainder is the channel's request. Tags `0` and `1` are, byte for
byte, the asks of tags `0` and `1` the server makes of a client on a
[containers.agents.run](../../01_containers.agents.run/04_Server%20Channels/)
or [containers.tools.run](../../02_containers.tools.run/04_Server%20Channels/)
scope — the same tags, the same request bodies, the same answers —
with the client asking and the server answering. Tag `2` carries,
byte for byte, the `prove` ask that [Possession](../../../10_Shared/01_Possession/#the-ask)
defines, with the client asking and the server answering. Tag `4`
asks for the [document](../../../10_Shared/02_Document/) of the image of the scope.
Tags `5`, `6` and `7` each ask for one [icon](../../../10_Shared/03_Icon/) of the
image of the scope. Tag `8` states that the client needs nothing more
looked for. The server answers
each on its channel as its section states, and answers a channel
request that does not decode by a channel response finish that no
channel response precedes.

| Tag | Channel |
|-----|---------|
| `0` | [oci-manifest](01_OCI%20manifest/) |
| `1` | [oci-blob](02_OCI%20blob/) |
| `2` | [oci-prove](03_OCI%20prove/) |
| `3` | [cancel](04_Cancel/) |
| `4` | [info](05_Info/) |
| `5` | [icon-svg](06_Icon%20SVG/) |
| `6` | [icon-512](07_Icon%20512/) |
| `7` | [icon-64](08_Icon%2064/) |
| `8` | [enough](09_Enough/) |
| `9` | [oci-blob-cancel](10_Oci%20Blob%20Cancel/) |

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
