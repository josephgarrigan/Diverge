---
summary: 'The payload of the channel request: the tag byte 1.'
files:
  input: diverge-sdk-rs/src/shared/containers/frontend/input.rs
---

```text
[1]
```

- **No parameter.** The byte `1` is the whole of the payload. The
  server ignores every byte after it.

The channel request is defined by `diverge-sdk-rs/src/shared/containers/frontend/input.rs`:

```rust
{{ input }}
```
