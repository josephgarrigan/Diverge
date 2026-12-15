---
summary: 'The payload is the tag byte 16 followed by the Containerfile, the optional context and the platforms, in the postcard wire format.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/build/client/request/frame.rs
  context: diverge-sdk-rs/src/provider/endpoints/images/build/client/request/context.rs
---

The payload of the request is the tag byte followed by the request in
the postcard wire format, as the postcard reading of
[Notation](../../#notation) provides:

```text
[16][containerfile_len: varint][containerfile: utf8 …][0][platforms: varint][platform_len: varint][platform: utf8 …]…
[16][containerfile_len: varint][containerfile: utf8 …][1][volume_name_len: varint][volume_name: utf8 …][components: varint][component_len: varint][component: utf8 …]…[platforms: varint][platform_len: varint][platform: utf8 …]…
```

- **`containerfile`.** The Containerfile, UTF-8, preceded by its byte
  length as a varint. The server builds from it verbatim.
- **`context`.** One byte: `0`, the build has no context; or `1`,
  followed by the context. The context is the `Context` defined
  below: `volume_name` as a varint byte length followed by that many
  bytes of UTF-8, the `name` of a volume in the client's
  [volumes.list](../../04_volumes.list/) listing; followed by
  `volume_relative_path` as a varint count of components followed by
  each component as a varint byte length and that many bytes of
  UTF-8, the path of the directory relative to the volume, empty for
  the volume itself. A component that is empty, `.` or `..` is
  answered with an error. The context carries no mode: a build writes
  nothing into it.
- **`platforms`.** The platforms the image is built for: a varint
  count, at least `1`, followed by that many platforms, each UTF-8
  preceded by its byte length as a varint. A platform is a string of
  two parts, `os/architecture`, or of three, `os/architecture/variant`,
  each part one or more of the lowercase letters, the digits, `.`,
  `_` and `-`: `linux/amd64`, `linux/arm64`. No platform appears
  twice. A request with no platform, a platform that is not of that
  form, and a platform that appears twice do not decode. One platform
  builds an image for it; more than one build an index with one image
  per platform.
- **No name.** The request names no image. The image is named by the
  digest the build produces.
- **Bytes after the request.** A server ignores every byte that
  follows the `platforms` field. A request whose payload extends past
  the request is not malformed.
- **Malformed.** A payload with no byte, a payload whose first byte
  is not `16`, and a payload whose bytes after the tag do not decode
  as the request are malformed. [Endpoints](../../) states how a
  server answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/images/build/client/request/frame.rs`:

```rust
{{ frame }}
```

and the context by `diverge-sdk-rs/src/provider/endpoints/images/build/client/request/context.rs`:

```rust
{{ context }}
```
