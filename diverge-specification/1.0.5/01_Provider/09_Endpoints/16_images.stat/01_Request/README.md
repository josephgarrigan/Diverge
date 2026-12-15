---
summary: 'The payload is the tag byte 15 followed by the digest of the image as a varint length and UTF-8 bytes, in the postcard wire format.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/stat/client/request/frame.rs
---

The payload of the request is the tag byte followed by the request in
the postcard wire format, as the postcard reading of
[Notation](../../#notation) provides:

```text
[15][digest_len: varint][digest: utf8 …]
```

- **`digest`.** The manifest digest of the image, UTF-8, of the form
  `<algorithm>:<hex>`, preceded by its byte length as a varint. It is
  the `digest` of an image in the client's
  [images.list](../../15_images.list/) listing.
- **Bytes after the request.** A server ignores every byte that
  follows the `digest` field. A request whose payload extends past the
  request is not malformed.
- **Malformed.** A payload with no byte, a payload whose first byte
  is not `15`, and a payload whose bytes after the tag do not decode
  as the request are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/images/stat/client/request/frame.rs`:

```rust
{{ frame }}
```
