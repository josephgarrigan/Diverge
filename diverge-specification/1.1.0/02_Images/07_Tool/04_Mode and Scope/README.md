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
  [tool template](../../04_Program/02_Dependencies/#the-tool-template),
  no declaration and no request states another.
- **Both are required.** Every tool's document states both.
- **Read of every tool.** There is exactly one family of tools. The
  `mode` and the `scope` are read alike of a tool an agent declares
  and of a tool the record of an agent lists, as
  [Dependencies](../../04_Program/02_Dependencies/#what-a-registration-does)
  states the two. No tool is exempt from either.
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
3. A party has a hold on it. A party asks for a hold over a
   connection that the party has open to its MCP server through the
   civilization, as [A connection and a hold](#a-connection-and-a-hold)
   states.
4. A file operation, a command, a terminal, a frontend request or an
   API request is in progress on it.
5. Its own program has a scope open on its connection to the
   [civilization](../../05_Proxy/02_Civilization/).

- **Deployed with its agent.** Every tool an agent has is deployed
  when that agent's container starts, and is then held and stopped as
  this section states. A tool that cannot be deployed fails the start
  of the agent's container.
- **Given to a running agent.** A tool that the record of an agent
  comes to list while that agent's container runs is deployed before
  the agent is served it.
- **No tool without an agent.** A tool exists only while something
  has it, as
  [Dependencies](../../04_Program/02_Dependencies/#what-a-registration-does)
  states. No container of a tool image runs for a tool that does not
  exist.

### A connection and a hold

A **connection**, in this section, is a connection that a party has
open to the MCP server of a tool through the civilization. A **hold** is
what a party asks the civilization for over a connection in order that a
container of the tool is kept running.

- **A connection holds no container of a `lazy` image.** A party
  holds no container of a `lazy` image by having a connection open. A
  container of a `lazy` image is stopped once the caller's idle time
  has passed with nothing holding it, whether or not a connection is
  open. A connection that is open when the container is stopped stays
  open.
- **The opening of a connection starts a container.** Where no
  container of the tool runs when a party opens a connection, a
  container is started for the opening. The opening holds no
  container.
- **An exchange starts a container.** Where no container of the tool
  runs when a party sends an exchange on a connection, a container is
  started for the exchange. The exchange holds that container until
  it is answered, as item 2 states.
- **A hold starts a container.** Where no container of the tool runs
  when a party asks for a hold, a container is started for the hold.
- **The answer to a hold.** The civilization answers a hold once a
  container of the tool runs, and the answer states that the
  container is held. Where no container can be started, the civilization
  answers the hold with an error, and the hold holds no container.
- **What a hold holds.** A hold holds the container from the answer
  to the hold until the hold ends.
- **The end of a hold.** A hold ends when the party that asked for it
  cancels it, when the connection it was asked over ends, or when the
  container it holds ends. No container is started for a hold that
  has ended. A party that requires a container to be held after a
  hold has ended asks for another hold.
- **The agent of another civilization.** A civilization whose agent's record
  lists a tool that another civilization runs keeps a connection open to
  that tool, for that agent, for as long as the record lists the
  tool, whether or not the agent runs. The civilization opens the
  connection again where the connection has ended. The civilization asks
  for a hold over that connection while the agent is being started,
  has a message on its way, or is active, and cancels the hold when
  none of the three is so. A tool container is held for an agent of
  another civilization as item 1 states that it is held for an agent of its
  own civilization. Where a hold ends because the container it holds ended,
  the civilization asks for another hold at once while one of the three is
  so, and a container is started for that hold. Where a hold is
  answered with an error, the civilization asks for another hold after a
  pause while one of the three is so.
- **The mode is not stated on a connection.** No answer on a
  connection states the `mode` of the tool. A party asks for a hold
  in the same way whatever the `mode`.
- **Notifications hold nothing.** A party that listens for the
  notifications of the MCP server holds no container by listening,
  whether the party is an agent that has the tool or a party that
  listens over a connection. No container is started for a party
  that listens over a connection. The stream of notifications that
  such a party listens to ends when the container ends.
- **A session holds nothing.** A session that the proxy has open to
  the MCP server holds no container.

### `lazy`

- **Started on first use.** A container of a `lazy` image is started
  for the first thing that holds it. A container is started, besides,
  for the opening of a connection where no container runs, and the
  opening holds no container.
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
  tool, whether or not that agent runs.
- **Held by the connections open to it as well.** A container of an
  `eager` image is held, besides, for as long as any party has a
  connection open to its MCP server through the civilization, whether or
  not that party has asked for a hold.
- **Started without a use.** It is started when an agent first comes
  to have the tool, and started when the caller itself starts while
  an agent has the tool. It is started again whenever its container
  ends while an agent has the tool or a party has a connection open
  to its MCP server through the civilization.
- **With no agent that has it.** While no agent has the tool and a
  connection to its MCP server keeps it in existence, that connection
  holds its container as an agent that has the tool holds it.
- **A hold adds nothing.** A hold that a party asks for over a
  connection to the MCP server of a tool of an `eager` image is
  answered and is ended as
  [A connection and a hold](#a-connection-and-a-hold) states. The
  hold holds no container that the connection does not hold.
- **No loop's end is its end.** It serves no one agent's loop, and
  the end of a loop does not stop it.

### What the program withstands

- **Being stopped.** A program of either mode may be stopped whenever
  nothing holds its container. The program is given no request that
  announces it.
- **Being stopped under an open connection.** A program of a `lazy`
  image may be stopped while a party has a connection open to its MCP
  server through the civilization. An exchange that the party sends on that
  connection after the container was stopped reaches another
  container, on a session the proxy of that container opens, as
  [MCP Server](../01_MCP%20Server/#the-sessions) states.
- **Being started again.** A program whose container was stopped is
  started again as another container. It answers a
  [registration](../../04_Program/01_Registration/) again, and
  declares its permissions again.
- **Nothing in the container outlives it.** What a program keeps in
  the memory or on the filesystem of its container is not carried to
  the next container by anything this part provides. A program that
  is to keep something across containers keeps it in a
  [compartment](../../05_Proxy/03_Postgres/), or in a volume its template
  mounts.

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
  where an agent declares the template and where the record of an
  agent lists it.

### What the scope determines

- **The agent's files.** A tool template states an
  [agent mount](../../04_Program/02_Dependencies/#an-agent-mount)
  only of an image whose `mode` is `lazy` and whose `scope` is
  `instance`.
- **The compartments.** A program has the compartments of the three
  [scopes](../../05_Proxy/03_Postgres/#the-three-scopes) of Postgres
  whatever its `scope`, with one exception: the program of a tool
  whose image states the `scope` `template` has no compartment of the
  scope `instance`.
- **The life of what it keeps.** A tool whose owner is an agent is
  deleted when nothing has it, and when that agent is deleted, and
  its compartment of the scope `instance` is deleted with it. The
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
