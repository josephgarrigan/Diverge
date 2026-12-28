---
summary: 'A tool’s program whose document states frontend as true serves pages beneath the path /frontend of its own HTTP server; one HTTP request of a caller is one HTTP request of the proxy to the program, with the caller stated in the header diverge.network, and the program’s response is relayed as the program gave it.'
files:
  frontend: diverge-sdk-rs/src/shared/containers/frontend/mod.rs
  request: diverge-sdk-rs/src/shared/containers/frontend/request.rs
  meta: diverge-sdk-rs/src/shared/mcp/meta.rs
  caller: diverge-sdk-rs/src/shared/mcp/attestation/caller.rs
---

A **frontend** is the first of the two doors of a tool's program:
pages for a person, served by the program's own HTTP server beneath
the path `/frontend`. This section states which programs have one,
which paths are reached, the request the program receives, how the
request states its caller, and the response.
[API](../03_API/) is the second door, and it is this door beneath
another prefix.

## Which programs

- **By the document.** A program serves a frontend where its
  [document](../../02_Document/#the-members-of-a-tools) states
  `frontend` as `true`, and only there.
- **A program that states none is not reached.** The proxy sends a
  program whose document does not state `frontend` as `true` no
  request beneath `/frontend`. Every such request is answered by the
  proxy with an error, and the program is not asked.
- **A document the proxy cannot read states none.** An image that
  holds no document, a document over the
  [size](../../02_Document/#the-file), or a file that is not a
  document, states no door.
- **An agent's program has none.** An agent's document does not
  state `frontend`.

## The paths

A request reaches the program only where its path is **beneath**
`/frontend`. A path is beneath `/frontend` when every one of the
following holds.

1. The path is exactly `/frontend`, or begins with `/frontend`
   followed by the character `/` or by the character `?`.
2. No segment of the path before its query is `.` or `..`.
3. The path holds no character `\`, and none of the sequences `%2e`,
   `%2f` and `%5c`, in either case of their letters.

- **Any other path is refused by the proxy.** A request whose path
  is not beneath `/frontend` is answered by the proxy with an error,
  and the program is not asked. `/frontendx` is such a path.
- **The program's other routes are never reached this way.** No
  request through this door reaches `/register`, `/mcp`, a path
  beneath `/api`, or any other route of the program.
- **The prefix is kept.** The program receives the path as the
  caller sent it, with the prefix `/frontend` and with the query. The
  program serves its pages at those paths.

## The request

One request of a caller is exactly one HTTP request the proxy sends
to the program, on the [port](../../04_Program/#the-address) the
program listens on.

- **The method.** The method the caller sent.
- **The path.** The path and the query the caller sent.
- **The headers.** The headers the caller sent, each a name and a
  value, in their order. A name may occur more than once.
- **`Host`.** The `Host` of the request is the program's own server,
  and not the host the caller dialled.
- **The body.** A request whose headers state `Content-Length` or
  `Transfer-Encoding` has a body, which the proxy sends as the caller
  sent it. Any other request has none.
- **No redirect is followed.** The proxy follows no redirect. A
  response whose status is in the range `300` to `399` is relayed to
  the caller as any response is.
- **A request the caller abandons.** A request the caller cancels, or
  whose caller is gone, is dropped by the proxy. The program observes
  a connection that closed.

## The caller

- **The header.** Every request through a door has the header
  `diverge.network`. Its value is exactly one JSON object, the
  caller.
- **The four kinds.** The member `kind` of the object is exactly
  `agent`, exactly `client`, exactly `tool` or exactly `public`. The
  first three are as
  [MCP Server](../01_MCP%20Server/#the-caller) states them.
- **A `client` at a door states no `agent`.** On a request through a
  door, the object of a caller whose `kind` is `client` has `identity`
  and `scope` besides `kind`, and `via` where the request came with
  one, as [MCP Server](../01_MCP%20Server/#the-caller) states it, and
  no other member. The member `agent`, which
  [MCP Server](../01_MCP%20Server/#the-caller) states of a call that
  came on a connection held for an agent, is absent on every request
  through a door.
- **`public`.** A request that arrived at a public URL at which the
  tool is exposed. The object has exactly one member besides `kind`:
  `scope`, a string, made for that one request. Nothing else is
  known of such a caller. No permission was judged for it: what a
  `public` caller may do is decided by the program.
- **ASCII.** Every character of the value that is not ASCII is
  written as an escape of the form `\uXXXX`, so that the value is a
  valid value of an HTTP header and is read as the same JSON.
- **Who sets it.** The daemon that serves the tool sets the header,
  in place of any header of that name the caller sent.
- **The program is entitled to rely on it.** The program may decide
  what a caller sees and may do by the header. It relies on no other
  header for who its caller is.

## The response

- **The program's own.** The proxy relays the status and the headers
  of the response as the program sent them, and then the body, in
  order, as the program sends it.
- **Streamed.** The body is relayed as it arrives. The proxy does not
  wait for its end.
- **A body that breaks off.** A response whose body ends before the
  program has finished it is reported to the caller as an error,
  after what was already relayed.
- **A program that is not reached.** A request that does not reach
  the program is answered with an error.

## A change of protocol

- **`101`.** A response whose status is `101`, to a request that has
  no body, changes the protocol of the connection, as HTTP provides.
  A WebSocket connection is such a change.
- **Both ways, until either ends.** After such a response, the bytes
  the caller sends are written to the program, and the bytes the
  program sends are relayed to the caller, each in order, until the
  program closes its side, the caller ends, or the caller cancels.
- **Neither way waits on the other.** The two directions are carried
  independently.

The frontend is stated by `diverge-sdk-rs/src/shared/containers/frontend/mod.rs`:

```rust
{{ frontend }}
```

The head of a request, and which paths are reached, are defined by `diverge-sdk-rs/src/shared/containers/frontend/request.rs`:

```rust
{{ request }}
```

The header is defined by `diverge-sdk-rs/src/shared/mcp/meta.rs`:

```rust
{{ meta }}
```

The caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/caller.rs`:

```rust
{{ caller }}
```
