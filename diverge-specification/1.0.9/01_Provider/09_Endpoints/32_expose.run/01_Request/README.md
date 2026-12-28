---
summary: 'The payload is the tag byte 31 followed by one JSON object of exactly one member, the path of the exposure.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/client/request/frame.rs
  path: diverge-sdk-rs/src/provider/endpoints/expose/path.rs
---

The payload of the request is the tag byte followed by the request as
JSON, read as [Notation](../../#notation) provides:

```text
[31][request JSON …]
```

```json
{"path":"chat"}
```

- **`path`.** A string: the path of the exposure, which is the last
  part of the exposure's URL.
- **The path rule.** `path` is not the empty string. Every character
  of `path` is an ASCII letter, an ASCII digit, or one of the
  characters `-`, `.`, `_` and `~`. `path` is neither the string `.`
  nor the string `..`. A `path` that satisfies the rule holds no `/`
  character and is exactly one segment of the path of a URL, written
  with no character escaped.
- **No other member.** The object has the member `path` and no
  other. The request names no container: the server forwards every
  request to the exposure to the client, on the scope.
- **Malformed.** A payload with no byte is not a request of any
  endpoint. A payload whose bytes after the tag do not parse as the
  stated JSON, and an object with no `path` member, are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/client/request/frame.rs`:

```rust
{{ frame }}
```

and the path rule by `diverge-sdk-rs/src/provider/endpoints/expose/path.rs`:

```rust
{{ path }}
```
