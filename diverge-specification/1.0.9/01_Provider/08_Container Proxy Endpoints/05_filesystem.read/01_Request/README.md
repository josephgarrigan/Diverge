---
summary: 'The payload is the tag byte 4 followed by the path of the file as JSON: an array of components from the root of the container.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/read/client/request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/read/request/request.rs
---

```text
[4][request JSON …]
```

- **`path`.** An array of strings: the components of the file's path
  from the root of the container. Never empty; no component empty,
  `.` or `..`, or containing `/` or NUL.
- **Malformed.** A payload that does not decode as stated is answered
  by a response finish that no response precedes.

The request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/read/client/request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/read/request/request.rs`:

```rust
{{ request }}
```
