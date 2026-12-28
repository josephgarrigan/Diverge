---
summary: 'Tag 1: a client asks the server to run a tool container from an image with limits and mounts; the server obtains the image from the client’s Store, a registry or the client, makes the nonce check where the client supplied it, deploys, injects the proxy, connects to it and begins it with the arguments, mints the id and has the client register the container — hold it to the permissions it declared — makes every FUSE mount, sends exactly one id, relays the container’s activity, and relays and serves every channel until the run ends.'
---

A client opens the scope with a request whose payload is the tag byte
`1` followed by the request as JSON. The server runs the
container the request describes for as long as the scope lives,
sends the container's id on the scope and, after it, the proxy's
word whenever the container goes active and inactive, or an error,
and ends the scope by the response finish. This section states
what the server does, in the order it does it. It states nothing
about the client, which may open any channel at any time.

- **The request.** [Request](01_Request/) states its form and
  every constraint the server enforces on it.
- **The response.** [Response](02_Response/) states the one
  response and the sequence of the main stream.
- **The channels.** The client opens the channels that
  [Client Channels](03_Client%20Channels/) defines; the server
  opens the channels that [Server Channels](04_Server%20Channels/)
  defines. Each channel is its own section.

## The order

1. **The server reads the request.** A request whose payload does not
   decode is answered by a response finish that no response precedes,
   as [Endpoints](../) provides. A server that does not hold
   out [`containers`](../../06_Capabilities/#containers) answers every other
   request by exactly one response, the byte `9` and nothing else,
   and the finish, and does nothing of what follows. A request the
   server refuses
   is answered by exactly one response, the error, and the finish.
   The server refuses a request that names a volume not in the
   client's [volumes.list](../04_volumes.list/) listing, a mount
   whose path is the root of the container, two mounts with one path,
   a mount inside another mount, a mount path with a component that
   is empty, `.` or `..`, two FUSE mounts with one `id`, or an image
   it will not supply. Then, for each distinct volume the request names in
   `volume_mounts`, in the order first named, the server decides as
   [Capabilities](../../06_Capabilities/#the-hold) states, the first rule
   that applies deciding: a volume not in the mode its mount names is
   answered by the byte `5` followed by the name and the mode the
   volume is in; a volume of a mode the server does not mount by the
   byte `4` followed by the name; a volume under a
   [volumes.stat](../05_volumes.stat/),
   [volumes.read](../06_volumes.read/),
   [volumes.write](../07_volumes.write/),
   [volumes.filetree](../08_volumes.filetree/),
   [volumes.edit](../13_volumes.edit/) or
   [volumes.delete](../14_volumes.delete/) at the time of the
   request by the byte `1` followed by the name; a volume a running
   container holds, where the server mounts a volume of its mode
   once, by the byte `2` followed by the name; and a volume a FUSE
   serve holds, where the server does not mount a volume of its mode
   beside one, by the byte `3` followed by the name — each as exactly
   one response, and the finish; the server gives back every volume
   it held for the request, fetches nothing and deploys nothing for
   it. A request may name one
   volume more than once, at different paths.
2. **The server obtains the image.** The server obtains the image the
   digest names from exactly one source, consulting the sources in
   the order that [Image sources](../#image-sources) states
   for a run: the client's Store, a registry, the client. Where it
   consults the client, the server asks the client whether it holds
   the image on an [oci-has](04_Server%20Channels/03_OCI%20has/) channel,
   whose request is the `image` of the request; a
   manifest or a blob the server requires and does not hold it asks
   for on an [oci-manifest](04_Server%20Channels/01_OCI%20manifest/) or
   [oci-blob](04_Server%20Channels/02_OCI%20blob/) channel; and, when it holds
   every byte of the image, it makes the nonce check that
   [Possession](../../10_Shared/01_Possession/) defines on an
   [oci-prove](04_Server%20Channels/17_OCI%20prove/) channel. A check that fails
   is answered by exactly one response, `ProofFailed`, the byte
   `10` and nothing else, and the finish; the server deploys
   nothing and removes what [Image sources](../#image-sources)
   states. The server runs only the image the digest names: bytes
   that are not those the digest names are the run's error, and so is
   an image the server obtains from no source. How the server holds,
   verifies or streams what it obtains is not prescribed.
3. **The server deploys the container.** The server starts the image
   with `memory` and `disk` as limits; every volume mount resolved by
   `volume_name` against the identity under which the connection was
   authorized, descended by `volume_relative_path`, at `container_path`;
   the container proxy
   injected into the container and started; and TCP
   port `14979` of the container reachable to the server. The deploy
   is complete when the proxy accepts a WebSocket connection at that
   port. The server sets no environment from the request. A deploy
   that does not complete is the run's error.
4. **The server connects to the proxy.** The server opens exactly
   one WebSocket to port `14979` of the container, the connection of
   the [Container Proxy](../../07_Container%20Proxy/) layer, and on it, before
   anything else, the begin scope of the container's family —
   [tools.begin](../../08_Container%20Proxy%20Endpoints/02_tools.begin/),
   carrying the `arguments`, the `template` and the `image` of the
   request verbatim.
   A proxy that does not accept the connection, or that answers the
   begin with an error, is a container that did not come up: the
   server stops the container, and the failure is the run's error.
   The server opens no second connection to a container.
5. **The server registers the container.** The `Begun` the proxy
   answers carries the name the container's MCP server gives itself
   and the permissions the container's program declared,
   and no dependencies: a tool container
   declares none. The server keeps the name for the id of step 8. The server mints the id of step 8 first and enters
   the container among those it runs, so that a
   [containers.fuse_serve](../03_containers.fuse_serve/) naming the id is
   answered from now on. When the list of permissions is not empty, the
   server opens exactly one
   [registration](04_Server%20Channels/16_Registration/) channel on the scope
   carrying the id and the permissions verbatim, and reads the
   answer to its finish. A deploy lets the run go on.
   An error on the channel, a channel response finish that no
   channel response precedes on it, and a client that is gone
   are the run's error, and the server stops the container. When the
   list is empty the server opens no registration channel.
6. **The server makes every FUSE mount.** For each entry of
   `fuse_file_mounts`, and after the last of them for each entry of
   `fuse_directory_mounts`, in the order of the request, the server
   opens one mount scope on the proxy's connection, naming the path
   and the kind, and waits for its answer before opening the next. A
   mount the proxy does not make is the run's error, and the server
   stops the container. The server opens no tree scope and sends no
   response before the last mount is complete. The mounts and the
   registration proceed beside each other, and the
   server acts on the failure of either only when both have ended. A
   FUSE mount the client asks for after the id, on the
   [fuse-mount](03_Client%20Channels/13_FUSE%20Mount/)
   channel, is made as that channel states, and is a FUSE mount of
   the container from the moment it is made.
7. **The server holds what the client opened.** A channel the client
   opens before the server sends the id is served after the id, in
   the order opened, and is neither refused nor read before the last
   FUSE mount is complete and the registration channel, when one was
   opened, has ended.
8. **The server sends the id.** The id is a string the server chose
   in step 5, unique among the containers it is running, and not
   derivable from the request, from the identity of the connection,
   or from any other id. The server sends it as exactly one response,
   which carries, beside the id and the source of the image, the name
   the proxy's `Begun` stated in step 5, verbatim.
   From that moment the container is running for the client, and a
   [containers.fuse_serve](../03_containers.fuse_serve/) request of the
   client's naming the id finds it. After the id, the server sends
   `Active` and `Inactive` as the proxy sends them on the begin
   scope, each exactly as the proxy sent it, and no other
   response on the scope but the one the
   [response](02_Response/) states.
9. **The server serves the scope.** Concurrently, for as long as the
   scope lives: every channel the proxy opens on the begin scope, and
   every ask a mount makes on its own scope, is relayed to the client
   as a channel the server opens; every channel the client opens is
   served as its section defines.
10. **The server ends the run.** When it receives the client's
   [cancel](03_Client%20Channels/01_Cancel/), when the proxy's
   connection ends, or when the client's connection ends,
   the server stops the container, ends every channel task, and
   sends the response finish. After the id, the server sends no
   error on the main stream. The finish that
   ends a running container carries none.

## The rules that hold throughout

- **Who may mount a volume.** A volume whose `mode` is `ephemeral`
  or `read_only` may be mounted in any number of containers of its
  client at once, as may a volume whose `mode` is `persistent`, each
  container naming it at several paths if it likes, every container
  mounting the one volume; a `persistent` volume is held by at most
  one [volumes.fuse_serve](../09_volumes.fuse_serve/) scope at
  a time, and never by a FUSE serve beside a running container. That
  is the most a mode allows; what this server allows for
  each mode is the [mode object](../../06_Capabilities/#the-mode-object) it
  holds out — `mount`, `mount_many`, `mount_and_fuse_serve` — and
  the server refuses a request naming a volume that it does not
  mount, that a running container holds beyond what `mount_many`
  allows, or that a FUSE serve holds beyond what
  `mount_and_fuse_serve` allows, as [Capabilities](../../06_Capabilities/#the-hold)
  and the [response](02_Response/) state. The server holds every volume
  a request names, shared, from the moment it accepts the request
  until the run ends: a stat, a read, a write, a filetree, an edit or
  a delete of a volume so held is refused for as long as any run
  holds it, and a run naming a volume under one of those six is
  refused for as long as that is in flight.
- **A mount states the mode.** Every volume mount names the `mode`
  it means the volume to have. The server compares it with the
  volume's `mode` when it decides the hold, before it holds the
  volume, as [Capabilities](../../06_Capabilities/#the-hold) states:
  a volume in another mode refuses the run with `VolumeMode`, which
  carries the mode the volume is in, every volume held for the
  request before it is given back, and nothing is fetched, deployed
  or changed. A mount never changes a volume's mode; only
  [volumes.edit](../13_volumes.edit/) does.
- **The means of deployment.** This revision prescribes no runtime,
  no operating system, no virtualization, no network topology and no
  vendor. The server may deploy the container on hardware it
  operates, on infrastructure a third party supplies, or through an
  intermediary, and every requirement of this section holds however
  it deploys.
- **A program that does not listen.** A container whose program does
  not listen is served as a container whose exchanges the proxy cannot
  serve.
- **The conduit.** The server relays the bytes of every relayed
  exchange verbatim. It does not read them, does not alter them,
  does not reorder frames within one channel, and does not send an
  ask a second time. A channel the client finishes with no frame
  before the finish is relayed to the proxy as a channel response
  finish that no channel response precedes.
- **What the server never does.** The server never refuses or alters
  a FUSE ask on its own account: whether a change to a FUSE mount is
  allowed is the client's answer to that ask. The server never
  writes to a volume or a mount on its own account. The server never
  sends a second id.
