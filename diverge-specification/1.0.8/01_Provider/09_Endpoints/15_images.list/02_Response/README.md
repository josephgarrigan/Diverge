---
summary: 'Responses of the byte 0, 1 or 2 followed by one image in the postcard wire format, added, changed or removed; the byte 3, once, when the listing is whole; the byte 4, alone and first, when the server keeps no Store; or the byte 5 followed by an error as one JSON value, last; or the byte 6, alone and first, when the connection has an image listing open already; and the response finish.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/list/server/response/frame.rs
  image: diverge-sdk-rs/src/provider/endpoints/images/list/server/response/image.rs
---

```text
[0][image, postcard …]   per image added
[1][image, postcard …]   per image changed, after it was added
[2][image, postcard …]   per image removed, after it was added
[3]                      once, when the listing is whole
[4]                      once, alone: the server keeps no Store
[5][error JSON …]        at most once, last
[6]                      once, alone: a listing is open on the connection already
```

- **The sequence.** Zero or more responses of the byte `0` followed
  by one image, one per image in the client's Store when the scope
  opened; exactly one response of the byte `3` and nothing else; then
  zero or more responses of the byte `0`, `1` or `2`, each followed
  by one image, as images enter the Store, come to hold more
  platforms or a further reference, and are deleted; the response finish follows the last of
  them, when the client cancels or the client's connection ends. Or:
  the responses sent so far, exactly one response of the byte `5`
  followed by an error, and the response finish. Or: exactly one
  response of the byte `4` and nothing else, and the response finish.
  Or: exactly one response of the byte `6` and nothing else, and the
  response finish. No response follows the error. The server sends no
  response of the byte `1` or `2` before the byte `3`.
- **The image.** A payload whose first byte is `0`, `1` or `2`
  carries one image after that byte, running to the end of the
  payload. The image is the `Image` defined below, encoded as the
  postcard reading of [Notation](../../#notation) provides: its
  `digest` as a varint byte length followed by that many bytes of
  UTF-8;
  followed by `bytes` as a varint; followed by `created` as a varint;
  followed by `manifest_platforms`, by `platforms` and by
  `references`, each in the form stated below.
- **Added.** A response of the byte `0` states that the image is in
  the client's listing. The server sends it exactly once per digest
  while the image is listed: for every image listed when the scope
  opened, before the byte `3`; for an image that enters the Store
  after, when the server has sent the byte `1` of its
  [images.build](../../17_images.build/) or of its
  [images.push](../../18_images.push/), or the byte `0` of its
  [images.merge](../../19_images.merge/).
- **Changed.** A response of the byte `1` states that an image in the
  listing holds more platforms or fewer, or has a further reference,
  and carries the image as it is after the change. The server sends
  it when an [images.push](../../18_images.push/) request by the
  client has added platforms to those the Store holds of the image,
  when an [images.delete](../../21_images.delete/) request by the
  client that names platforms has deleted platforms of it, and when an
  [images.publish](../../20_images.publish/) request by
  the client has added a reference to it, and only for an image it has
  sent as added on this scope and not since as removed. A request
  that leaves the `platforms` and the `references` of the image as the
  server last sent them causes no response on this scope. Its
  `digest` and `created` equal those the image was sent as added
  with.
- **Removed.** A response of the byte `2` states that the image is no
  longer in the client's listing, and carries the image as the server
  last sent it. The server sends it only for an image it has sent as
  added on this scope and not since as removed, and exactly once for
  it.
- **Whole.** A payload that is the byte `3` and nothing else states
  that every image in the client's Store when the scope opened has
  been sent as added. A client that wants the listing once reads to
  this byte and [cancels](../03_Client%20Channels/01_Cancel/). A
  payload whose first byte is `3` is read by that byte alone; bytes
  after it are not read.
- **`digest`.** The manifest digest of the image as the server holds
  it, UTF-8, of the form `<algorithm>:<hex>`. The digest is the key of
  the listing and the only name of the image: no two images listed at
  once share a digest. A container request of the client naming this
  digest names this image, and the server runs it from the client's
  Store, as [Image sources](../../#image-sources) states.
- **No description.** The image of the listing carries no
  description. What an image is, the image states, in the
  `description` of its own [document](../../../10_Shared/02_Document/), which
  [images.read](../../22_images.read/) answers.
- **`bytes`.** The size of the image, in bytes, as the server counts
  it against the capacity of the Store.
- **`created`.** The time at which the image entered the client's
  Store — the end of its build, of its push or of its merge — in seconds since
  `1970-01-01T00:00:00Z`, unsigned.
- **`manifest_platforms`.** The platforms the manifest of the image
  names: a varint count followed by that many platforms, each UTF-8
  preceded by its byte length as a varint. For an image that is an
  index, the platform of each entry, each once, in the order of the
  index; the platform of an entry is its `os`, `/`, its
  `architecture` and, where it has a `variant`, `/` and the variant,
  and an entry that states no `os` or no `architecture` has
  `unknown` in its place. For an image that is not an index, the one
  platform its config states. The value never changes for a digest.
- **`platforms`.** The platforms of the image the client's Store
  holds, in the same form and in the order of `manifest_platforms`.
  Every platform in it is in `manifest_platforms`. The image is whole
  when the two hold the same platforms.
- **`references`.** The repositories the client published the image
  to: a varint count followed by that many references, each two
  strings, `registry` and `name`, each UTF-8 preceded by its byte
  length as a varint, in the order of the publishes. No reference
  appears twice. The count is `0` until an
  [images.publish](../../20_images.publish/) request ends in the
  byte `1`.
- **Order.** The order of the images is not prescribed. A client
  reads nothing into the position of an image.
- **A finish with nothing before it.** The request was not served, as
  [Endpoints](../../) provides, or the client cancelled before the
  server had sent anything. The server does not say which.
- **Unsupported.** A payload that is the byte `4` and nothing else
  states that the server holds out no
  [`images.store`](../../../06_Capabilities/#imagesstore) capability and keeps
  no Store, as [Capabilities](../../../06_Capabilities/) provides. It is the only
  response of the scope, sent before anything is looked up; bytes
  after it are not read.
- **Already open.** A payload that is the byte `6` and nothing else
  states that an images.list scope is open on the connection already,
  as [One open at a time](../../#one-open-at-a-time) provides. It
  is the only response of the scope, sent before anything is looked
  up; bytes after it are not read.
- **The error.** A payload whose first byte is `5` carries an error
  after that byte, running to the end of the payload. The error is
  exactly one JSON value, in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  This revision prescribes nothing about its content.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `6`, a payload whose bytes after `0`, `1` or `2`
  do not decode as one image, and a payload whose bytes after `5` are
  not one JSON value are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/images/list/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/provider/endpoints/images/list/server/response/image.rs`:

```rust
{{ image }}
```
