---
summary: 'The payload of the channel request the client sends: the tag byte 6 alone.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs
---

```text
[6]
```

- **The tag.** The byte `6` and nothing more. The request names
  no image and no file: the image is the image of the scope, and the
  file is its `/.diverge/icon-512.png`.
- **Bytes after the tag.** The server ignores any bytes that follow
  the tag.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/images/read/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
