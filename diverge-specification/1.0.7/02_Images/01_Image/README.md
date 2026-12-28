---
summary: 'An image is an OCI image of exactly one type, agent or tool; it holds exactly one document at /.diverge/DIVERGE.md and at most three icons beside it; its entrypoint starts one HTTP server on the loopback; the ports 80, 81, 82, 83 and 14979 are the proxy’s, and the image holds no proxy.'
files:
  inside: diverge-sdk-rs/src/container_proxy/inside/mod.rs
  port: diverge-sdk-rs/src/container_proxy/inside/port.rs
---

An image is an OCI image. This section states what every image holds,
what its entrypoint starts, what in the container is the proxy's and
not the image's, and the life of one container of the image.

## The type

- **Exactly one type.** An image is an agent image or a tool image.
  The `type` of the image's [document](../02_Document/) states which,
  and nothing else states it.
- **An agent image.** A container of an agent image runs an agent: a
  program that is handed messages, or exactly one structured
  decision, and reports what it does as a stream of chunks.
  [Agent](../06_Agent/) defines it.
- **A tool image.** A container of a tool image runs a server of the
  [Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25),
  and, where the document declares them, a frontend and an API.
  [Tool](../07_Tool/) defines it.
- **How a tool image is run is not the image's to state.** A caller
  runs a tool container for a tool that an agent has: because the
  program of an agent container declared a tool template of the image
  as a [dependency](../04_Program/02_Dependencies/), or because the
  caller's record of an agent lists one. One tool image is run both
  ways, and its container is registered in the same form either way.
  No member of the document states which.

## The directory `/.diverge`

- **The directory.** The directory `.diverge` at the root of the
  image's filesystem holds what the image states of itself.
- **The document.** The image holds exactly one file at the path
  `/.diverge/DIVERGE.md`. The file is a document, as
  [Document](../02_Document/) defines one. An image that holds no
  file at that path, or a file there that is not a document, does
  not conform.
- **The icons.** The image holds at most three icon files in that
  directory, as [Icons](../03_Icons/) defines them. Each is optional.
- **No other file is read.** No party reads any other file of the
  directory by reason of this specification.

## The program

- **One server.** The entrypoint of the image starts the program, and
  the program is exactly one HTTP server, as
  [Program](../04_Program/) defines it.
- **The port.** The program listens on the port that
  [Program](../04_Program/#the-address) states: the port the
  environment variable `PORT` names where it names a valid one, and
  the port `8080` otherwise.
- **Registration precedes everything.** The first request the proxy
  sends the program is the
  [registration](../04_Program/01_Registration/). The proxy sends the
  program no other request before the program has answered it.

## What is the proxy's

The provider places the proxy in the container. The image does not
hold it, does not start it and does not stop it.

| The proxy listens on | For | Defined by |
|----------------------|-----|------------|
| TCP port `80`, on the loopback | the program: the paths `/mcp`, `/daemon` and `/autonomous` | [Proxy](../05_Proxy/) |
| TCP port `81`, on the loopback | the program's Postgres driver: the compartment of the scope `instance` | [Postgres](../05_Proxy/03_Postgres/) |
| TCP port `82`, on the loopback | the program's Postgres driver: the compartment of the scope `template` | [Postgres](../05_Proxy/03_Postgres/) |
| TCP port `83`, on the loopback | the program's Postgres driver: the compartment of the scope `image` | [Postgres](../05_Proxy/03_Postgres/) |
| TCP port `14979`, on every interface | the provider's server | [Container Proxy](../../01_Provider/07_Container%20Proxy/) |

- **The program binds none of the five.** The program does not
  listen on TCP port `80`, on TCP port `81`, on TCP port `82`, on TCP
  port `83` or on TCP port `14979`, on any interface.
- **The environment variable `PORT` does not name one of the five.**
  An image whose program listens on a port the proxy listens on does
  not conform.
- **The program dials the four loopback ports only.** The program may
  open connections to port `80`, to port `81`, to port `82` and to
  port `83` on the loopback, as
  [Proxy](../05_Proxy/) provides. The program opens no connection to
  port `14979`.

## The life of a container

- **The arguments are fixed.** A container is made with exactly one
  JSON value, its **arguments**. The proxy hands the program the
  arguments exactly once, in the registration, and they do not
  change for the life of the container.
- **One registration.** A container is registered exactly once. A
  program that has answered a registration with a `2xx` refuses every
  later registration, as
  [Registration](../04_Program/01_Registration/#the-status) states.
- **Every start is a new container.** A container that has stopped
  is not registered again. A later run of the same record is another
  container, which is registered anew: its program declares its
  dependencies and its permissions again, and nothing the program of
  the earlier container declared is carried over by the proxy.
- **The container is stopped by the provider.** The provider stops
  the container. A program whose server has stopped listening is
  [a program that does not listen](../04_Program/#a-program-that-does-not-listen).

The interface as a whole is stated by `diverge-sdk-rs/src/container_proxy/inside/mod.rs`:

```rust
{{ inside }}
```

The port the program listens on is defined by `diverge-sdk-rs/src/container_proxy/inside/port.rs`:

```rust
{{ port }}
```
