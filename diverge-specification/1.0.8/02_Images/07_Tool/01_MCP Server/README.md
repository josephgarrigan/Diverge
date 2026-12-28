---
summary: 'Every tool’s program is an MCP server over Streamable HTTP at /mcp on its own port; the proxy is its only client, asks the server its name with exactly one server/discover on 2026-07-28, or else exactly one initialize on 2025-11-25, of no caller, when the program has registered, and opens one session for each caller, on 2026-07-28 where the server supports it and else on 2025-11-25, on which each of the four exchanges, and on 2025-11-25 the initialize, states that caller under the _meta member diverge.network; four exchanges reach the server, and what the server sends on a session reaches that session’s caller alone.'
files:
  tool: diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs
  session: diverge-sdk-rs/src/shared/mcp/session.rs
  meta: diverge-sdk-rs/src/shared/mcp/meta.rs
  attestation: diverge-sdk-rs/src/shared/mcp/attestation/mod.rs
  caller: diverge-sdk-rs/src/shared/mcp/attestation/caller.rs
  agent: diverge-sdk-rs/src/shared/mcp/attestation/agent.rs
  attested_tool: diverge-sdk-rs/src/shared/mcp/attestation/tool.rs
  connected: diverge-sdk-rs/src/shared/mcp/attestation/connected.rs
  request: diverge-sdk-rs/src/shared/mcp/attestation/request.rs
  prefix: diverge-sdk-rs/src/shared/mcp/prefix.rs
  registered: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/registered.rs
---

Every tool's program is a server of the
[Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25).
The proxy is its client. This section states where the server is,
the name it gives itself, the sessions the proxy opens to it, the
exchanges that reach it, how each states its caller, and what the
server may send.

## The server

- **Where.** The program serves the Model Context Protocol over the
  Streamable HTTP transport at the path `/mcp`, on the
  [port](../../04_Program/#the-address) it listens on.
- **After the registration.** The proxy opens no session before the
  program has accepted its [registration](../../04_Program/01_Registration/).
- **Serving by the registration's answer.** The program serves the
  Model Context Protocol at `/mcp` by the time it answers its
  registration. The proxy sends the server its first request,
  `server/discover`, as soon as the registration is answered, as
  [The name](#the-name) states, and does not wait for the server.
- **Two versions.** The proxy speaks to the server on the protocol
  version `2026-07-28` where the server supports it, and on the
  protocol version `2025-11-25` otherwise, as
  [The sessions](#the-sessions) states.
- **The server is the program's.** Which tools and which resources
  the server has, what each does, and what the program makes of its
  arguments, are the program's own. This part prescribes none of
  them.
- **The proxy is the only client.** Every session of the server is
  one the proxy opened.

## The name

The server names itself. The name is the member `name` of the server
information of the server's answer to `server/discover` on the
protocol version `2026-07-28`, or else the member `name` of the
`serverInfo` of its answer to `initialize` on the protocol version
`2025-11-25`.

- **Asked once, of no caller.** When the program has answered its
  registration, and before the proxy tells the provider's server that
  the container has begun, the proxy sends the server exactly one
  `server/discover` on the protocol version `2026-07-28` and reads the
  `name` of the server information of the answer. A server that does
  not answer that `server/discover`, or whose answer carries no name,
  is sent exactly one `initialize` on the protocol version
  `2025-11-25`, and the proxy reads the `name` of the `serverInfo` of
  its answer. Neither request carries anything under `_meta`, and
  neither states a caller. The proxy closes each session it opened to
  ask, and sends no exchange on either.
- **No caller's session.** Neither session is the session of a
  caller. The session of each caller is opened at that caller's first
  exchange, as [The sessions](#the-sessions) states.
- **The server is serving at that moment.** A connection to the server that
  fails, and an `initialize` that the server does not answer or
  answers with an error, are each the refusal of the container: the
  container does not begin, and the provider's server is answered
  with the error, in the words of the failure. The proxy sends the
  `server/discover` exactly once and the `initialize` at most once,
  and sends neither again.
- **The name is required.** An answer to `initialize` that carries
  no `serverInfo`, and a `name` that folds to the empty string, are
  each the refusal of the container, and the container does not
  begin. No other name stands in for the server's own: not the name
  of the image, not the id of the template, and not a name the caller
  chooses.
- **The fold.** A name is folded in exactly four steps. Every ASCII
  letter is made lowercase. Every character that is not one of the
  characters `a` to `z` and `0` to `9` is replaced by the character
  `-`. Every run of the character `-` is made exactly one `-`. Every
  `-` at the beginning and at the end is removed. The name
  `Task Board (v2)` folds to `task-board-v2`.
- **Carried as the server said it.** The proxy does not fold the
  name. It carries the name, as the server gave it, to the provider's
  server in its `Begun`, and the provider's server carries it to the
  caller in the id of the run. The caller folds it.
- **Not asked again.** The name is read once for a container. A
  server that names itself otherwise later in the life of the
  container is not asked again.
- **What the name is.** The name, folded, is the prefix under which a
  caller merges the server's tools into the list of an agent, as
  [MCP](../../05_Proxy/01_MCP/#the-names) states.

## The sessions

- **One session for each caller.** The proxy opens exactly one
  session to the server for each caller, at that caller's first
  exchange of any kind, a request for notifications among them.
  Every later exchange of that caller is sent on that session.
- **`2026-07-28` first.** The proxy dials each caller's session first
  on the protocol version `2026-07-28`, by `server/discover`, and
  sends no `initialize` on it. A server that does not answer that
  `server/discover` on `2026-07-28` is dialled by an `initialize` that
  asks for the protocol version `2025-11-25`.
- **The caller on `2026-07-28`.** A session on `2026-07-28` has no
  `initialize`. Each of the four exchanges on it carries the caller
  under the `_meta` member `diverge.network` of its parameters, as
  [The exchanges](#the-exchanges) states.
- **`initialize` states the caller on `2025-11-25`.** The `initialize`
  request that opens a session on `2025-11-25` carries, under the
  `_meta` member `diverge.network` of its parameters, the caller the
  session is for, as [The caller](#the-caller) states one. The server
  knows who is on such a session from the session's first message.
- **The list changes the server advertises.** Where the capabilities
  of the server's answer to `server/discover` advertise
  `tools.listChanged`, `resources.listChanged` or
  `prompts.listChanged`, the proxy opens exactly one
  `subscriptions/listen` stream on the session for exactly the list
  changes advertised. A server that advertises none of the three stays
  on `2026-07-28`, and the proxy opens no listen stream to it.
- **A listen stream refused.** A server that answers
  `subscriptions/listen` with the error method not found is probed.
  The proxy opens a session on `2025-11-25` by an `initialize` that
  states the caller, asks for that session's standing stream by a
  `GET`, and ends that session. Where the standing stream opened, the
  proxy ends the `2026-07-28` session and dials the caller's session
  instead by an `initialize` on `2025-11-25` that states the caller.
  Where it did not open, the session stays on `2026-07-28`, and the
  proxy opens no listen stream to it. A `subscriptions/listen` that
  the server refuses with any other error leaves the session on
  `2026-07-28`, and the proxy opens no listen stream to it.
- **A listen stream that ends.** A listen stream that ends while the
  proxy's client of the session lives is opened again. The proxy
  waits at least one second and at most thirty seconds before each
  attempt, and attempts until the stream opens or the client ends.
- **How a server is heard.** On `2026-07-28` the proxy hears the list
  changes of a server only on a listen stream, and only when the
  server accepts `subscriptions/listen`; a server built on rmcp
  accepts it by the methods `accepted_subscription_filter` and
  `listen` of its `ServerHandler`. A server that answers
  `subscriptions/listen` with method not found is heard on
  `2025-11-25` where its standing stream opens.
- **What makes two callers one.** Two callers are the same caller,
  and share one session, when they are the same in what this table
  states, and in nothing else.

| The caller's `kind` | Is one caller by |
|---------------------|------------------|
| `agent` | its `template` and its `index` |
| `client` | the `issuer` and the `subject` of its `identity`, and its `scope` |
| `tool` | the `template` and the `owner` of its `tool`, and its `scope` |

- **A name and an image are not the session's.** An agent that is
  given another name keeps its session.
- **A session is opened again.** Where the transport of a session
  has ended and its caller has another exchange, the proxy opens
  another session for that caller, by the same rules. The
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
| `client` | an account that reached the tool through that daemon | `identity`, an object of `issuer` and `subject`; `via`, an array of such objects, where the request that opened the connection the call came on carried one; `scope`, a string; and `agent`, an object of `template` and `index`, where the request that opened the connection the call came on stated one |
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
- **`agent`.** The member `agent` of a caller whose `kind` is
  `client` is exactly one JSON object of exactly two members:
  `template`, a string, the id of the template an agent was made
  from, and `index`, an unsigned whole number, the number of that
  agent among the agents its daemon made from that template. An
  object that has any other member is not an `agent`. The object
  names an agent of the account's as the account names it, by the
  template and the index the agent has on the account's own daemon.
  The agent so named is the agent for which the account stated that
  it holds the connection the call came on. The value states neither
  a name nor an image of that agent.
- **Where `agent` is present.** Where the request that opened a
  connection stated an agent, every call on that connection carries
  the member, and the member is the same on every call of that
  connection. Where the request that opened a connection stated no
  agent, no call on that connection carries the member. No caller
  whose `kind` is `agent` or `tool` carries the member.
- **`via`.** The member `via` of a caller whose `kind` is `client`
  is exactly one JSON array of one or more JSON objects, each of
  exactly two members, `issuer` and `subject`, both strings. It names
  the clients for which the account asked, the furthest first: a
  daemon that relays a request to another adds, at the end of the
  request's `via`, the identity of the account it read the request
  from, so a connection opened from A and relayed through B is the
  account B's, with a `via` of exactly the identity A. Where the
  request that opened a connection carried a `via`, every call on
  that connection carries the member, and the member is the same on
  every call of that connection. Where it carried none, or an empty
  one, no call on that connection carries the member. No caller whose
  `kind` is `agent` or `tool` carries the member.
- **`agent` is the account's statement.** The daemon that serves the
  tool knows no agent of the account's. It keeps the `agent` the
  account stated when the account opened the connection, and states
  it on every call of that connection. The daemon attests that the
  account stated it, and attests nothing of what it states. The
  `via` is the account's statement in the same way. The `identity` is
  the daemon's own statement: the identity the daemon established for
  the account.
- **What `agent` is for.** A tool's program names that agent by the
  `identity`, the `via` and the `agent` of the caller, together, in
  the request of the daemon protocol that asks the agent something,
  which this part does not define. Two agents named by the same
  `identity` and the same `agent` are two agents where their `via`
  differ.
- **The server is entitled to rely on it.** The server may decide
  what a caller sees and may do by the value. Every member of the
  value is the daemon's own statement, except the `via` and the
  `agent` of a `client`, which are the account's statement and are
  carried as such.
  The server relies on nothing a caller states of itself anywhere
  else.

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

The agent a connection is held for is defined by `diverge-sdk-rs/src/shared/mcp/attestation/connected.rs`:

```rust
{{ connected }}
```

The fold of a name is defined by `diverge-sdk-rs/src/shared/mcp/prefix.rs`:

```rust
{{ prefix }}
```

The name as the proxy carries it is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/registered.rs`:

```rust
{{ registered }}
```

How a program reads the caller is defined by `diverge-sdk-rs/src/shared/mcp/attestation/request.rs`:

```rust
{{ request }}
```
