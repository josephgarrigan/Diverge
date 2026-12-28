---
summary: 'The three channels the server opens on a push scope, by tag, when it obtains the image from the client: the manifest, a blob, and the nonce check.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/push/server/channel_request/frame.rs
---

The server opens each of these channels on the scope, as [Channels](../../../03_Frames/04_Channels/) provides, when its section states, and only where it obtains the image of the request from the client, as [images.push](../) states. The payload of the channel request begins with one tag byte designating the channel; the remainder is the channel's request. The client answers on the channel; what the server does with the answer, its section states. The server opens no channel that asks whether the client holds the image: the request names the image.

| Tag | Channel |
|-----|---------|
| `0` | [oci-manifest](01_OCI%20manifest/) |
| `1` | [oci-blob](02_OCI%20blob/) |
| `2` | [oci-prove](03_OCI%20prove/) |

- **The order.** The server opens the oci-manifest channels first, the
  oci-blob channels after them, and one oci-prove channel for each
  image manifest it took last, after every byte of the image is held.
- **The same asks.** The requests and the answers of tags `0` and `1`
  are, byte for byte, those of the channels of the same tags of
  [containers.agents.run](../../01_containers.agents.run/04_Server%20Channels/)
  and [containers.tools.run](../../02_containers.tools.run/04_Server%20Channels/).
  The request and the answer of tag `2` are those of the oci-prove
  channel of those scopes, which carry it at tags `20` and `16`.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/images/push/server/channel_request/frame.rs`:

```rust
{{ frame }}
```
