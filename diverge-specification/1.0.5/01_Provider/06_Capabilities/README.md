---
summary: 'The parts of the Endpoints layer a server holds out, stated in the capabilities object of its info response: running containers, the Store, the registries it pulls from, and each volume mode with what may hold a volume of it; and, for every capability, the endpoints it governs and exactly what the server sends for a request past a capability it does not hold out.'
files:
  capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/capabilities.rs
  containers_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/containers_capabilities.rs
  discovery_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/discovery_capabilities.rs
  connections_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/connections_capabilities.rs
  messages_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/messages_capabilities.rs
  expose_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/expose_capabilities.rs
  volume_capabilities: diverge-sdk-rs/src/provider/endpoints/info/server/response/volume_capabilities.rs
---

A server serves every endpoint of the [Endpoints](../09_Endpoints/)
layer: it reads every request and answers it as that layer provides.
Some of what a request may ask, a server may not do: run
containers, keep the Store, pull from a registry, keep volumes of a mode, let more
than one party hold a volume at once, list the identities announced on
it, relay a daemon connection, relay a message, expose. Each such part is a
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
| `images` | object, [the images object](#images) | the object of no member: no Store and no registry | the nine image endpoints, and the `Store` and `Registry` sources of a run |
| `volumes_persistent` | object, [the mode object](#the-mode-object) | every member `false`: no volume of the mode | the eleven volume endpoints, and the volume mounts of the two runs, for a volume whose `mode` is `persistent` |
| `volumes_ephemeral` | object, [the mode object](#the-mode-object) | every member `false`: no volume of the mode | the same, for a volume whose `mode` is `ephemeral` |
| `volumes_read_only` | object, [the mode object](#the-mode-object) | every member `false`: no volume of the mode | the same, for a volume whose `mode` is `read_only` |
| `discovery` | object, [the discovery object](#discovery) | no object: no identity is announced or listed | [daemons.announce](../09_Endpoints/30_daemons.announce/) and [daemons.list](../09_Endpoints/27_daemons.list/) |
| `connections` | object, [the connections object](#connections) | no object: no daemon connection is relayed | [daemons.accept](../09_Endpoints/25_daemons.accept/) and [daemons.connect](../09_Endpoints/26_daemons.connect/) |
| `messages` | object, [the messages object](#messages) | no object: no message is relayed | [daemons.listen](../09_Endpoints/28_daemons.listen/) and [daemons.message](../09_Endpoints/29_daemons.message/) |
| `expose` | object, [the expose object](#expose) | no object: nothing is exposed | [expose.url](../09_Endpoints/31_expose.url/) and [expose.run](../09_Endpoints/32_expose.run/) |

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
  [images.build request](../09_Endpoints/17_images.build/01_Request/) has, none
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
  mounts or image, and it decides none of the volume refusals of
  [the hold](#the-hold) for the request. It sends no id, opens no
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
| `store` | object, [the store object](#imagesstore) | no object: the server keeps no Store | [images.list](../09_Endpoints/15_images.list/), [images.stat](../09_Endpoints/16_images.stat/), [images.build](../09_Endpoints/17_images.build/), [images.push](../09_Endpoints/18_images.push/), [images.delete](../09_Endpoints/21_images.delete/), the client's Store as a source of [images.read](../09_Endpoints/22_images.read/), and the `Store` source of a run |
| `registries` | array of strings | `[]` | the registries as a source of [images.read](../09_Endpoints/22_images.read/), the `Registry` source of a run and of an [images.push](../09_Endpoints/18_images.push/), and the registries an [images.publish](../09_Endpoints/20_images.publish/) writes to |

This page writes `images.store` for the member `store` of the object
`images`, and `images.registries` for its member `registries`.

## `images.store`

The value of `images.store` is one JSON object of at most one member,
`build`, an object. A server holds out `images.store` when it sends
the object, whatever the object's members. A server that sends no
such object does not hold it out.

- **`build`.** One JSON object of exactly one member, `platforms`: an
  array of one or more strings, each a platform in the form the
  `platforms` of an
  [images.build request](../09_Endpoints/17_images.build/01_Request/) has, none
  appearing twice. The object states that the server builds, and
  `platforms` states every platform it builds an image for: it
  serves [images.build](../09_Endpoints/17_images.build/) as its page
  states, and answers a request naming any other platform with the
  byte `7` alone.
- **`build` is absent.** The server holds out `images.store` and does
  not build. The server answers an
  [images.build](../09_Endpoints/17_images.build/) request with exactly one
  response, the byte `5` and nothing else, and the response finish; it
  sends no line of output before it, holds no volume and builds
  nothing. Every other requirement of this section holds for the
  server as it does for one that sends `build`: it serves
  images.list, images.stat, images.push, images.merge,
  images.publish and images.delete, and the client's Store is a source of images.read
  and of a run.

The server keeps the Store: for each client, the images the client
owns on the server, each named by its digest alone — every image the
client builds by [images.build](../09_Endpoints/17_images.build/) or pushes
by [images.push](../09_Endpoints/18_images.push/) and has not deleted — held
for the client and for no other identity, as
[Image sources](../09_Endpoints/#image-sources) and the pages of those
endpoints define.

- **Held out.** The server serves [images.list](../09_Endpoints/15_images.list/),
  [images.stat](../09_Endpoints/16_images.stat/),
  [images.build](../09_Endpoints/17_images.build/) where it sends `build`,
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
  - an [images.stat](../09_Endpoints/16_images.stat/) request with exactly
    one response, the byte `1` and nothing else, and the response
    finish;
  - an [images.build](../09_Endpoints/17_images.build/) request with exactly
    one response, the byte `5` and nothing else, and the response
    finish; it sends no line of output before it, and builds nothing;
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

## `discovery`

The server lists the identities that announce themselves on it, as
the pages of [daemons.announce](../09_Endpoints/30_daemons.announce/)
and [daemons.list](../09_Endpoints/27_daemons.list/) define.

- **The object.** The object has no member. A server that lists
  identities holds out the object, `{}`. An object with a member is
  malformed.
- **Held out.** The server serves
  [daemons.announce](../09_Endpoints/30_daemons.announce/) and
  [daemons.list](../09_Endpoints/27_daemons.list/) as their pages
  state.
- **Not held out.** The server lists no identity. The server answers:
  - a [daemons.announce](../09_Endpoints/30_daemons.announce/)
    request with exactly one response, the byte `1` and nothing else,
    and the response finish; it enters no identity in a listing;
  - a [daemons.list](../09_Endpoints/27_daemons.list/) request with
    exactly one response, the byte `6` and nothing else, and the
    response finish; it sends no identity and no byte `2`.
- **Both endpoints.** The object governs the two endpoints together.
  No server serves exactly one of the two.
- **Independent.** The object states nothing about
  [`connections`](#connections) or [`messages`](#messages). A server
  holds out any of the three objects without the others. A server
  that holds out `connections` or `messages` and no `discovery`
  serves a request that names an identity, and lists no identity for
  a client to name.

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/discovery_capabilities.rs`:

```rust
{{ discovery_capabilities }}
```

## `connections`

The server relays a daemon connection between two identities
connected to it, as the pages of
[daemons.accept](../09_Endpoints/25_daemons.accept/) and
[daemons.connect](../09_Endpoints/26_daemons.connect/) define.

- **The object.** The object has no member. A server that relays
  daemon connections holds out the object, `{}`. An object with a
  member is malformed.
- **Held out.** The server serves
  [daemons.accept](../09_Endpoints/25_daemons.accept/) and
  [daemons.connect](../09_Endpoints/26_daemons.connect/) as their
  pages state.
- **Not held out.** The server relays no daemon connection. The
  server answers:
  - a [daemons.accept](../09_Endpoints/25_daemons.accept/) request
    with exactly one response, the byte `3` and nothing else, and the
    response finish; it holds no accept scope open under the identity;
  - a [daemons.connect](../09_Endpoints/26_daemons.connect/) request
    with exactly one response, the byte `3` and nothing else, and the
    response finish; it looks up no acceptor and announces no
    connection.
- **Both endpoints.** The object governs the two endpoints together.
  No server serves exactly one of the two.
- **Independent.** The object states nothing about
  [`discovery`](#discovery) or [`messages`](#messages). A server holds
  out any of the three objects without the others.

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/connections_capabilities.rs`:

```rust
{{ connections_capabilities }}
```

## `messages`

The server relays direct messages between the identities connected to
it, at most at the rate the object states, as the pages of
[daemons.listen](../09_Endpoints/28_daemons.listen/) and
[daemons.message](../09_Endpoints/29_daemons.message/) define.

- **The object.** The object has exactly the members `messages` and
  `seconds`, each an integer from `1` to `4294967295`: at most
  `messages` sends of one identity in one window of `seconds` seconds.
  Both members are present whenever the object is present. A server
  that relays messages holds out the object; no server relays
  messages without a rate.
- **Held out.** The server serves
  [daemons.listen](../09_Endpoints/28_daemons.listen/) and
  [daemons.message](../09_Endpoints/29_daemons.message/) as their pages state,
  and counts every send against the window the
  [daemons.message](../09_Endpoints/29_daemons.message/#the-window) page defines.
- **Not held out.** The server relays no message. The server answers:
  - a [daemons.listen](../09_Endpoints/28_daemons.listen/) request with
    exactly one response, the byte `1` and nothing else, and the
    response finish; it opens no mailbox;
  - a [daemons.message](../09_Endpoints/29_daemons.message/) request with exactly
    one response, the byte `3` and nothing else, and the response
    finish; it queues nothing and counts nothing.

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/messages_capabilities.rs`:

```rust
{{ messages_capabilities }}
```

## `expose`

The server accepts HTTP requests at URLs of its own and forwards each
to what a connected identity exposed there, as the pages of
[expose.url](../09_Endpoints/31_expose.url/) and
[expose.run](../09_Endpoints/32_expose.run/) define.

- **The object.** The object has no member. A server that exposes
  holds out the object, `{}`. An object with a member is malformed.
  The URL at which an exposure is reached is no member of the object:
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

The object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/expose_capabilities.rs`:

```rust
{{ expose_capabilities }}
```

## What every server does

Every server that holds out [`containers`](#containers) makes every
FUSE mount a run request names, and every mount a client asks for on
the fuse-mount channel of a run, and
serves every [containers.fuse_serve](../09_Endpoints/03_containers.fuse_serve/)
request, as those pages state: no capability governs them, and the
`capabilities` object has no member for them.

## The volume modes

Each of `volumes_persistent`, `volumes_ephemeral` and
`volumes_read_only` is [the mode object](#the-mode-object) for
volumes whose `mode` is, respectively, `persistent`, `ephemeral` and
`read_only`, as [volumes.create](../09_Endpoints/11_volumes.create/) defines
the three modes: what the server does with a volume of the mode. A
mode object with at least one member `true` is a mode the server
holds out, and keeps volumes in; a mode object with every member
`false` — or absent, which is the same statement — is a mode the
server does not hold out.

- **Held out.** The server keeps volumes of the mode. A
  [volumes.list](../09_Endpoints/04_volumes.list/) listing of the server
  may contain a volume of the mode, and a
  [volumes.edit](../09_Endpoints/13_volumes.edit/) request may change a
  volume into the mode. Whether a
  [volumes.create](../09_Endpoints/11_volumes.create/) request may state the
  mode is the `create` member of the mode object, and is not implied
  by the mode being held out. What a running container, a FUSE serve
  and an operation may do with a volume of the mode is the mode
  object.
- **Held out without `create`.** A server may hold out a mode whose
  mode object has `create` `false`. Such a server keeps volumes of
  the mode and creates none. The server answers a
  [volumes.create](../09_Endpoints/11_volumes.create/) request whose `mode`
  is the mode with exactly one response, the byte `2` and nothing
  else, and the response finish, and creates nothing.
- **Not held out.** The server keeps no volume of the mode. No listing of
  the server contains a volume of the mode. The server answers a
  [volumes.create](../09_Endpoints/11_volumes.create/) request whose `mode`
  is the mode with exactly one response, the byte `2` and nothing
  else, and the response finish, and creates nothing. The server
  answers a [volumes.edit](../09_Endpoints/13_volumes.edit/) request whose
  change states the mode — as `Mode`, or as `Both` — and names a
  volume in the client's listing with exactly one response, the byte
  `3` and nothing else, and the response finish, and changes nothing;
  a request naming a volume not in the listing is answered with the
  error the edit page states, whatever the change.
- **None held out.** A server that holds out none of the three keeps
  no volume at all, and the eleven volume endpoints are not served.
  The server answers every request of each with exactly one
  response, the byte tabulated and nothing else, and the response
  finish; it sends nothing else on the scope, serves no channel, and
  neither lists, examines, reads, writes, walks, serves, measures,
  creates, edits nor deletes anything for the request. Such a server
  has no volume a run can name: a run request whose `volume_mounts`
  has an entry is answered with the error the run pages state for a
  volume not in the client's listing, and an
  [images.build](../09_Endpoints/17_images.build/) request naming a context
  is answered with the error its page states for a volume not in the
  client's listing.

| Endpoint | The byte, alone |
|----------|-----------------|
| [volumes.list](../09_Endpoints/04_volumes.list/) | `4` |
| [volumes.stat](../09_Endpoints/05_volumes.stat/) | `4` |
| [volumes.read](../09_Endpoints/06_volumes.read/) | `4` |
| [volumes.write](../09_Endpoints/07_volumes.write/) | `4` |
| [volumes.filetree](../09_Endpoints/08_volumes.filetree/) | `4` |
| [volumes.fuse_serve](../09_Endpoints/09_volumes.fuse_serve/) | `5` |
| [volumes.create_capacity](../09_Endpoints/10_volumes.create_capacity/) | `1` |
| [volumes.create](../09_Endpoints/11_volumes.create/) | `3` |
| [volumes.edit_capacity](../09_Endpoints/12_volumes.edit_capacity/) | `1` |
| [volumes.edit](../09_Endpoints/13_volumes.edit/) | `7` |
| [volumes.delete](../09_Endpoints/14_volumes.delete/) | `4` |
- **The `volumes_disk` member of a capacity response.** The server
  sends the `volumes_disk` member of every
  [capacity](../09_Endpoints/24_capacity/) response whether or not it holds
  out a mode object. Where it holds out none, the member carries any
  value, and a client does not read it.

## The mode object

The value of each of `volumes_persistent`, `volumes_ephemeral` and
`volumes_read_only` is one JSON object of six boolean members, each
optional, an absent member being `false`. The object with every
member `false` is the mode not held out, and is what an absent mode
member means; every rule below that speaks of a mode object absent
speaks of that object too.

| Member | `true` states that |
|--------|--------------------|
| `create` | a [volumes.create](../09_Endpoints/11_volumes.create/) request of the client may state the mode |
| `mount` | a running container of the client may mount a volume of the mode |
| `fuse_serve` | a [volumes.fuse_serve](../09_Endpoints/09_volumes.fuse_serve/) scope of the client may hold a volume of the mode |
| `mount_many` | more than one running container may mount a volume of the mode at once |
| `fuse_serve_many` | more than one FUSE serve may hold a volume of the mode at once |
| `mount_and_fuse_serve` | a running container and a FUSE serve may hold a volume of the mode at once |

- **The mode allows at most.** A mode allows at most what
  [volumes.create](../09_Endpoints/11_volumes.create/) states for it: a
  `persistent` volume may be mounted in any number of running
  containers at once, is held by at most one FUSE serve at a time,
  and is never held by a FUSE serve and a running container at once;
  an `ephemeral` or a `read_only` volume may be held by any number of
  running containers and FUSE serves at once. A server holds out no
  more than the mode allows: the `volumes_persistent` object has
  `fuse_serve_many` and `mount_and_fuse_serve` `false`, absent or
  present.
- **`create`.** The `create` member states whether the server
  creates a volume of the mode, and states nothing of a volume that
  exists. The five other members state what the server does with a
  volume of the mode that exists, and state nothing of creation. A
  server that sends `create` `true` creates a volume of the mode for
  a [volumes.create](../09_Endpoints/11_volumes.create/) request that states
  the mode, where it has the capacity. A server that sends `create`
  `false`, or omits it, answers every such request with the byte `2`
  and creates nothing. A mode object whose `create` is `true` and
  whose every other member is `false` is a mode the server holds
  out.
- **Consistency.** A server that sends `mount_many` `true` sends
  `mount` `true`. A server that sends `fuse_serve_many` `true` sends
  `fuse_serve` `true`. A server that sends `mount_and_fuse_serve`
  `true` sends `mount` `true` and `fuse_serve` `true`.
- **One running container is one holder.** A running container that
  mounts a volume at several `container_path`s of one request is one
  running container holding the volume. An
  [images.build](../09_Endpoints/17_images.build/) that names a directory
  of the volume as its context holds the volume as one running
  container does, for the life of the build.

## The hold

The server holds a volume for a running container from the moment it
accepts the run request that names the volume until the run ends;
for a FUSE serve from the moment it sends `Serving` until the
response finish; for a build naming the volume as its context from
the moment it accepts the build request until the response finish;
and to itself for a [volumes.stat](../09_Endpoints/05_volumes.stat/),
[volumes.read](../09_Endpoints/06_volumes.read/),
[volumes.write](../09_Endpoints/07_volumes.write/),
[volumes.filetree](../09_Endpoints/08_volumes.filetree/),
[volumes.edit](../09_Endpoints/13_volumes.edit/) or
[volumes.delete](../09_Endpoints/14_volumes.delete/), an **operation**,
from the moment it accepts the request until the response finish, a
delete never giving the hold back. Whether a request that would hold
a volume is served is decided by the volume's `mode`, by the mode
object the server holds out for the mode, and by who holds the
volume at the time of the request, in the order stated below, the
first rule that applies deciding; the decision and the hold it takes
are one act, between which no other hold of the volume is taken or
given back and no edit of the volume lands.

- **No containers.** A server that does not hold out
  [`containers`](#containers) holds no volume for a run request and
  decides none of the rules below for it.
- **A run's volume mount.** For each distinct `volume_name` a run
  request names, in the order first named: (1) a volume not in the
  client's listing is the run's error; (2) a volume whose `mode` is
  not the `mode` of every mount naming it is `VolumeMode`, carrying
  the name and the mode the volume is in; (3) a volume of a mode
  whose object is absent, or whose `mount` is `false`, is
  `VolumeMountUnsupported`, carrying the name; (4) a volume an
  operation holds is `VolumeHeld`, carrying the name; (5) a volume a
  running container holds, where `mount_many` is `false`, is
  `VolumeMounted`, carrying the name; (6) a volume a FUSE serve
  holds, where `mount_and_fuse_serve` is `false`, is
  `VolumeFuseServed`, carrying the name; (7) otherwise the server
  holds the volume for the run. A refusal of any volume gives back
  every volume held for the request before it, and the server
  fetches nothing and deploys nothing for the request. The run pages
  state each response's form.
- **A FUSE serve.** For the volume a [volumes.fuse_serve](../09_Endpoints/09_volumes.fuse_serve/)
  request names: (1) a volume not in the client's listing is the
  error; (2) a volume whose `mode` is not the request's `mode` is
  `VolumeMode`, carrying the name and the mode the volume is in; (3)
  a volume of a mode whose object is absent, or whose `fuse_serve` is
  `false`, is `Unsupported`; (4) a volume an operation holds is
  `Held`; (5) a volume another FUSE serve holds, where
  `fuse_serve_many` is `false`, is `FuseServed`; (6) a volume a
  running container holds, where `mount_and_fuse_serve` is `false`,
  is `Mounted`; (7) otherwise the server holds the volume for the
  FUSE serve. That page states each response's form.
- **An operation.** For the volume an operation names: (1) a volume
  not in the client's listing is the error; (2) a volume another
  operation holds is `Held`; (3) a volume a running container holds
  is `Mounted`; (4) a volume a FUSE serve holds is `FuseServed`; (5)
  otherwise the server holds the volume to itself for the operation.
  Each operation's page states each response's form.
- **A build's context.** For the volume an [images.build](../09_Endpoints/17_images.build/)
  request names as its context: (1) a volume not in the client's
  listing is the error; (2) a volume an operation holds, a volume a
  running container holds where the mode object is absent or its
  `mount_many` is `false`, and a volume a FUSE serve holds where the
  mode object is absent or its `mount_and_fuse_serve` is `false`, are
  each `ContextHeld`; (3) otherwise the server holds the volume for
  the build. That page states each response's form.
- **Who holds, as of the request.** A running container holds a
  volume from the moment the server holds it for the run until the
  run ends, whether or not the id has been sent. A FUSE serve holds a
  volume from `Serving` until the response finish. An operation
  holds a volume from the moment the server accepts the request until
  its response finish.

The mode object is defined by
`diverge-sdk-rs/src/provider/endpoints/info/server/response/volume_capabilities.rs`:

```rust
{{ volume_capabilities }}
```
