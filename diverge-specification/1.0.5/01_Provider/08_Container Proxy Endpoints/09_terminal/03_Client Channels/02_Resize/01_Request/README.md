---
summary: 'The payload of the channel request: the tag byte 1 and what follows it.'
files:
  input: diverge-sdk-rs/src/shared/containers/terminal/input.rs
---

```text
[1][size JSON …]
```

- **`cols`, `rows`.** The terminal's new size, as the
  [request](../../../01_Request/) states them.

The channel request is defined by `diverge-sdk-rs/src/shared/containers/terminal/input.rs`:

```rust
{{ input }}
```
