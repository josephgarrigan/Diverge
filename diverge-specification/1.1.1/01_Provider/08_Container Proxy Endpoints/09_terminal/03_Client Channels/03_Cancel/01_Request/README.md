---
summary: 'The payload of the channel request: the tag byte 2.'
files:
  input: diverge-sdk-rs/src/shared/containers/terminal/input.rs
---

```text
[2]
```

- **No parameter.** The byte `2` is the whole of the payload. The
  server ignores every byte after it.

The channel request is defined by `diverge-sdk-rs/src/shared/containers/terminal/input.rs`:

```rust
{{ input }}
```
