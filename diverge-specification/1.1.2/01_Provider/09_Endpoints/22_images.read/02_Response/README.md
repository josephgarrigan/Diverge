---
summary: 'The server sends exactly one response, first: the byte 0 followed by the platforms it can supply as one JSON array when it holds the image, exactly the byte 1 when it does not, exactly the byte 2 when it has neither a Store nor any registry, or the byte 3 followed by an error as one JSON value; the response finish follows the byte 1, the byte 2 or the error at once, and follows the byte 0 when the client cancels or its connection ends.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/images/read/server/response/frame.rs
---

The server sends exactly one response on the main stream, as the first
frame of the main stream. No further response follows it. The response
finish follows it, and no frame follows the finish.

```text
[0][platforms JSON …]  once, first: the server holds the image; the scope stays open
[1]                    once, alone: the server does not hold the image
[2]                    once, alone: the server has neither a Store nor any registry
[3][error JSON …]      once, alone: no answer
```

- **The sequence after a refusal.** After the byte `1`, the byte `2`
  or an error, the response finish follows the response, and the
  server answers no channel of the scope.
- **The sequence after the held answer.** After the byte `0`, the
  server sends no further response. Every answer comes on the channel
  of the ask it answers. The response finish follows the client's
  [cancel](../03_Client%20Channels/04_Cancel/), or the end of the
  client's connection ends the scope. The server sends no answer to
  an ask still open when it receives the cancel.
- **Held.** A payload whose first byte is `0` states that the server
  can supply the image the digest names from the client's Store,
  where the client owns the digest, or otherwise from a registry in
  its [`images.registries`](../../../06_Capabilities/#imagesregistries) that a
  reference of the request names, as
  [images.read](../) states. It states what the
  server determined at the time of the answer, names no source, and
  reserves nothing.
- **The platforms.** The bytes after the byte `0`, running to the end
  of the payload, are exactly one JSON array of strings. Each string
  is one platform of the image that the server can supply, in the
  form the `platforms` of an
  [images.build request](../../17_images.build/01_Request/) has,
  and no string occurs twice. Where the server supplies the image
  from the client's Store, the array holds exactly the platforms the
  server holds of the image for the client, the `platforms` that
  [images.list](../../15_images.list/) reports. Where the server
  supplies the image from a registry, the array holds every platform
  the manifest of the image names. The array is empty where the
  server cannot determine the platforms. The request names no
  platform, and the server sends the platforms exactly once.
- **Not found.** A payload that is the byte `1` and nothing else
  states that the server cannot supply the image from either source.
  It states no reason and names no source.
- **Unsupported.** A payload that is the byte `2` and nothing else
  states that the server holds out no
  [`images.store`](../../../06_Capabilities/#imagesstore) capability and that
  its [`images.registries`](../../../06_Capabilities/#imagesregistries) is
  empty, as [Capabilities](../../../06_Capabilities/) provides. The server sends
  it before anything is looked up.
- **No bytes after the answer.** The server sends nothing after the
  byte `1` or the byte `2`, and a client ignores every byte that
  follows either of them.
- **The error.** A payload whose first byte is `3` carries an error
  after that byte, running to the end of the payload. The error is
  exactly one JSON value, in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  This revision prescribes nothing about its content. The error
  states that the server did not answer the question and that nothing
  was determined about the image.
- **Not served.** A response finish that no response precedes states
  that the server will not serve the request, as
  [Endpoints](../../) provides for a request not served. The
  server serves no channel after it.
- **Malformed.** A payload with no byte, a payload whose first byte is
  none of `0`, `1`, `2` and `3`, a payload whose bytes after `0` are
  not one JSON array of strings, and a payload whose bytes after `3`
  are not one JSON value are malformed.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/images/read/server/response/frame.rs`:

```rust
{{ frame }}
```
