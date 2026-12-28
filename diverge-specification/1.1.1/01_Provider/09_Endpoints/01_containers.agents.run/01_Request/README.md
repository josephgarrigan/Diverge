---
summary: 'The payload is the tag byte 0 followed by the request as JSON: the image, the template id, which record of the template the container is, the limits, the mounts and the arguments.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/client/request/frame.rs
  container: diverge-sdk-rs/src/shared/containers/request/container.rs
  which: diverge-sdk-rs/src/shared/containers/request/which.rs
  image: diverge-sdk-rs/src/shared/containers/request/image.rs
  volume_mount: diverge-sdk-rs/src/shared/containers/request/volume_mount.rs
  fuse_mount: diverge-sdk-rs/src/shared/containers/request/fuse_mount.rs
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
  the agent has none. The type that carries `owner` admits a third
  form, an object of exactly one member, `civilization`, which names a
  tool that another civilization runs: such a tool has no container of
  the client's, and a client sends that form on no run request. An agent is named by its template and its
  index, and a tool by its template and its owner: the request of an
  agent container carries `index`, and the request of a tool
  container carries `owner`. A tool has no index. The server carries the member
  verbatim in the begin scope's request beside `template`, so the
  container's program is told which record it is, and reads it for
  nothing else.
- **`memory`, `disk`.** Limits in bytes: the memory the container may
  use, and the bytes the container may write to its own filesystem.
  Neither governs a mount. The `overlay_disk` of a mount governs
  what the container may write into an `ephemeral` volume.
- **`overlay_disk`.** A member of a mount in `volume_mounts`: an
  integer, the most bytes the mount's own layer holds. The layer
  holds every change the container makes to an `ephemeral` volume
  and is discarded when the container ends. A mount whose `mode` is
  `ephemeral` carries the member. A mount whose `mode` is
  `persistent` or `read_only` does not carry it. The server refuses,
  with an error, a run in which a mount carries the member and its
  `mode` is not `ephemeral`, and a run in which a mount's `mode` is
  `ephemeral` and the mount does not carry it.
- **The reservation.** The server sets aside, for the life of the
  container, `disk` and the `overlay_disk` of every mount, out of
  the quantity that [capacity](../../24_capacity/) reports as
  `container_disk`. Where that quantity does not cover their sum, the
  server refuses the run with an error and sets nothing aside. A
  request that names one volume at several paths states one
  `overlay_disk` for each mount, and each is set aside.
- **The limit.** The server lets the container write no more into
  the layer of a mount than the `overlay_disk` of that mount. A
  write that would exceed it fails inside the container, and the
  container continues. An `overlay_disk` of `0` is a volume into
  which the container writes nothing.
- **`volume_mounts`.** Ordered; the server applies them in order.
  `volume_name` is a `name` in the client's listing; `volume_relative_path`
  and `container_path` are components. An empty `container_path`
  names the root, which the server refuses. What becomes of the
  changes the container makes to the volume is the volume's `mode`,
  as the client's listing reports it: `persistent`, every change is
  in the volume when the container ends; `ephemeral`, the volume is
  as it was before the run, and the container sees the volume's
  content as of its start; `read_only`, the container cannot change
  it. `mode` is the mode the mount means the volume to have, one of
  the strings `persistent`, `ephemeral` and `read_only`. A mount
  does not change the volume's mode: a volume whose mode differs
  from `mode` refuses the run, as the [response](../02_Response/) states. A request may name one
  volume at several paths; it is one running container holding the
  volume, and it
  names one mode for it, a request naming it under two modes being
  refused the same way.
- **`fuse_file_mounts`, `fuse_directory_mounts`.** Each names a path
  and an `id` the client chose. Every one is mounted before the id
  is sent. A directory mount is a tree the client serves: every entry
  beneath its root is created, written, renamed and removed by the
  container, each change one ask to the client, and the root alone
  cannot be removed or renamed. A file mount is one file, overwritten
  in place and never removed, renamed or replaced. Whether a change
  is allowed is the client's answer to the ask; the server enforces
  nothing.
- **Paths.** No component of any mount's path is empty, `.` or `..`.
  No two mounts have one path. No mount lies inside another mount: a
  volume mount inside a FUSE mount no more than a FUSE mount inside a
  volume mount. No mount's path is the root.
- **Ids.** No two FUSE mounts, on either list, have one `id`.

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

and by `diverge-sdk-rs/src/shared/containers/request/volume_mount.rs`:

```rust
{{ volume_mount }}
```

and by `diverge-sdk-rs/src/shared/containers/request/fuse_mount.rs`:

```rust
{{ fuse_mount }}
```
