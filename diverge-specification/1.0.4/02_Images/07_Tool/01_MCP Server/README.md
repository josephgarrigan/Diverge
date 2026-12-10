---
summary: 'Every tool’s program is an MCP server over Streamable HTTP at /mcp on its own port; the proxy is its only client and opens one session for each caller, whose initialize states that caller under the _meta member diverge.network; four exchanges reach the server, and what the server sends on a session reaches that session’s caller alone.'
files:
  tool: diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs
  session: diverge-sdk-rs/src/shared/mcp/session.rs
  meta: diverge-sdk-rs/src/shared/mcp/meta.rs
  attestation: diverge-sdk-rs/src/shared/mcp/attestation/mod.rs
  caller: diverge-sdk-rs/src/shared/mcp/attestation/caller.rs
  agent: diverge-sdk-rs/src/shared/mcp/attestation/agent.rs
  attested_tool: diverge-sdk-rs/src/shared/mcp/attestation/tool.rs
  request: diverge-sdk-rs/src/shared/mcp/attestation/request.rs
---

Every tool's program is a server of the
[Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25).
The proxy is its client. This section states where the server is,
the sessions the proxy opens to it, the exchanges that reach it, how
each states its caller, and what the server may send.

## The server

- **Where.** The program serves the Model Context Protocol over the
  Streamable HTTP transport at the path `/mcp`, on the
  [port](../../04_Program/#the-address) it listens on.
- **After the registration.** The proxy opens no session before the
  program has accepted its [registration](../../04_Program/01_Registration/).
- **The server is the program's.** Which tools and which resources
  the server has, what each does, and what the program makes of its
  arguments, are the program's own. This part prescribes none of
  them.
- **The proxy is the only client.** Every session of the server is
  one the proxy opened.

## The sessions

- **One session for each caller.** The proxy opens exactly one
  session to the server for each caller, at that caller's first
  exchange of any kind, a request for notifications among them.
  Every later exchange of that caller is sent on that session.
- **`initialize` states the caller.** The `initialize` request that
  opens a session carries, under the `_meta` member `diverge.network`
  of its parameters, the caller the session is for, as
  [The caller](#the-caller) states one. The server knows who is on
  the session from the session's first message.
- **What makes two callers one.** Two callers are the same caller,
  and share one session, when they are the same in what this table
  states, and in nothing else.

| The caller's `kind` | Is one caller by |
|---------------------|------------------|
| `agent` | its `template` and its `index` |
| `client` | the `issuer` and the `subject` of its `identity`, and its `scope` |
| `tool` | the `kind` of its `tool`, that tool's `template`, that tool's `index` or `owner`, and its `scope` |

- **A name and an image are not the session's.** An agent that is
  given another name keeps its session.
- **A session is opened again.** Where the transport of a session
  has ended and its caller has another exchange, the proxy opens
  another session for that caller, with the same `initialize`. The
  server treats it as it treats any session: it is not required to
  keep anything of the one before.
- **A session is closed by its caller's side.** The proxy ends a
  session when the caller's side closes it. The server is not asked
  whether it may.
- **The proxy as a client.** On a session the proxy answers the
  server's `ping`. It answers every other request the server sends
  with a refusal: a request for sampling and a request for
  elicitation are among them.

## The exchanges

Four requests of the protocol reach the server, each sent on the
session of the caller that asked.

| MCP method | The server answers |
|------------|--------------------|
| `tools/list` | its tools |
| `tools/call` | the result of one of its tools |
| `resources/list` | its resources |
| `resources/read` | the contents of one of its resources |

- **Relayed as sent.** The proxy sends the parameters of each
  request as it received them, and the server's answer back as the
  server gave it.
- **Every request states its caller.** The parameters of each of the
  four carry the caller under the `_meta` member `diverge.network`,
  as [The caller](#the-caller) states.
- **The answer is the server's.** A result and an error of the
  protocol are each relayed to the caller as the server gave them.
  The server answers a tool that failed as the protocol provides,
  with a result whose `isError` is `true`.
- **Nothing else reaches the server.** The proxy sends the server no
  prompt request, no completion request and no subscription to a
  resource.

## The caller

The value under `diverge.network` on a request is exactly one JSON
object. Its member `kind` states which of three it is.

| `kind` | The caller is | Members besides `kind` |
|--------|---------------|------------------------|
| `agent` | an agent of the daemon that serves the tool | `image`, `template`, `index`, and `name` where the agent has one |
| `client` | an account that reached the tool through that daemon | `identity`, an object of `issuer` and `subject`, and `scope`, a string |
| `tool` | another tool's program, calling through its own connection to the daemon | `tool`, as [MCP](../../05_Proxy/01_MCP/#what-an-answer-carries) states a tool, and `scope`, a string |

- **Never `public`.** A caller whose `kind` is `public` reaches a
  program through a [door](../02_Frontend/#the-caller) only. No
  session of the server is for one, and no request of the four
  states one.
- **Who sets it.** The caller the proxy states on `initialize` is the
  caller the daemon named for the session. The caller on each of the
  four requests is set by the daemon before the request reaches the
  provider. The proxy sets nothing else under `_meta`, on any
  request, in either direction.
- **Whatever arrived is replaced.** A value that a caller itself
  wrote under the key is replaced by the daemon. Every other member
  of `_meta` reaches the server as it was sent.
- **`scope`.** A string the daemon made for the one connection the
  call came on: a random version 4 UUID, in lowercase, with hyphens.
  Every call on that connection states the same `scope`. Two
  connections of one account, or of one tool, are two callers and
  two sessions. An agent has no `scope`, and exactly one session with
  each tool.
- **The server is entitled to rely on it.** The server may decide
  what a caller sees and may do by the value. It relies on nothing a
  caller states of itself anywhere else.

## What the server sends

- **Notifications.** The server may send any notification the
  protocol provides on any session.
- **To that session's caller alone.** A notification the server
  sends on a session reaches the caller of that session, and no other
  caller.
- **A notification nobody hears.** A notification the server sends on
  a session whose caller is not listening for notifications is not
  delivered, and is not kept.
- **A slow listener.** A caller that does not take its notifications
  as fast as the server sends them loses the oldest that wait for it.
  The server is not delayed.
- **What an answer carries.** A caller that is the reference daemon
  sets, on what the server answers, which tool answered, as
  [MCP](../../05_Proxy/01_MCP/#what-an-answer-carries) states. The
  server sets nothing under `diverge.network`, and a value it writes
  there is replaced.

The server and its sessions are stated by `diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs`:

```rust
{{ tool }}
```

A session is defined by `diverge-sdk-rs/src/shared/mcp/session.rs`:

```rust
{{ session }}
```

The key is defined by `diverge-sdk-rs/src/shared/mcp/meta.rs`:

```rust
{{ meta }}
```

What is attested is stated by `diverge-sdk-rs/src/shared/mcp/attestation/mod.rs`:

```rust
{{ attestation }}
```

The caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/caller.rs`:

```rust
{{ caller }}
```

An agent as a caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/agent.rs`:

```rust
{{ agent }}
```

A tool as a caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/tool.rs`:

```rust
{{ attested_tool }}
```

How a program reads the caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/request.rs`:

```rust
{{ request }}
```
