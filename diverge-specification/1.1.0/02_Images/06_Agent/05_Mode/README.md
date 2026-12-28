---
summary: 'The mode of an agent image, lazy or eager, states how a caller keeps a container of the image running: a lazy agent runs while something holds it and is stopped once the caller’s idle time passes with nothing holding it, and an eager agent is kept running for as long as the agent exists; the image states it, and no template states another.'
files:
  mode: diverge-sdk-rs/src/shared/containers/info/mode.rs
  agent: diverge-sdk-rs/src/shared/containers/info/agent.rs
---

The document of every agent image states a `mode`, exactly `lazy` or
exactly `eager`, as the document of every tool image does. The `mode`
states how a caller keeps a container of the image running, and the
image is the only party that states it. This section states what each
value determines of an agent, and what a program therefore
withstands. [Mode and Scope](../../07_Tool/04_Mode%20and%20Scope/)
states what each determines of a tool.

## Who states it

- **The image.** The `mode` of an agent is the one its
  [document](../../02_Document/#the-members-of-every-type) states. No
  agent template and no request states another.
- **It is required.** Every agent's document states it.
- **A caller reads it.** A caller keeps containers of the image
  running by it. This part imposes no requirement on a caller: a
  sentence of this section that states what a caller does states what
  the program is built for.

## What holds a container

A container of either mode runs while something **holds** it. Each of
the following holds an agent container.

1. A loop runs in it, or an MCP exchange its own program asked for is
   in flight.
2. A message is on its way to it.
3. A run its own program asked for by
   [`POST /autonomous`](../06_Autonomous/) waits to begin.
4. A caller has a connection open through the civilization on which it
   calls tools as the agent.
5. A file operation, a command or a terminal is in progress on it.
6. A tool that the agent owns and that mounts the agent's files
   runs.
7. Its own program has a scope open on its connection to the
   [civilization](../../05_Proxy/02_Civilization/).

## `lazy`

- **Started on first use.** A container of a `lazy` image is started
  for the first thing that holds it.
- **Stopped when idle.** It is stopped once the caller's idle time
  has passed with nothing holding it.
- **Started again.** It is started again for the next thing that
  holds it. That is another container, registered anew.

## `eager`

- **Held for the life of the agent.** A container of an `eager` image
  is held for as long as the agent exists, whether or not anything
  else holds it.
- **Started without a use.** It is started when the agent is made,
  started again whenever its container ends, and started when the
  caller itself starts.
- **Never stopped when idle.** The caller's idle time never stops it.
- **Not active by being held.** Being kept running does not make the
  agent active. The agent is active while a loop runs in it, and
  inactive otherwise, exactly as a `lazy` agent is.
- **Work of its own.** A program that is to work without being handed
  a message or a decision asks for a run of its own by
  [`POST /autonomous`](../06_Autonomous/).

## What the program withstands

- **Being stopped.** A program of either mode may be stopped. A
  program of a `lazy` image may be stopped whenever nothing holds its
  container. A program of an `eager` image may be stopped whenever its
  container ends for any reason, the caller's own stop among them. The
  program is given no request that announces it.
- **Being started again.** A program whose container was stopped is
  started again as another container. It answers a
  [registration](../../04_Program/01_Registration/) again, and
  declares its dependencies and its permissions again.
- **Started with nothing to do.** A container of an `eager` image is
  started with no message and no decision held for it. The proxy
  sends its program no `POST /run` until the proxy holds something for
  the agent or the program asks for a run of its own.
- **Nothing in the container outlives it.** What a program keeps in
  the memory or on the filesystem of its container is not carried to
  the next container by anything this part provides. A program that
  is to keep something across containers keeps it in a
  [compartment](../../05_Proxy/03_Postgres/), or in a volume its
  template mounts.

`mode` is defined by `diverge-sdk-rs/src/shared/containers/info/mode.rs`:

```rust
{{ mode }}
```

An agent's document is defined by `diverge-sdk-rs/src/shared/containers/info/agent.rs`:

```rust
{{ agent }}
```
