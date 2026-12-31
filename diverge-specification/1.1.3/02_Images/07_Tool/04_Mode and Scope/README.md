---
summary: 'The mode of a tool image, lazy or eager, states how a caller keeps a container of the image running, and its scope, instance or template, states whose a tool of the image is, one agent’s or no one agent’s, and so how far one container is shared among the agents that have it; the image states both, they are read of every tool alike, and no template and no declaration states another.'
files:
  mode: diverge-sdk-rs/src/shared/containers/info/mode.rs
  scope: diverge-sdk-rs/src/shared/containers/info/scope.rs
  tool: diverge-sdk-rs/src/shared/containers/info/tool.rs
---

The document of every tool image states a `mode` and a `scope`. Both
state what the program is built to be, and the image is the only
party that states either. This section states what each determines,
and what a program therefore withstands.
[Mode](../../06_Agent/05_Mode/) states what the `mode` determines of
an agent.

## Who states them

- **The image.** The `mode` and the `scope` of a tool are those its
  [document](../../02_Document/#the-members-of-a-tools) states. No
  [tool template](../../04_Program/02_Tools/#the-tool-template) and no
  request states another.
- **Both are required.** Every tool's document states both.
- **Read of every tool.** There is exactly one family of tools. The
  `mode` and the `scope` are read alike of a tool an agent's
  template lists and of a tool attached to an agent, as
  [Tools](../../04_Program/02_Tools/#how-an-agent-has-a-tool) states the
  two. No tool is exempt from either.
- **A caller reads them.** A caller keeps and shares containers of
  the image by them. This part imposes no requirement on a caller: a
  sentence of this section that states what a caller does states what
  the program is built for.

## The mode

The `mode` states how a container of the image is kept running.

### What holds a container

A container of either mode runs while something **holds** it. Each of
the following holds a tool container.

1. An agent that has it is being started, has a message on its way,
   or is active.
2. An exchange is in flight into it.
3. A file operation, a command, a terminal, a frontend request or an
   API request is in progress on it.
4. Its own program has a scope open on its connection to the
   [civilization](../../05_Proxy/02_Civilization/).
5. A question put to it as an [authorizer](../05_Authorizer/) is not
   answered.

Nothing else holds a container of a `lazy` image. A container of an
`eager` image is held, besides, as [`eager`](#eager) states.

- **Deployed with its agent.** Every tool an agent has is deployed
  when that agent's container starts, and is then held and stopped as
  this section states. A tool that cannot be deployed fails the start
  of the agent's container.
- **Given to a running agent.** A tool that is attached to an
  agent while that agent's container runs is deployed before the agent
  is served it.
- **A tool that nothing has.** The `mode` keeps no container running
  for a tool that no agent has and that is not
  [named](../../04_Program/03_Authorizers/#a-named-tool) as an
  authorizer. Such a tool exists until it is deleted, as
  [Tools](../../04_Program/02_Tools/#the-life-of-a-tool) states.
- **Notifications hold nothing.** An agent that listens for the
  notifications of the MCP server holds no container by listening.
  The stream of notifications that the agent listens to ends when the
  container ends.
- **A session holds nothing.** A session that the proxy has open to
  the MCP server holds no container.

### `lazy`

- **Started on first use.** A container of a `lazy` image is started
  for the first thing that holds it.
- **Stopped when idle.** It is stopped once the caller's idle time
  has passed with nothing holding it.
- **Started again.** It is started again for the next thing that
  holds it. That is another container, registered anew.
- **Started again while an agent holds it.** Where a container ends
  that nothing asked to end, while an agent that has the tool is
  being started, has a message on its way, or is active, another
  container is started at once. Where that start fails, the start is
  repeated after a pause. The repetition ends when a container runs,
  and it ends when no agent holds the tool in that way. A container
  that ends while nothing holds it is not started again until
  something holds it or uses it.

### `eager`

- **Held by the agents that have it as well.** A container of an
  `eager` image is held, besides, for as long as any agent has the
  tool, whether or not that agent runs, and for as long as the tool is
  [named](../../04_Program/03_Authorizers/#a-named-tool) as an
  authorizer.
- **Started without a use.** It is started when an agent first comes
  to have the tool and when the tool is first named, and started when
  the caller itself starts while an agent has the tool or the tool is
  named. It is started again whenever its container ends while an
  agent has the tool or the tool is named.
- **No loop's end is its end.** It serves no one agent's loop, and
  the end of a loop does not stop it.

### What the program withstands

- **Being stopped.** A program of either mode may be stopped whenever
  nothing holds its container. The program is given no request that
  announces it.
- **Being stopped between exchanges.** A program of a `lazy` image
  may be stopped between two exchanges of one agent. The later
  exchange reaches another container, on a session the proxy of that
  container opens, as
  [MCP Server](../01_MCP%20Server/#the-sessions) states.
- **Being started again.** A program whose container was stopped is
  started again as another container. It answers a
  [registration](../../04_Program/01_Registration/) again.
- **Nothing in the container outlives it.** What a program keeps in
  the memory or on the filesystem of its container is not carried to
  the next container by anything this part provides. A program that
  is to keep something across containers keeps it in a
  [compartment](../../05_Proxy/03_Postgres/).

## The scope

The `scope` states whose a tool of the image is, and so how far one
container of the image is shared among the agents that have a tool
of one template.

| `scope` | One tool for | Its `owner`, at its registration |
|---------|--------------|----------------------------------|
| `instance` | each agent that has a tool of the template | `{"agent":{"template":…,"index":…}}`, the one agent |
| `template` | every agent that has a tool of the template, whatever agent template each is made from | the string `template` |

- **`instance`.** The tool is the one agent's own. The tools of two
  agents that have the same template are two tools, and two
  containers.
- **`template`.** The tool is no one agent's. Every agent that has
  the template has the one tool, and a template has at most one such
  tool.
- **The owner is always stated.** Every tool container is registered
  with an `owner`, and none with an `index`, as
  [Which record](../../04_Program/01_Registration/#which-record)
  states.
- **The template and the owner name the tool.** The same tool
  template under the same owner is the same tool, joined and not
  deployed again.
- **Either way of having it.** The `scope` gives the owner alike
  where an agent's template lists the tool template and where the tool
  is attached to an agent.

### What the scope determines

- **The compartments.** A program has the compartments of the three
  [scopes](../../05_Proxy/03_Postgres/#the-three-scopes) of Postgres
  whatever its `scope`, with one exception: the program of a tool
  whose image states the `scope` `template` has no compartment of the
  scope `instance`.
- **The life of what it keeps.** A tool whose owner is an agent is
  deleted by a request that names it and by the deletion of that
  agent, and its compartment of the scope `instance` is deleted with
  it. A tool that no agent has keeps that compartment. The
  compartment of the scope `template` is deleted with the tool
  template, and by nothing else.
- **Its callers.** A program of an image whose `scope` is `template`
  is called by every agent that has the tool, and tells them apart by
  the [caller](../01_MCP%20Server/#the-caller) each request states.

`mode` is defined by `diverge-sdk-rs/src/shared/containers/info/mode.rs`:

```rust
{{ mode }}
```

`scope` is defined by `diverge-sdk-rs/src/shared/containers/info/scope.rs`:

```rust
{{ scope }}
```

A tool's document is defined by `diverge-sdk-rs/src/shared/containers/info/tool.rs`:

```rust
{{ tool }}
```
