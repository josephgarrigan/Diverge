---
summary: 'The server sends exactly one response: the byte 0 and the base URL as JSON, or the byte 1 alone when the server does not hold out expose; the response finish follows it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/url/server/response/frame.rs
---

The server sends exactly one response on the scope. The response
finish follows the response, and no frame follows the finish.

```text
[0][url JSON …]    once, the base URL, and the finish follows
[1]                once, alone, when the server does not hold out expose, and the finish follows
```

```json
{"url":"https://provider.example/3f9a"}
```

- **The sequence.** Exactly one response precedes the response
  finish, and nothing follows the finish. A response finish that no
  response precedes states that the request was not served, as
  [Endpoints](../../) provides.
- **The base URL.** A payload whose first byte is `0` carries, after
  that byte, one JSON object, read as
  [Notation](../../#notation) provides, with the member `url`, a
  string. The string is an absolute URL whose scheme is `http` or
  `https`. It does not end with `/`, and it has no query and no
  fragment.
- **Unsupported.** A payload that is the byte `1` and nothing else
  states that the server does not hold out
  [`expose`](../../../06_Capabilities/#expose). Bytes after it are
  not read.
- **Malformed.** A payload with no byte, a payload whose first byte
  is neither `0` nor `1`, and a payload whose bytes after `0` do not
  parse as the stated JSON are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/expose/url/server/response/frame.rs`:

```rust
{{ frame }}
```
