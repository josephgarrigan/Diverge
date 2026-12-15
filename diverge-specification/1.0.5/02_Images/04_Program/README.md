---
summary: 'The program is exactly one HTTP server on the loopback of its container, at the port the environment variable PORT names or at 8080; the proxy sends it one registration before any other request, then the requests of its type; a status that is not 2xx is a refusal, and its body is the reason.'
files:
  port: diverge-sdk-rs/src/container_proxy/inside/port.rs
  agent: diverge-sdk-rs/src/container_proxy/inside/agent/mod.rs
  tool: diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs
---

The program is exactly one HTTP server. The proxy sends it requests,
and the program answers each. This section states where the server
listens, what the proxy sends it, the form of a refusal, and what
becomes of a program that does not listen.
[Registration](01_Registration/) defines the one request every
program answers. [Dependencies](02_Dependencies/) and
[Permissions](03_Permissions/) define the two things a registration
declares.

## The address

- **The loopback.** The program listens on the address `127.0.0.1`.
- **The port.** The program listens on exactly one TCP port, decided
  by the following two rules, in order.
  1. The environment variable `PORT` is set, and its value is a
     decimal number of at least `1` and at most `65535`, with no
     other character before it or after it: the port is that number.
  2. Otherwise the port is `8080`. A `PORT` that is unset, that is
     empty, that is not a number, that is `0`, that is greater than
     `65535`, or that has white space before or after its digits, is
     such a case.
- **Both read the same variable.** The proxy decides the port it
  dials by the same two rules, from the same environment. The program
  listens on no other port for the proxy.
- **No TLS.** The server speaks HTTP without TLS. The proxy dials the
  URL `http://127.0.0.1:<port><path>`.

## The caller

- **The proxy.** The proxy is the only party this specification
  provides to send the server a request. Every request this part
  defines is sent by the proxy.
- **Nothing of the provider's reaches the server directly.** The
  provider's server and the caller reach the program through the
  proxy alone.
- **No time limit.** The proxy sets no time limit on a request it
  sends the program and none on the program's answer. An answer the
  program never gives is never given up on by the proxy.
- **JSON bodies.** A request whose body this part states as JSON
  carries the header `Content-Type: application/json`, and its body
  is exactly one JSON value.

## The requests

| The proxy sends | To the program of | Defined by |
|-----------------|-------------------|------------|
| `POST /register` | every image | [Registration](01_Registration/) |
| `POST /run` | an agent image | [Run](../06_Agent/01_Run/) |
| `POST /enqueue` | an agent image | [Enqueue](../06_Agent/02_Enqueue/) |
| the Model Context Protocol, at `/mcp` | a tool image | [MCP Server](../07_Tool/01_MCP%20Server/) |
| any HTTP request whose path is beneath `/frontend` | a tool image whose document states `frontend` | [Frontend](../07_Tool/02_Frontend/) |
| any HTTP request whose path is beneath `/api` | a tool image whose document states `api` | [API](../07_Tool/03_API/) |

- **The first is the registration.** The proxy sends `POST /register`
  before any other request of this table, exactly once, and sends no
  other request of this table until the program has answered it with
  a `2xx`.
- **No other request.** The proxy sends the program no request that
  this table does not state. The proxy sends an agent's program no
  request at `/mcp`, beneath `/frontend` or beneath `/api`. The proxy
  sends a tool's program no `POST /run` and no `POST /enqueue`.
- **Other routes are the program's own.** The program may serve any
  further path. The proxy sends no request to one.

## A refusal

- **The status.** An answer whose status is not in the range `200` to
  `299` is a **refusal**, except where the page of a request states
  that a status of that request means something else.
- **The body is the reason.** The program states the reason for a
  refusal in the body of its answer, in its own words.
- **A JSON body is carried as it is.** Where the body of a refusal is
  exactly one JSON value, that value is the error the proxy reports,
  verbatim.
- **Any other body is wrapped.** Where the body of a refusal is not
  JSON, the error the proxy reports is the JSON object
  `{"kind":"program","status":<status>,"error":<body>}`, in which
  `<status>` is the status as a number and `<body>` is the body as a
  string, every sequence of bytes that is not UTF-8 replaced by the
  character U+FFFD.
- **The kinds this part fixes.** The following bodies are fixed by
  this part, each exactly as stated: `{"kind":"registered"}`,
  `{"kind":"unregistered"}` and `{"kind":"closed"}`. The page of the
  request that answers each states when.

## A program that does not listen

- **What it is.** A program does not listen when the proxy cannot
  open a connection to its server, or when the connection ends before
  the program's answer is complete.
- **The error.** The error the proxy reports for a request that did
  not reach the program is the JSON object
  `{"kind":"program","error":<reason>}`, in which `<reason>` is a
  string in the proxy's words.
- **Not asked again.** The proxy does not send a request a second
  time because it did not reach the program, except as
  [Enqueue](../06_Agent/02_Enqueue/#the-status) states of the
  messages of a queue.
- **At the registration.** A registration that does not reach the
  program is a registration the program refused. This part prescribes
  no interval between the start of a container and its registration.
  The server of a conforming image is listening when the proxy sends
  the registration.

The port is defined by `diverge-sdk-rs/src/container_proxy/inside/port.rs`:

```rust
{{ port }}
```

The server of an agent's program is stated by `diverge-sdk-rs/src/container_proxy/inside/agent/mod.rs`:

```rust
{{ agent }}
```

The server of a tool's program is stated by `diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs`:

```rust
{{ tool }}
```
