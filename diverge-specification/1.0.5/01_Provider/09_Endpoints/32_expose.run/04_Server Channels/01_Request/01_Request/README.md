---
summary: 'The payload of the channel request the server sends: one JSON object, the request id and the head of the HTTP request, with no tag.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/frontend/request.rs
---

```text
[request JSON …]
```

```json
{"request_id":7,"method":"GET","path":"/items?page=2","headers":[["accept","*/*"]]}
```

- **No tag.** The server opens one kind of channel on an expose run
  scope, so its channel request carries no tag: the payload is one
  JSON object, read as [Notation](../../../../#notation) provides.
- **`request_id`.** An integer from `0` to `4294967295`: the id the
  server minted for the request. The client quotes it, as four bytes
  big-endian, in the channel request of its half.
- **`method`.** A string: the method of the HTTP request, as HTTP
  writes it.
- **`path`.** A string: the part of the request's URL that follows
  the exposure's path, the query included. It begins with `/`, and
  it is exactly `/` where nothing follows the exposure's path.
- **`headers`.** An array of two-element arrays of strings, each a
  header name and its value, in the order the request carries them. A
  name may occur more than once. No name is `diverge.network`,
  compared without regard to case. Absent, the request carries no
  header.
- **The members are the object's own.** `method`, `path` and
  `headers` are members of the object itself, beside `request_id`.
  No member named `head` contains them.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/expose/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and the head by `diverge-sdk-rs/src/shared/containers/frontend/request.rs`:

```rust
{{ request }}
```
