---
summary: 'At http://127.0.0.1:80/mcp the proxy is an MCP server over Streamable HTTP, offered to an agent’s program only: it lists and calls the tools, and lists and reads the resources, of every tool the agent is served, each exchange relayed to the caller and answered by it; a tool call that fails is answered as a result whose isError is true.'
files:
  mcp: diverge-sdk-rs/src/container_proxy/inside/mcp.rs
  shared: diverge-sdk-rs/src/shared/mcp/mod.rs
  meta: diverge-sdk-rs/src/shared/mcp/meta.rs
  tool: diverge-sdk-rs/src/shared/mcp/attestation/tool.rs
  response: diverge-sdk-rs/src/shared/mcp/attestation/response.rs
---

At the URL `http://127.0.0.1:80/mcp` the proxy is a server of the
[Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25)
over the Streamable HTTP transport. An agent's program is its client.
The server holds no tool and no resource of its own: every exchange
is relayed to the caller, and the caller's answer is the server's
answer. This section states to whom the server is offered, the
exchanges it serves, what a failure is, and what the answers carry.

## To whom

- **An agent's program.** The server is offered to the program of an
  agent container.
- **Not a tool's program.** A tool container makes no tool call
  outward. The server answers every exchange a tool's program sends
  it with an error that states so, and relays none.
- **Any MCP client.** The program may use any client of the Model
  Context Protocol, its own or another's, and may hand the URL to a
  process it starts.

## The exchanges

The server serves the four exchanges of this table, and the
notifications that [The notifications](#the-notifications) states.

| MCP method | Answers |
|------------|---------|
| `tools/list` | the tools of every tool the agent is served, as one list |
| `tools/call` | the result of one tool, called by its name in that list |
| `resources/list` | the resources of every tool the agent is served, as one list |
| `resources/read` | the contents of one resource, by its URI in that list |

- **One list.** The program addresses no tool container. It sees one
  server, and the caller merges the tools and the resources of every
  tool the agent is served into the one list of each.
- **Relayed as sent.** The proxy relays the parameters of each
  exchange as the program sent them, the program's own `_meta`
  included, and sets nothing in them.
- **Pages.** The cursor of a `tools/list` and of a `resources/list`
  is relayed as the program sent it, and the cursor of the answer is
  the caller's.
- **The capabilities.** In its answer to `initialize`, the server
  states the capability `tools` and the capability `resources`, each
  with `listChanged`. It does not state `resources.subscribe`.
- **Nothing else of the protocol.** The server serves no prompt, no
  completion, no sampling, no elicitation and no subscription to a
  resource.

## The notifications

- **What is sent.** The server sends the program the notifications
  the caller sends for the agent: that the list of tools changed,
  that the list of resources changed, and what else a tool the agent
  is served notifies.
- **To every session.** A notification is sent on every session the
  program has initialized. The proxy keeps one stream of
  notifications for the container, and not one for each session.
- **The program need not listen.** A program that opens no stream for
  notifications receives none, and nothing else of the server depends
  on it.

## A failure

- **A tool call never fails as an error of the protocol.** The answer
  to `tools/call` is always a result. A tool that failed, a caller
  that refused the call, and a call the caller could not serve, are
  each answered as a result whose `isError` is `true` and whose
  content is one text block: the error, as JSON.
- **What an error of the protocol on a tool call states.** An error
  of the protocol in answer to `tools/call` states that the
  connection between the program and the proxy failed, and nothing
  else.
- **The other three.** An error a tool's server answered to
  `tools/list`, to `resources/list` or to `resources/read` is the
  server's answer, with the code that tool's server gave it. A
  failure of the relay is answered as an internal error of the
  protocol.
- **Not asked again by the proxy.** The proxy relays an exchange
  once. An exchange the caller could not serve is answered as failed,
  and the proxy does not send it a second time.

## What an answer carries

- **The key.** A caller states which tool answered under the `_meta`
  member `diverge.network`. The value is one JSON object whose member
  `kind` is exactly `created`, exactly `connected` or exactly
  `dependency`.
- **Where it is set.** The key is set on the result of a
  `tools/call` and of a `resources/read`, on each tool of a
  `tools/list`, on each resource of a `resources/list`, and on each
  notification.
- **Who sets it.** The caller sets it. The proxy sets nothing under
  `_meta` on an answer and removes nothing.
- **`created`.** A tool the caller made by its own choice: `image`,
  `template`, `index`, and `name` where the tool has one.
- **`connected`.** A tool that another daemon runs: `image`,
  `template`, `index`, `name` where the tool has one, and `daemon`,
  the id of the caller's record of that daemon.
- **`dependency`.** A dependency: `image`, `template`, the id of its
  [dependency template](../../04_Program/02_Dependencies/#the-id),
  and `owner`.
- **The program need not read it.** A program that reads the key
  learns which tool serves each entry of a merged list. No
  requirement of this part depends on it.

**Remark.** A caller that is the reference daemon names each tool of
the merged list by a prefix, the character `_`, and the name the
tool's own server gave it. The prefix is the first eight characters
of the id of the template of the tool that serves it.

The exchanges are stated by `diverge-sdk-rs/src/container_proxy/inside/mcp.rs`:

```rust
{{ mcp }}
```

The exchanges as they are carried are stated by `diverge-sdk-rs/src/shared/mcp/mod.rs`:

```rust
{{ shared }}
```

The key is defined by `diverge-sdk-rs/src/shared/mcp/meta.rs`:

```rust
{{ meta }}
```

The tool an answer carries is defined by `diverge-sdk-rs/src/shared/mcp/attestation/tool.rs`:

```rust
{{ tool }}
```

How a program reads it is defined by `diverge-sdk-rs/src/shared/mcp/attestation/response.rs`:

```rust
{{ response }}
```
