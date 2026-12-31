---
summary: 'The payload is the tag byte 0 followed by the request as JSON: the image, the template id, which record of the template the container is, the limits and the arguments.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/request/frame.rs
  container: diverge-sdk-rs/src/shared/containers/request/container.rs
  which: diverge-sdk-rs/src/shared/containers/request/which.rs
  image: diverge-sdk-rs/src/shared/containers/request/image.rs
---

The payload of the request is the tag byte followed by the container
as JSON, read as [Notation](../../#notation) provides.

```text
[0][container JSON …]
```

- **`image`.** An object of two fields: `{"digest":…,"references":…}`.
  `digest` is `<algorithm>:<hex>`, the manifest digest, which
  identifies the image; `references` is an array of objects of
  `registry` and `name`, each a registry host and a repository path
  under which the bytes may be fetched, absent when empty, as
  [images.read](../../22_images.read/01_Request/) states them. The
  `image` is the form of the request of
  [images.read](../../22_images.read/01_Request/), and is the request of
  the run's [oci-has](../04_Server%20Channels/03_OCI%20has/) ask. The request
  names no source: the server consults the sources in the order that
  [Image sources](../../#image-sources) states for a run. The
  server carries the `image` verbatim, `references` included, in the
  begin scope's request beside `arguments` and `template`, so the
  container's program is told which image it runs as. The server
  supplies that value from this request. The client sends it in no
  other request, and the server asks no other party for it.
- **`template`.** A string: the id of the template the container is
  made from, as the client names it — an agent template's for an
  agent container, a tool template's for a tool container. The server carries it
  verbatim in the begin scope's request beside `arguments`, so the
  container's program is told which template it runs as, and reads
  it for nothing else.
- **`index`, `owner`.** Exactly one of the two members, beside
  `template`: which of the records made from that template the
  container is, as the client names it. `index` is an unsigned
  integer. `owner` is exactly the string `template`, or an object of
  exactly one member, `agent`, an object of `template`, a string,
  `index`, an unsigned integer, and `name`, a string, absent where
  the agent has none. An `owner` has no other form. An agent is named by its template and its
  index, and a tool by its template and its owner: the request of an
  agent container carries `index`, and the request of a tool
  container carries `owner`. A tool has no index. The server carries the member
  verbatim in the begin scope's request beside `template`, so the
  container's program is told which record it is, and reads it for
  nothing else.
- **`memory`, `disk`.** Limits in bytes: the memory the container may
  use, and the bytes the container may write to its own filesystem.
- **The reservation.** The server sets aside `disk`, for the life of
  the container, out of the quantity that
  [capacity](../../24_capacity/) reports as `container_disk`. Where
  that quantity does not cover it, the server refuses the run with an
  error and sets nothing aside.
- **`arguments`.** Any JSON value. The server relays it verbatim in
  the begin request it opens on the proxy and does not read it. What
  the value may be is what the image's `/.diverge/DIVERGE.md` states, which the
  [info](../../22_images.read/03_Client%20Channels/05_Info/) channel of an
  [images.read](../../22_images.read/) scope answers.

- **Malformed.** A payload with no byte, a payload whose first byte
  is not `0`, and a payload whose bytes after the tag do not
  parse as the request are malformed. [Endpoints](../../) states
  how a server answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/request/frame.rs`:

```rust
{{ frame }}
```

The container is defined by `diverge-sdk-rs/src/shared/containers/request/container.rs`:

```rust
{{ container }}
```

Which record the container is, is defined by `diverge-sdk-rs/src/shared/containers/request/which.rs`:

```rust
{{ which }}
```

and by `diverge-sdk-rs/src/shared/containers/request/image.rs`:

```rust
{{ image }}
```
