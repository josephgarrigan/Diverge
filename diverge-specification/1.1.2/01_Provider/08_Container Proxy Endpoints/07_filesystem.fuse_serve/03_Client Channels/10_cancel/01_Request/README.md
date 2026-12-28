---
summary: 'The payload of the channel request: the tag byte 9 and the request of the channel.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs
---

```text
[9]
```

- **The form.** The payload is exactly the one byte `9`.
- **Bytes after the tag.** A server ignores every byte that follows
  the tag: a payload that begins with the byte `9` is the cancel.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/client/channel_request/frame.rs`:

```rust
{{ frame }}
```
