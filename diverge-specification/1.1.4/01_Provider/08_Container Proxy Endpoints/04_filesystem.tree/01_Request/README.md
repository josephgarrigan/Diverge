---
summary: 'The payload is the tag byte 3 followed by a JSON object of no member.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/client/request/frame.rs
---

```text
[3][request JSON …]
```

- **The body.** One JSON object of no member: `{}`. The request
  states nothing but its tag.
- **What is left out.** `/proc`, `/sys` and `/dev`, of every tree.
  The client chooses nothing of it.
- **Malformed.** A payload that does not decode as stated is answered
  by a response finish that no response precedes.

The request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/client/request/frame.rs`:

```rust
{{ frame }}
```
