---
summary: 'Tag 1: a client asks the server to run a tool container from an image with limits; the server obtains the image from the client’s Store, a registry or the client, makes the nonce check where the client supplied it, deploys, injects the proxy, connects to it and begins it with the arguments, mints the id and has the client register the container — hold it to the permissions it declared — sends exactly one id, relays the container’s activity, and relays and serves every channel until the run ends.'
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
   The server refuses a request that names an image it will not
   supply.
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
   with `memory` and `disk` as limits, the container proxy injected into
   the container and started, and TCP port `14979` of the container
   reachable to the server. The deploy is complete when the proxy
   accepts a WebSocket connection at that port. The server sets no
   environment from the request. A deploy that does not complete is the
   run's error.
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
5. **The server registers the container.** The `Begun` the proxy answers
   carries the name the container's MCP server gives itself and the
   permissions the container's program declared, and no dependencies: a
   tool container declares none. The server keeps the name for the id of
   step 7. The server mints the id of step 7 first and enters the
   container among those it runs. When the list of permissions is not
   empty, the server opens exactly one
   [registration](04_Server%20Channels/16_Registration/) channel on the
   scope carrying the id and the permissions verbatim, and reads the
   answer to its finish. A deploy lets the run go on. An error on the
   channel, a channel response finish that no channel response precedes
   on it, and a client that is gone are the run's error, and the server
   stops the container. When the list is empty the server opens no
   registration channel.
6. **The server holds what the client opened.** A channel the client
   opens before the server sends the id is served after the id, in
   the order opened, and is neither refused nor read before the
   registration channel, when one was opened, has ended.
7. **The server sends the id.** The id is a string the server chose in
   step 5, unique among the containers it is running, and not derivable
   from the request, from the identity of the connection, or from any
   other id. The server sends it as exactly one response, which carries,
   beside the id and the source of the image, the name the proxy's
   `Begun` stated in step 5, verbatim. From that moment the container is
   running for the client, and a request of the client's that names the
   id finds it. After the id, the server sends `Active` and `Inactive`
   as the proxy sends them on the begin scope, each exactly as the proxy
   sent it, and no other response on the scope but the one the
   [response](02_Response/) states.
8. **The server serves the scope.** Concurrently, for as long as the
   scope lives: every channel the proxy opens on the begin scope is
   relayed to the client
   as a channel the server opens; every channel the client opens is
   served as its section defines.
9. **The server ends the run.** When it receives the client's
   [cancel](03_Client%20Channels/01_Cancel/), when the proxy's
   connection ends, or when the client's connection ends,
   the server stops the container, ends every channel task, and
   sends the response finish. After the id, the server sends no
   error on the main stream. The finish that
   ends a running container carries none.

## The rules that hold throughout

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
- **What the server never does.** The server never sends a second id.
