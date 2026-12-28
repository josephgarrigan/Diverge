---
summary: 'The parts of the Endpoints layer a server holds out, stated in the capabilities object of its info response: running containers, the Store, the registries it pulls from, and the exposure of paths; and, for every capability, the endpoints it governs and exactly what the server sends for a request past a capability it does not hold out.'
files:
  capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/capabilities.rs
  containers_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/containers_capabilities.rs
  images_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/images_capabilities.rs
---

A server serves every endpoint of the [Endpoints](../09_Endpoints/)
layer: it reads every request and answers it as that layer provides.
Some of what a request may ask, a server may not do: run
containers, keep the Store, pull from a registry, expose. Each such part is a
**capability**. The server states the capabilities it holds out in
the `capabilities` object of its [info](../09_Endpoints/23_info/) response,
and this layer defines that object and binds the server by it: for
every capability, the endpoints it governs, what the server does
where it holds the capability out, and exactly what the server sends
for a request past a capability it does not hold out.

- **The object is a fact of the server.** The server sends the same
  `capabilities` object in every `info` response it sends, on every
  connection, for as long as it runs. The object does not depend on
  the identity under which a connection was authorized, on the
  request, or on the time.
- **A capability held out is served.** A server that holds out a
  capability serves the endpoints it governs as the pages of the
  Endpoints layer state, in full, and sends none of the responses
  this layer defines for the capability's absence.
- **A capability not held out is refused as this layer states.** A
  server that does not hold out a capability answers every request
  past it with exactly the response this layer names for that
  endpoint, as the first and only response on the scope, followed by
  the response finish, serves no channel on the scope, looks nothing
  up for the request, holds nothing, fetches nothing, deploys
  nothing and changes nothing. The server sends no error, no other
  refusal and no bare finish in place of the response named.
- **Every page of the Endpoints layer is read with this one.** A
  requirement of an endpoint page that a capability governs holds
  where the server holds the capability out; where it does not, the
  response this layer names is the whole of the server's answer, and
  the endpoint page's requirements on what follows the request do
  not arise.

## The object

The `capabilities` member of the info response is one JSON object,
read as [Notation](../09_Endpoints/#notation) provides, with the members
tabulated. Every member is optional. An absent member has the meaning
the table gives its absence, and a server that does not hold out a
capability may send the member with that value or omit it; the two
are one statement. The server sends no member this revision does not
define.

| Member | Type | Absent | Governs |
|--------|------|--------|---------|
| `containers` | object, [the containers object](#containers) | no object: the server runs no container | [containers.agents.run](../09_Endpoints/01_containers.agents.run/) and [containers.tools.run](../09_Endpoints/02_containers.tools.run/) |
| `images` | object, [the images object](#images) | the object of no member: no Store and no registry | the six image endpoints, and the `Store` and `Registry` sources of a run |
| `expose` | boolean, [`expose`](#expose) | `false`: nothing is exposed | [expose.url](../09_Endpoints/31_expose.url/) and [expose.run](../09_Endpoints/32_expose.run/) |

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/capabilities.rs`:

```rust
{{ capabilities }}
```

## `containers`

The value of `containers` is one JSON object of the member
`platforms` and at most two more, `memory_usage` and `disk_usage`. A
server holds out `containers` when it sends the object. A server that
sends no such object does not hold it out.

- **`platforms`.** An array of one or more strings, each a platform
  in the form the `platforms` of an
  [images.push request](../09_Endpoints/18_images.push/01_Request/) has, none
  appearing twice: the platforms of the containers the server runs.
  A server that holds out `containers` sends at least one.
- **A run names no platform.** Neither run request carries a
  platform. For a run whose image is an index, the server runs an
  image manifest of the index whose platform is among `platforms`;
  which one, where the index has more than one, is the server's
  choice. A run whose image has no platform among `platforms` is
  refused as the page of the run states for an image the server does
  not run.
- **`memory_usage`.** A boolean. A server that sends no such member
  sends `false`. [`containers.memory_usage`](#containersmemory_usage)
  states what it governs.
- **`disk_usage`.** A boolean. A server that sends no such member
  sends `false`. [`containers.disk_usage`](#containersdisk_usage)
  states what it governs.

The server runs containers: the agent containers of
[containers.agents.run](../09_Endpoints/01_containers.agents.run/) and the
tool containers of
[containers.tools.run](../09_Endpoints/02_containers.tools.run/), as the
pages of those endpoints define.

- **Held out.** The server serves
  [containers.agents.run](../09_Endpoints/01_containers.agents.run/) and
  [containers.tools.run](../09_Endpoints/02_containers.tools.run/) as their
  pages state.
- **Not held out.** The server runs no container. The server
  answers:
  - a [containers.agents.run](../09_Endpoints/01_containers.agents.run/)
    request with exactly one response, the byte `10` and nothing
    else, and the response finish;
  - a [containers.tools.run](../09_Endpoints/02_containers.tools.run/)
    request with exactly one response, the byte `9` and nothing else,
    and the response finish.

  The server sends the response before it checks the request's
  image. It sends no id, opens no
  channel on the scope, and answers no channel the client opens on
  the scope.

  The server sends `container_memory` and `container_disk` in every
  [capacity](../09_Endpoints/24_capacity/) response. Each carries any value,
  and a client reads neither.

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/containers_capabilities.rs`:

```rust
{{ containers_capabilities }}
```

## `containers.memory_usage`

The server states how many bytes of memory a container it runs is
using. A server holds out `containers.memory_usage` when it holds out
`containers` and the member `memory_usage` of the object is `true`.

- **Held out.** The server serves the memory-usage channel of
  [containers.agents.run](../09_Endpoints/01_containers.agents.run/03_Client%20Channels/22_Memory%20Usage/) and of
  [containers.tools.run](../09_Endpoints/02_containers.tools.run/03_Client%20Channels/32_Memory%20Usage/) as their pages
  state: it measures the container and answers with the count.
- **Not held out.** The server measures nothing. The server answers
  each memory-usage channel request with exactly one channel
  response, the byte `1` and nothing else, and the channel response
  finish.
- **The measure is the server's.** This revision does not prescribe
  how a server counts the memory a container holds. A client compares
  two counts only where the same server sent both.

## `containers.disk_usage`

The server states how many bytes a container it runs has written to
the container's own writable layer. A server holds out
`containers.disk_usage` when it holds out `containers` and the member
`disk_usage` of the object is `true`.

- **Held out.** The server serves the disk-usage channel of
  [containers.agents.run](../09_Endpoints/01_containers.agents.run/03_Client%20Channels/23_Disk%20Usage/) and of
  [containers.tools.run](../09_Endpoints/02_containers.tools.run/03_Client%20Channels/33_Disk%20Usage/) as their pages
  state: it measures the container and answers with the count.
- **Not held out.** The server measures nothing. The server answers
  each disk-usage channel request with exactly one channel response,
  the byte `1` and nothing else, and the channel response finish.
- **The measure is the server's.** This revision does not prescribe
  how a server counts what a container has written.

## `images`

The value of `images` is one JSON object of at most two members. A
member that is absent has the meaning the table gives its absence.
The server sends no member of the object this revision does not
define.

| Member | Type | Absent | Governs |
|--------|------|--------|---------|
| `store` | boolean, [`images.store`](#imagesstore) | `false`: the server keeps no Store | [images.list](../09_Endpoints/15_images.list/), [images.push](../09_Endpoints/18_images.push/), [images.merge](../09_Endpoints/19_images.merge/), [images.publish](../09_Endpoints/20_images.publish/), [images.delete](../09_Endpoints/21_images.delete/), the client's Store as a source of [images.read](../09_Endpoints/22_images.read/), and the `Store` source of a run |
| `registries` | array of strings | `[]` | the registries as a source of [images.read](../09_Endpoints/22_images.read/), the `Registry` source of a run and of an [images.push](../09_Endpoints/18_images.push/), and the registries an [images.publish](../09_Endpoints/20_images.publish/) writes to |

This page writes `images.store` for the member `store` of the object
`images`, and `images.registries` for its member `registries`.

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/images_capabilities.rs`:

```rust
{{ images_capabilities }}
```

## `images.store`

The value of `images.store` is a boolean. A server holds out
`images.store` when it sends `true`. A server that sends no such
member sends `false`, and does not hold it out.

The server keeps the Store: for each client, the images the client
owns on the server, each named by its digest alone — every image the
client pushes by [images.push](../09_Endpoints/18_images.push/) or makes by
[images.merge](../09_Endpoints/19_images.merge/), and has not deleted — held
for the client and for no other identity, as
[Image sources](../09_Endpoints/#image-sources) and the pages of those
endpoints define.

- **Held out.** The server serves [images.list](../09_Endpoints/15_images.list/),
  [images.push](../09_Endpoints/18_images.push/),
  [images.merge](../09_Endpoints/19_images.merge/),
  [images.publish](../09_Endpoints/20_images.publish/),
  and [images.delete](../09_Endpoints/21_images.delete/) as their pages
  state; the client's Store is a source from which the server answers
  and serves [images.read](../09_Endpoints/22_images.read/); and the `Store` source of
  [Image sources](../09_Endpoints/#image-sources) is a source of a run.
- **Not held out.** The server keeps no Store. The client's Store is
  not a source of [images.read](../09_Endpoints/22_images.read/), and no run's image has the
  source `Store`. The server answers:
  - an [images.list](../09_Endpoints/15_images.list/) request with exactly
    one response, the byte `4` and nothing else, and the response
    finish; it sends no image, no byte `3` and no byte `5`;
  - an [images.push](../09_Endpoints/18_images.push/) request with exactly
    one response, the byte `7` and nothing else, and the response
    finish; it sends no blob response before it, opens no channel and
    obtains nothing;
  - an [images.merge](../09_Endpoints/19_images.merge/) request with exactly
    one response, the byte `6` and nothing else, and the response
    finish; it makes nothing;
  - an [images.publish](../09_Endpoints/20_images.publish/) request with
    exactly one response, the byte `8` and nothing else, and the
    response finish; it sends no blob response before it and asks
    nothing of any registry;
  - an [images.delete](../09_Endpoints/21_images.delete/) request with
    exactly one response, the byte `2` and nothing else, and the
    response finish;
  - where [`images.registries`](#imagesregistries) is empty, an
    [images.read](../09_Endpoints/22_images.read/) request with exactly one
    response on the main stream, the byte `2` and nothing else, and
    the response finish, after which it answers no channel the client
    opens on the scope. Where `images.registries` is not empty, the
    server answers and serves an images.read scope from the
    registries alone.
- **The `images_disk` member of a capacity response.** The server
  sends the `images_disk` member of every
  [capacity](../09_Endpoints/24_capacity/) response whether or not it holds
  out `images.store`. Where it does not, the member carries any
  value, and a client does not read it.

## `images.registries`

The registries the server pulls images from: an array of strings,
each the host of one registry as a reference's `registry` member
names it — `docker.io`, `ghcr.io`, `registry.example.com:5000` — and
every registry the server pulls from is in the array.

- **The registries as a source.** Where the client's Store does not
  supply the image, the server answers and serves an
  [images.read](../09_Endpoints/22_images.read/) scope by consulting
  exactly the registries in the array that a reference of the request
  names, as `<registry>/<name>@<digest>`. A reference naming a
  registry not in the array is ignored. The registries are a source
  the server has when the array is not empty.
- **A run's image and a push's image.** A server obtains the image of a
  [containers.agents.run](../09_Endpoints/01_containers.agents.run/), of a
  [containers.tools.run](../09_Endpoints/02_containers.tools.run/) or of an
  [images.push](../09_Endpoints/18_images.push/) from a
  registry only where the registry is in the array and a reference
  of the request names it; it obtains an image from no registry the
  array does not list.
- **Empty.** An empty array, or an absent member, states that the
  server pulls from no registry. The registries are not a source the
  server has. Where [`images.store`](#imagesstore) is also `false`,
  the server answers an [images.read](../09_Endpoints/22_images.read/)
  request with exactly one response on the main stream, the byte `2`
  and nothing else, and the response finish. Where `images.store` is
  `true`, the server answers and serves an images.read scope from the
  client's Store alone. A run's image is obtained from the
  client's Store or from the client, and a push's image from the
  client, as [Image sources](../09_Endpoints/#image-sources) states, and
  from no registry.

## `expose`

The server accepts HTTP requests at URLs of its own and forwards each
to what a connected identity exposed there, as the pages of
[expose.url](../09_Endpoints/31_expose.url/) and
[expose.run](../09_Endpoints/32_expose.run/) define.

- **The value.** The value of `expose` is a boolean. A server holds
  out `expose` when it sends `true`. A server that sends no such
  member sends `false`, and does not hold it out. The capabilities
  object does not carry the URL at which an exposure is reached:
  [expose.url](../09_Endpoints/31_expose.url/) answers it.
- **Held out.** The server serves
  [expose.url](../09_Endpoints/31_expose.url/) and
  [expose.run](../09_Endpoints/32_expose.run/) as their pages state.
- **Not held out.** The server exposes nothing. The server answers:
  - an [expose.url](../09_Endpoints/31_expose.url/) request with
    exactly one response, the byte `1` and nothing else, and the
    response finish; it answers no base URL;
  - an [expose.run](../09_Endpoints/32_expose.run/) request with
    exactly one response, the byte `2` and nothing else, and the
    response finish; it exposes no path and forwards no request.
