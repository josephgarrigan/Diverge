---
summary: 'An agent image is an image whose document states the type agent and a mode, lazy or eager; its program answers the registration, POST /run, which starts exactly one loop and answers it as a stream of chunks, and POST /enqueue, which hands a running loop one further item of its own kind, chat messages or a structured decision, and may ask the proxy for a run of its own by POST /autonomous; at most one loop runs at a time.'
files:
  agent: diverge-sdk-rs/src/container_proxy/inside/agent/mod.rs
---

An **agent image** is an image whose [document](../02_Document/)
states the `type` `agent`. Its program is an agent: it is handed chat
messages, or exactly one structured decision, or asks for a run of
its own, and reports everything it does in each loop as a stream of
chunks. This section states what an
agent image is besides what [Image](../01_Image/) states of every
image, and the rules that hold across its requests.

## What an agent image is

- **The document.** The document states the `type` `agent`, and at
  least one of `chat` and `structured_decisions` as an object, as
  [The members of an agent's](../02_Document/#the-members-of-an-agents)
  states.
- **The mode.** The document states the `mode` `lazy` or the `mode`
  `eager`, as every document does. [Mode](05_Mode/) states what each
  determines of an agent.
- **The program.** The program answers exactly three requests of the
  proxy.

| The proxy sends | With | The program answers | Defined by |
|-----------------|------|---------------------|------------|
| `POST /register` | the registration | `2xx`, whose body no party reads, or a refusal | [Registration](../04_Program/01_Registration/) |
| `POST /run` | chat messages, exactly one structured decision, or nothing, a run the program asked for itself | `2xx` as a stream of chunks, or a refusal | [Run](01_Run/) |
| `POST /enqueue` | chat messages, while a loop that chat messages or the program started runs; or exactly one structured decision, while a loop that a structured decision started runs | `204`, `409`, or a refusal | [Enqueue](02_Enqueue/) |

- **No MCP server, no frontend and no API.** The proxy sends an
  agent's program no request at `/mcp`, beneath `/frontend` or
  beneath `/api`, and no `POST /authorizer`. An agent's document
  states no `frontend`, no `api` and no `authorizer`.
- **What the program may dial.** The program may use everything
  [Proxy](../05_Proxy/) offers: the MCP server, the civilization, Postgres,
  and [`POST /autonomous`](06_Autonomous/), by which it asks for a run
  of its own.
- **How an agent comes to have a tool.** An agent has a tool in
  exactly one of two ways: its template lists the tool's template, or
  the tool is attached to the agent, as
  [Tools](../04_Program/02_Tools/#how-an-agent-has-a-tool) states. Only
  an agent has tools. The program is served the tools of both ways through the
  one [MCP server](../05_Proxy/01_MCP/) of the proxy, and nothing in
  that server's lists states by which way the agent has a tool.
- **A tool may come and go while the program runs.** A tool may
  be attached to an agent, and an attached tool may be detached, while
  the agent's container runs and while a loop runs in it. The program
  is told by the notification that the list of tools changed, as
  [MCP](../05_Proxy/01_MCP/#the-notifications) states. A tool
  that the agent's template lists never goes.
- **The program does not choose its tools.** An image whose program
  uses particular tools states in its
  [document](../02_Document/) which tool templates an agent template
  of the image lists. No party compares the tools an agent has with
  the tools its program uses. The program is served the tools the
  agent has, and no others.

## The loop

- **A loop.** A **loop** is one run of the agent: it begins when the
  program accepts a `POST /run`, and it ends when the stream that
  answers that request ends.
- **One at a time.** At most one loop runs in a container at a time.
  The proxy sends no `POST /run` while a loop runs. A program that is
  sent one all the same refuses it.
- **Loops follow one another.** A container runs any number of loops,
  one after another. Each loop resumes the conversation the loop
  before it left.
- **Registration precedes the first.** The proxy sends no `POST /run`
  before the program has accepted its registration. A program that is
  sent one all the same refuses it with the body exactly
  `{"kind":"unregistered"}`.
- **The arguments are not sent again.** No `POST /run` and no
  `POST /enqueue` carries the arguments. Every loop runs as the agent
  the program made of the arguments of its registration.

## Chat, structured decisions and runs of its own

- **Three kinds of loop.** A `POST /run` carries chat messages,
  exactly one structured decision, or nothing. It never carries both
  a message and a decision.
- **Chat.** A loop that chat messages start is a turn of a
  conversation. Further messages join it while it runs, by
  `POST /enqueue`.
- **A structured decision.** A loop that a structured decision starts
  answers that decision, and every further decision the proxy hands it
  by `POST /enqueue`, and ends when no decision is left. No chat
  message joins it, and no decision joins a loop of another kind:
  [Structured Decisions](04_Structured%20Decisions/) states it.
- **A run of its own.** A loop that the program asked for by
  [`POST /autonomous`](06_Autonomous/) is given nothing. It works from
  what the program holds. Chat messages join it while it runs, by
  `POST /enqueue`, as they join a loop that chat messages started.
- **By the document.** A program whose document states `chat` as
  `false` is handed no chat message by a conforming caller, and
  refuses one it is handed. A program whose document states
  `structured_decisions` as `false` is handed no structured decision
  by a conforming caller, and refuses one it is handed.

## Delivery

A message is **delivered** when the program has it. The proxy reports
each message as delivered to the provider's server by the following
rules, and by no other.

1. A message a `POST /run` carried is delivered when the program
   answers that request with a status in the range `200` to `299`.
2. A message a `POST /enqueue` carried is delivered when the program
   answers that request with the status `204`.
3. A message of a request the program refused is not delivered. Its
   fate is the error, in the program's words.
4. A message is delivered at most once. A message the program has
   answered as delivered is never sent to the program again.

- **The program answers once it has the item.** The program answers
  a `POST /run` with its `2xx`, and a `POST /enqueue` with its `204`,
  once it has taken what the request carries, and before the work of
  the turn it starts. The program does not delay either answer for
  the answer of a model, or for anything else the turn does. A
  program that answers one structured decision at a time answers a
  `POST /enqueue` that carries a decision once it has answered the
  decision before it, as [Enqueue](02_Enqueue/#the-status) states.
- **Nothing withdraws a message.** A message the program has answered
  as delivered is the program's. No request of the proxy takes it
  back.

The server of an agent's program is stated by `diverge-sdk-rs/src/container_proxy/inside/agent/mod.rs`:

```rust
{{ agent }}
```
