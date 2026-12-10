---
summary: 'The payload of the channel request the server sends: the tag byte 2 and the ask.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/oci/has/request/request.rs
---

```text
[2][image JSON …]
```

- **The image.** Exactly one JSON object, the `image` of the request
  of the run, its `digest` and its `references` verbatim, in the form
  the request of [images.read](../../../../22_images.read/01_Request/) has:
  `{"digest":"<algorithm>:<hex>","references":[{"registry":"…","name":"…"}]}`,
  with `references` absent when the array is empty. The ask carries
  the same argument that [images.read](../../../../22_images.read/) takes.
- **No name.** The ask names no repository path under which the
  client holds the image. `digest` identifies the image; a reference
  locates it at a registry. The repository path the client holds the
  image under is the client's to answer.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/oci/has/request/request.rs`:

```rust
{{ request }}
```
