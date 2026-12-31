---
summary: 'A tool image is an image whose document states the type tool; its program answers the registration and is an MCP server at /mcp that names itself, and, where its document states them, serves a frontend beneath /frontend and an API beneath /api and answers POST /authorizer; its document states a mode and a scope, which determine how its containers are kept and shared.'
files:
  tool: diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs
---

A **tool image** is an image whose [document](../02_Document/) states
the `type` `tool`. Its program is a server of the Model Context
Protocol, whose tools and resources are called by agents and by other
callers. This section states what a tool image is besides what
[Image](../01_Image/) states of every image, and the rules that hold
across everything its program serves.

## What a tool image is

- **The document.** The document states the `type` `tool`, a `mode`
  and a `scope`, and optionally `frontend`, `api` and `authorizer`, as
  [The members of a tool's](../02_Document/#the-members-of-a-tools)
  states.
- **The program.** The program serves what this table states, and
  the proxy sends it nothing else.

| The proxy sends | To a program whose document states | Defined by |
|-----------------|-------------------------------------|------------|
| `POST /register` | anything | [Registration](../04_Program/01_Registration/) |
| the Model Context Protocol, at `/mcp` | anything | [MCP Server](01_MCP%20Server/) |
| HTTP requests whose path is beneath `/frontend` | `frontend` as `true` | [Frontend](02_Frontend/) |
| HTTP requests whose path is beneath `/api` | `api` as `true` | [API](03_API/) |
| `POST /authorizer` | `authorizer` as `true` | [Authorizer](05_Authorizer/) |

- **The MCP server is required.** Every tool's program is an MCP
  server at `/mcp`. No member of the document makes it optional.
- **The server names itself.** The server answers `server/discover`
  on the protocol version `2026-07-28` with server information, or
  `initialize` on the protocol version `2025-11-25` with a
  `serverInfo`, whose `name` holds at least one ASCII letter or digit,
  and it answers by the time its program answers the registration,
  as [MCP Server](01_MCP%20Server/#the-name) states. A container of a
  server that does not is a container that does not begin.
- **One family.** There is exactly one family of tools. A tool is one
  [tool template](../04_Program/02_Tools/#the-tool-template)
  under one owner, whether an agent's template lists the tool template
  or the tool is attached to an agent. The program is registered in
  the same form either way, with the `kind` `tool` and an `owner`,
  and no request of this part tells the program which of the two ways
  an agent has it.
- **The two doors are optional, and stated.** A program serves a
  frontend only where its document states `frontend` as `true`, and
  an API only where its document states `api` as `true`. Each of the
  two is a **door** of the program.
- **The authorizer is optional, and stated.** A program answers
  `POST /authorizer` where its document states `authorizer` as
  `true`. It is not a door: no caller of the tool reaches it.
- **No loop.** The proxy sends a tool's program no `POST /run` and no
  `POST /enqueue`. A tool's program says no chunk.
- **No tool of its own.** A tool has no tool. No tool template lists
  one, and none is attached to a tool.

## What the program may dial

- **The civilization and Postgres.** A tool's program may open connections
  to the [civilization](../05_Proxy/02_Civilization/), each request of
  which the [authorizer](../04_Program/03_Authorizers/) of its template
  judges, and to
  [Postgres](../05_Proxy/03_Postgres/).
- **No tool call outward.** A tool's program calls no tool. The
  [MCP server](../05_Proxy/01_MCP/#to-whom) the proxy offers an
  agent's program answers a tool's program with an error.
- **No run of its own.** A tool's program asks for no run of its own.
  The proxy answers a [`POST /autonomous`](../06_Agent/06_Autonomous/)
  that a tool's program sends with `404`.

## One program, many callers

- **One container serves many.** One tool container serves every
  agent that has the tool, and every other caller that reaches it.
  The program is not told by any request of this part that an agent
  has come to have the tool, or has it no more.
- **Who is calling is stated on every message.** Every request and
  every notification that reaches the program states its caller, as
  the page of each states:
  on each request and each notification of an MCP session, on either
  protocol version, and in a header of each request through a door.
- **The caller is attested, and not claimed.** What states the caller
  is set by the party that established who the caller is. A program
  is entitled to rely on it, and relies on nothing a caller says of
  itself in the content of a request. Exactly one member is not that
  party's own statement: the member `agent` of a caller whose `kind`
  is `client` is the statement of the account, and is carried as the
  statement of the account, as
  [MCP Server](01_MCP%20Server/#the-caller) states.
- **Telling callers apart is the program's.** Whether two callers
  see the same state or separate states is decided by the program.
  This part prescribes neither.

## Activity

- **Active.** A tool container is **active** from the moment the
  first of its exchanges in flight began to the moment the last of
  them ended. An exchange is one request of an MCP session that
  reaches the program: `tools/list`, `resources/list`, `tools/call`
  or `resources/read`.
- **Reported by the proxy.** The proxy reports to the provider's
  server when the container becomes active and when it ceases to be.
  The program reports neither.
- **What is not an exchange.** A notification is not an exchange. The
  closing of a session is not an exchange. A question put to an
  [authorizer](05_Authorizer/) is not an exchange.

The server of a tool's program is stated by `diverge-sdk-rs/src/container_proxy/inside/tool/mod.rs`:

```rust
{{ tool }}
```
