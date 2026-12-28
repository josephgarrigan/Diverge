---
summary: 'The payload is the tag byte 21 followed by exactly one JSON object, the image, which names the one image the scope asks about by manifest digest and by zero or more references.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/client/request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/oci/has/request/request.rs
---

The payload of the request is the tag byte followed by exactly one
JSON object, the image, running to the end of the payload:

```text
[21][image JSON …]
```

- **The image.** An object of two members:
  `{"digest":"<algorithm>:<hex>","references":[{"registry":"…","name":"…"}]}`,
  the form the `image` of a
  [containers.tools.run request](../../02_containers.tools.run/01_Request/)
  has.
- **`digest`.** The manifest digest of the image, of the form
  `<algorithm>:<hex>`. The digest identifies the image.
- **`references`.** An array of objects, each of two members:
  `registry`, a registry host with no scheme and no path, as
  `docker.io` or `registry.example.com:5000`; and `name`, a
  repository path at that registry with no host and no tag, as
  `library/nginx`. A server obtains a referenced image as
  `<registry>/<name>@<digest>`. The member is absent when the array
  is empty.
- **The references locate.** A reference does not identify the image:
  every registry that serves the bytes the digest names serves the
  same image. The server consults a referenced registry only where the
  registry is in its
  [`images.registries`](../../../06_Capabilities/#imagesregistries), and
  ignores a reference that names a registry not in it.
- **No other member.** The request states no source. It carries no
  member that asks the server to look in, or to omit, either source;
  the server answers from the sources that
  [images.read](../) states.
- **One image.** The request names exactly one image. Every channel of
  the scope is an ask about that image, as
  [images.read](../) states.
- **Malformed.** A payload with no byte, a payload whose first byte is
  not `21`, and a payload whose bytes after the tag do not parse as
  the image are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by
`diverge-sdk-rs/src/provider/endpoints/images/read/client/request/frame.rs`,
read as [Notation](../../#notation) provides:

```rust
{{ frame }}
```

and the image it carries by `diverge-sdk-rs/src/shared/containers/oci/has/request/request.rs`:

```rust
{{ request }}
```
