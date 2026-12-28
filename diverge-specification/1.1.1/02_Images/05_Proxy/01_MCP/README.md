---
summary: 'At http://127.0.0.1:80/mcp the proxy is an MCP server over Streamable HTTP, offered to an agent’s program only: it lists and calls the tools, and lists and reads the resources, of every tool the agent is served, each exchange relayed to the caller and answered by it; each tool of the merged list is named by the folded name of the server that holds it, the character _ and the name that server gave it; a tool call that fails is answered as a result whose isError is true.'
files:
  mcp: diverge-sdk-rs/src/container_proxy/inside/mcp.rs
  shared: diverge-sdk-rs/src/shared/mcp/mod.rs
  meta: diverge-sdk-rs/src/shared/mcp/meta.rs
  tool: diverge-sdk-rs/src/shared/mcp/attestation/tool.rs
  response: diverge-sdk-rs/src/shared/mcp/attestation/response.rs
  owner: diverge-sdk-rs/src/civilization/key/owner.rs
  prefix: diverge-sdk-rs/src/shared/mcp/prefix.rs
---

At the URL `http://127.0.0.1:80/mcp` the proxy is a server of the
[Model Context Protocol](https://modelcontextprotocol.io/specification/2025-11-25)
over the Streamable HTTP transport. An agent's program is its client.
The server holds no tool and no resource of its own: every exchange
is relayed to the caller, and the caller's answer is the server's
answer. This section states to whom the server is offered, the
exchanges it serves, how the tools of the merged list are named, what
a failure is, and what the answers carry.

## To whom

- **An agent's program.** The server is offered to the program of an
  agent container.
- **Not a tool's program.** A tool container makes no tool call
  outward. The server answers every exchange a tool's program sends
  it with an error that states so, and relays none.
- **Any MCP client.** The program may use any client of the Model
  Context Protocol, its own or another's, and may hand the URL to a
  process it starts.
- **Two versions.** The server serves the protocol version
  `2026-07-28` and the protocol versions that open a session by
  `initialize`, `2025-11-25` and those before it.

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
- **The tools an agent is served.** An agent is served every tool it
  has: every tool its program declared at its latest registration,
  and every tool its record lists, as
  [Dependencies](../../04_Program/02_Dependencies/#what-a-registration-does)
  states the two. A tool that another civilization runs and that the
  agent's record lists is among them. A tool the agent has both ways
  is served once.
- **Relayed as sent.** The proxy relays the parameters of each
  exchange as the program sent them, the program's own `_meta`
  included, and sets nothing in them.
- **Pages.** The cursor of a `tools/list` and of a `resources/list`
  is relayed as the program sent it, and the cursor of the answer is
  the caller's.
- **The capabilities.** In its answer to `initialize`, and on
  `2026-07-28` in its answer to `server/discover`, the server states
  the capability `tools` and the capability `resources`, each with
  `listChanged`. It does not state `resources.subscribe`.
- **Nothing else of the protocol.** The server serves no prompt, no
  completion, no sampling, no elicitation and no subscription to a
  resource.

## The names

A **tool server** is the MCP server of one tool the agent is served.
The caller names each tool of the merged `tools/list` by a prefix,
the character `_`, and the name the tool server gave that tool:
`<prefix>_<name>`.

- **The prefix is the tool server's own name.** The prefix is the
  name the tool server gave itself in its answer to `server/discover`
  or to `initialize`, folded, as
  [MCP Server](../../07_Tool/01_MCP%20Server/#the-name) states the
  name and the fold. No other value is a prefix: not the id of the tool's
  template, not the name of its image, and not a name the caller
  chooses.
- **What a prefix holds.** A prefix holds only the characters `a` to
  `z`, `0` to `9` and `-`. It never holds the character `_`.
- **Split at the first `_`.** The caller routes a `tools/call` by the
  part of the name before its first `_`, the prefix, and calls the
  tool server by the part after it. A name that holds no `_` names no
  tool.
- **Two tool servers of one name.** Where the names of two or more
  tool servers that one agent is served fold to the same prefix, the
  first keeps the prefix, the second is given the prefix followed by
  `-2`, the third the prefix followed by `-3`, and each further one
  the next number. The order is the order in which the agent came to
  have the tools.
- **Assigned when the tool first runs.** A tool server is given its
  prefix when its container is first found running for the agent's
  container, and not before. A tool that has no prefix yet is in no
  list, and no call reaches it. The giving of a prefix is a change of
  the list of tools, of which the program is notified.
- **Kept while the agent has the tool.** For the life of the agent's
  container, a tool server keeps its prefix until the agent has the
  tool no more. A tool whose container ends and is started again in
  that time keeps its prefix, whatever name the server of the later
  container gives itself.
- **Assigned again for each container of the agent.** The prefixes
  are assigned anew for each container of the agent, in the same
  order, so that two tool servers of one name are given the same
  numbers in each.
- **Resources are not renamed.** The caller merges the resources of
  every tool server into the one list as each server gave them. No
  URI and no name of a resource is given a prefix.

## The notifications

- **What is sent.** The server sends the program the notifications
  the caller sends for the agent: that the list of tools changed,
  that the list of resources changed, and what else a tool the agent
  is served notifies.
- **To every session.** A session of a protocol version that opens
  by `initialize` is registered when it initializes. A notification
  is sent on every session the program has initialized, except a
  progress notification that goes to one request alone, as the
  bullet **Progress** states. The proxy keeps one stream of
  notifications for the container, and not one for each session.
- **A listen stream.** A client of `2026-07-28` hears the
  notifications by opening a `subscriptions/listen` stream. The server
  accepts a stream for what it advertises: the change of the list of
  tools and the change of the list of resources. A listen stream
  carries only those list changes, from the moment it opens until the
  client ends it. The proxy opens its one stream of notifications for
  the container at the program's first exchange or at its first
  listen stream, whichever comes first.
- **Progress.** A progress notification whose `progressToken` belongs
  to a `tools/call` or a `resources/read` still in flight is sent to
  that request alone, on that request's own response, whatever the
  protocol version of its client. A progress notification with no
  such token, a logging notification and every other notification
  are sent on every session the program has initialized, and on no
  listen stream.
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
  member `diverge.network`. The value is exactly one JSON object of
  exactly four members: `kind`, `image`, `template` and `owner`.
- **Where it is set.** The key is set on the result of a
  `tools/call` and of a `resources/read`, on each tool of a
  `tools/list`, on each resource of a `resources/list`, and on each
  notification.
- **Who sets it.** The caller sets it. The proxy sets nothing under
  `_meta` on an answer and removes nothing.
- **`kind`.** Exactly the string `tool`. No other string is the
  `kind` of a tool that answered.
- **`image`.** The image the tool's container was made from, as
  [The image](../../04_Program/01_Registration/#the-image) states
  one.
- **`template`.** The id of the
  [tool template](../../04_Program/02_Dependencies/#the-id) the tool
  is made from.
- **`owner`.** Whose the tool is, in exactly one of three forms: the
  string `template`, for a tool that is no one agent's; the object
  `{"agent":{"template":<id>,"index":<number>}}`, with the member
  `name` besides where the agent has a name, for a tool that is the
  one agent's; or the object `{"civilization":{…}}`, for a tool that
  another civilization runs.
- **A tool that another civilization runs.** The object under `civilization` has
  the member `civilization`, the id of the caller's record of the civilization
  that runs the tool, and the member `route`, an array of the ids of
  the records the connection is relayed along beyond that civilization,
  absent when it is empty. The object has no other member. The
  `image` and the `template` of such a tool are those the civilization that
  runs it stated when the caller connected to the tool. The value is
  the caller's own, and replaces whatever the other civilization set under
  the key.
- **No agent of the other civilization is named.** No member of the object
  under `civilization` names an agent of the civilization that runs the tool. A
  tool that another civilization runs is no one agent's on that civilization: its
  image states the `scope` `template`. A tool that is the one agent's
  runs on that agent's civilization, and no other civilization reaches it.
- **One connection for each agent.** For each agent whose record
  lists a tool that another civilization runs, the caller opens a
  connection to that tool that is that agent's own. No two agents
  share a connection.
- **No name and no index.** The value has no member `name` of the
  tool and no member `index`. A tool has neither.
- **The program need not read it.** A program that reads the key
  learns which tool serves each entry of a merged list. No
  requirement of this part depends on it.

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

The `owner` is defined by `diverge-sdk-rs/src/civilization/key/owner.rs`:

```rust
{{ owner }}
```

A prefix, and a name under it, are defined by `diverge-sdk-rs/src/shared/mcp/prefix.rs`:

```rust
{{ prefix }}
```
