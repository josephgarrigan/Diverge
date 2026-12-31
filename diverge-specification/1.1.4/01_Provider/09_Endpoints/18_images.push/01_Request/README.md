---
summary: 'The payload is the tag byte 17 followed by a JSON object that names the image by manifest digest and by zero or more references, and the platforms to hold of it.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/push/client/request/frame.rs
  image: diverge-sdk-rs/src/shared/containers/request/image.rs
---

The payload of the request is the tag byte followed by the request as
JSON, running to the end of the payload:

```text
[17][request JSON …]
```

- **`image`.** An object of two fields: `{"digest":…,"references":…}`,
  the form the `image` of a
  [containers.tools.run request](../../02_containers.tools.run/01_Request/)
  has. `digest` is the manifest digest of the image, of the form
  `<algorithm>:<hex>`, and identifies the image; `references` is an
  array of objects of two fields, `registry` and `name`, as
  [images.read](../../22_images.read/01_Request/) states them, and
  is absent when there are none. A reference locates the image and
  does not identify it.
- **`platforms`.** An array of one or more strings, each a platform,
  none appearing twice. A platform is a string of two parts,
  `os/architecture`, or of three, `os/architecture/variant`, each part
  one or more of the lowercase letters, the digits, `.`, `_` and `-`:
  `linux/amd64`, `linux/arm64`. The member is required: a request
  without it, with an empty array, with a string that is not a platform,
  or with a platform twice does not parse. It names the platforms of the
  image the client's Store is to hold.
- **No name.** The request names no image other than by its digest.
- **Malformed.** A payload with no byte, a payload whose first byte
  is not `17`, and a payload whose bytes after the tag do not parse as
  the request are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by
`diverge-sdk-rs/src/provider/endpoints/images/push/client/request/frame.rs`,
read as [Notation](../../#notation) provides:

```rust
{{ frame }}
```

and the image by `diverge-sdk-rs/src/shared/containers/request/image.rs`:

```rust
{{ image }}
```
