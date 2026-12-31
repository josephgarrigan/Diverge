---
summary: 'At ws://127.0.0.1:80/civilization the proxy is the civilization to the program of either type: one WebSocket connection, on which every message is one frame of the Frames layer, with no authorization frame and no sealing, each request of which is put to the authorizer of the template the container was made from.'
files:
  civilization: diverge-sdk-rs/src/container_proxy/inside/civilization.rs
---

At the URL `ws://127.0.0.1:80/civilization` the proxy accepts WebSocket
connections from the program. Each connection is a connection to the
**civilization**: the caller at whose direction the container runs. The
proxy carries every frame between the two. This section states the
connection, what governs it, what decides which requests are served, and
how it ends.

## The connection

- **Either type.** The program of an agent container and the program
  of a tool container each may open the connection.
- **A WebSocket connection.** The program opens a WebSocket
  connection to the path `/civilization` on TCP port `80` of the loopback,
  under the `ws` URI scheme, without TLS.
- **The program is the client.** On the connection the program is
  the client and the civilization is the server, in the sense of the
  [Frames](../../../01_Provider/03_Frames/) layer.
- **The first frame is the first request.** Nothing precedes the
  program's first request. The civilization sends nothing before it.
- **Any number.** The program may open any number of connections.
  Each is answered by a session of the civilization of its own, and the
  scopes and channels of one never meet those of another.

## What governs it

- **The WebSocket layer and the Frames layer.** The
  [WebSocket](../../../01_Provider/02_WebSocket/) layer and the
  [Frames](../../../01_Provider/03_Frames/) layer of the Provider
  part govern the connection, with exactly one modification: what
  the proxy does with a message of the program that it cannot read
  as a frame, which [The frames](#the-frames) states. Every message
  on the connection carries exactly one frame, laid out as the
  Frames layer provides.
- **No authorization.** The
  [Authorization](../../../01_Provider/04_Authorization/) layer does
  not govern the connection. The program sends no frame of type `0`.
  A connection on which the program sends a frame of type `0` is
  ended by the proxy.
- **No sealing.** The [Sealing](../../../01_Provider/05_Sealing/)
  layer does not govern the connection. No message on it is sealed.
- **What the scopes are.** The requests a program may open on the
  connection, and the form of each, are those of the `civilization` module
  of the reference crate. This revision of the specification does not
  define them, as [Images](../../#not-defined) states.

## The authority

- **The template's authorizer.** The civilization puts every request
  the program makes on the connection to the
  [authorizer](../../04_Program/03_Authorizers/) of the template the
  container was made from, before it serves any part of the request.
- **No credential.** The program presents none, and the proxy asks
  for none.
- **Who the program is.** The civilization knows which container a
  connection comes from by the container it comes from, and not by
  anything the program states. A program cannot present itself as
  another.
- **What is refused.** A request that the authorizer does not
  authorize, and a request to which the authorizer gives no answer,
  are each refused by the civilization in the form the request's own
  answer provides. The connection is not ended by either.

## The frames

- **Carried, and not read.** The proxy carries each frame as the
  bytes it arrived as. It decodes a frame the program sends only far
  enough to establish that it is a frame.
- **What ends the connection.** A message the program sends that is
  shorter than the header of a frame, that states a type the Frames
  layer does not define, or that is a frame of type `0`, ends the
  connection. The proxy sends nothing more on it.
- **The size of a frame.** A frame the program sends that is more than
  67108865 bytes after its header, one byte of tag and one value of
  67108864 bytes, ends the connection. The proxy does not carry it. A
  frame that carries a piece of content carries at most 65536 bytes of
  it; the civilization ends the exchange of a longer one.
- **Nothing is lost at the start.** A frame the program sends the
  moment it has connected is kept by the proxy until the civilization's
  side of the connection is open, and is then carried before any
  other.
- **Order.** The frames of one connection are carried in the order
  they were sent, in each direction. The two directions do not wait
  on each other.

## The end

- **Either side.** The connection ends when the program closes it,
  when the civilization ends it, or as [The frames](#the-frames) states.
- **Every scope ends with it.** A scope the program has open on a
  connection ends when the connection ends.
- **A new connection is a new session.** A program that opens another
  connection holds nothing of the one that ended.

**Remark.** A scope the program holds open on a connection keeps the
container running for as long as the scope is open, under a caller
that is the reference civilization.

The connection is stated by `diverge-sdk-rs/src/container_proxy/inside/civilization.rs`:

```rust
{{ civilization }}
```
