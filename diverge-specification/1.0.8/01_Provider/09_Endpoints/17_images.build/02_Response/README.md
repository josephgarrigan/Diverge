---
summary: 'Zero or more responses of the byte 0 followed by one line of the build’s output; then exactly one response that is the byte 1 followed by the digest and the size of the image, the byte 2 followed by the digest the client owned already, the byte 3 alone, the byte 4 alone when something holds the context volume, the byte 5 alone when the server keeps no Store, the byte 6 followed by an error as one JSON value, or the byte 7 alone when the request names a platform the server does not build for; and the response finish.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/build/server/response/frame.rs
  built: diverge-sdk-rs/src/provider/endpoints/images/build/server/response/built.rs
  exists: diverge-sdk-rs/src/provider/endpoints/images/build/server/response/exists.rs
---

```text
[0][line_len: varint][line: utf8 …]                      per line of output
[1][digest_len: varint][digest: utf8 …][bytes: varint]   once: the image is in the client's Store
[2][digest_len: varint][digest: utf8 …]                  once: the client owned the digest already
[3]                                                      once: insufficient capacity
[4]                                                      once, alone: something holds the context volume
[5]                                                      once, alone: the server keeps no Store
[6][error JSON …]                                        once: an error
[7]                                                      once, alone: a platform the server does not build for
```

- **The sequence.** Zero or more responses of the byte `0`, each
  followed by one line; then exactly one response whose first byte
  is `1`, `2`, `3`, `4`, `5`, `6` or `7`; then the response finish. No
  response follows that response. No response of the byte `0`
  precedes a response of the byte `4`, `5` or `7`: each is the only
  response of its scope. A response finish that no response of the
  byte `1` to `7` precedes states that the request was not served, as
  [Endpoints](../../) provides; whether an image entered the
  client's Store is then not stated, and the client learns it from an
  [images.list](../../15_images.list/) scope.
- **Output.** A payload whose first byte is `0` carries one line of
  the build's output after that byte, as a varint byte length
  followed by that many bytes of UTF-8. The server sends the lines in
  the order the build's tool wrote them. This revision prescribes
  nothing about their content.
- **Built.** A payload whose first byte is `1` states that the image
  is in the client's Store, and carries its `digest` as a varint byte
  length followed by that many bytes of UTF-8, the manifest digest of
  the image as the server holds it, followed by `bytes` as a varint,
  the size of the image in bytes as the server counts it against the
  Store. The server sends it after the image is in the Store; an
  `images.list` scope the client opens after receiving it lists the
  image, and a list scope the client holds open is sent the image as
  added.
- **Exists.** A payload whose first byte is `2` states that the
  digest the build produced is the digest of an image already in the
  client's Store, and carries that `digest` as a varint byte length
  followed by that many bytes of UTF-8. Nothing entered the client's
  Store as a result of the request.
- **Insufficient capacity.** A payload whose first byte is `3` states
  that the server's Store has no room for the image and that nothing
  entered the client's Store. The server sends nothing after the byte
  `3`, and a client ignores every byte that follows it.
- **Context held.** A payload that is the byte `4` and nothing else
  states that the volume the request names as its context is held
  at the time of the request — by an operation, by a running
  container beyond what the volume's
  [mode object](../../../06_Capabilities/#the-mode-object) allows with
  `mount_many`, or by a FUSE serve beyond what it allows with
  `mount_and_fuse_serve`, as [Capabilities](../../../06_Capabilities/#the-hold)
  states for a build's context — and that nothing was built. Nothing
  entered the client's Store as a result of the request. The server
  sends it before the build begins, and bytes after it are not read.
- **Unsupported.** A payload that is the byte `5` and nothing else
  states that the server holds out no
  [`images.store`](../../../06_Capabilities/#imagesstore) capability and keeps
  no Store, or holds it out with no `build` and does not build, as [Capabilities](../../../06_Capabilities/) provides. It is the only
  response of the scope, sent before anything is looked up; bytes
  after it are not read.
- **The error.** A payload whose first byte is `6` carries an error
  after that byte, running to the end of the payload. The error is
  exactly one JSON value, in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  This revision prescribes nothing about its content. The error
  states that nothing entered the client's Store as a result of the
  request, and that the reason is neither capacity, nor an owned
  digest, nor the context's hold.
- **Platform unsupported.** A payload that is the byte `7` and
  nothing else states that a platform the request names is not one
  the server builds for: it is not among the `platforms` of the
  server's [`images.store.build`](../../../06_Capabilities/#imagesstore). It is
  the only response of the scope, sent before the context is held
  and before anything is built, and nothing entered the client's
  Store.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `7`, a payload whose bytes after `0` do not
  decode as one string, a payload whose bytes after `1` do not decode
  as the digest and the size, a payload whose bytes after `2` do not
  decode as the digest, and a payload whose bytes after `6` are not
  one JSON value are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/images/build/server/response/frame.rs`:

```rust
{{ frame }}
```

the image built by `diverge-sdk-rs/src/provider/endpoints/images/build/server/response/built.rs`:

```rust
{{ built }}
```

and the digest owned already by `diverge-sdk-rs/src/provider/endpoints/images/build/server/response/exists.rs`:

```rust
{{ exists }}
```
