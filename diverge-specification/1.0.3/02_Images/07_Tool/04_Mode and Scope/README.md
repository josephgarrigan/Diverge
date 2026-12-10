---
summary: 'The mode of a tool image, lazy or eager, states how a caller keeps a container of the image running, and its scope, instance or template, states how far one container is shared among the agents whose programs declare the image; the image states both, and no template and no declaration states another.'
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
  tool template, no
  [dependency template](../../04_Program/02_Dependencies/) and no
  request states another.
- **Both are required.** Every tool's document states both.
- **A caller reads them.** A caller keeps and shares containers of
  the image by them. This part imposes no requirement on a caller: a
  sentence of this section that states what a caller does states what
  the program is built for.

## The mode

The `mode` states how a container of the image is kept running. It is
read alike of a tool a caller made by its own choice and of a
dependency.

### What holds a container

A container of either mode runs while something **holds** it. Each of
the following holds a tool container.

1. An agent it is served to is being started, has a message on its
   way, or is active.
2. An exchange is in flight into it.
3. A caller has a connection open to its MCP server through the
   daemon.
4. A file operation, a command, a terminal, a frontend request or an
   API request is in progress on it.
5. Its own program has a scope open on its connection to the
   [daemon](../../05_Proxy/02_Daemon/).

- **Deployed with its agent.** Every tool an agent is served is
  deployed when that agent's container starts, and is then held and
  stopped as this section states.

### `lazy`

- **Started on first use.** A container of a `lazy` image is started
  for the first thing that holds it.
- **Stopped when idle.** It is stopped once the caller's idle time
  has passed with nothing holding it.
- **Started again.** It is started again for the next thing that
  holds it. That is another container, registered anew.

### `eager`

- **Held by its attachments as well.** A container of an `eager`
  image is held, besides, for as long as any agent is attached to the
  tool, whether or not that agent runs.
- **Started without a use.** It is started at the attachment that
  first holds it, started again whenever its container ends while an
  agent is attached, and started when the caller itself starts while
  an agent is attached.
- **With no agent attached.** Once no agent is attached, it is held
  and stopped exactly as a container of a `lazy` image is.
- **No loop's end is its end.** It serves no one agent's loop, and
  the end of a loop does not stop it.

### What the program withstands

- **Being stopped.** A program of either mode may be stopped whenever
  nothing holds its container. The program is given no request that
  announces it.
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

The `scope` states how far one container of the image is shared among
the agents whose programs declare the image as a dependency.

| `scope` | One tool for | Its `owner`, at its registration |
|---------|--------------|----------------------------------|
| `instance` | each agent that declares the template | `{"agent":{"template":…,"index":…}}`, the one agent |
| `template` | every agent that declares the template, whatever agent template each is made from | the string `template` |

- **`instance`.** The tool deployed for one agent is that agent's
  own. The tools of two agents that declare the same template are two
  tools, and two containers.
- **`template`.** Every agent that declares the template is attached
  to the one tool.
- **Not read of a tool a caller made by its own choice.** Such a tool
  is one container of its own, whatever `scope` its document states.
  It is registered with an `index`, and with no `owner`.
- **The scope names the tool.** The same dependency template under
  the same owner is the same tool, joined and not deployed again.

### What the scope determines

- **The agent's files.** A dependency template states an
  [agent mount](../../04_Program/02_Dependencies/#an-agent-mount)
  only of an image whose `mode` is `lazy` and whose `scope` is
  `instance`.
- **The compartments.** A program has the compartments of the three
  [scopes](../../05_Proxy/03_Postgres/#the-three-scopes) of Postgres
  whatever its `scope`, with one exception: the program of a
  dependency whose image states the `scope` `template` has no
  compartment of the scope `instance`.
- **Its callers.** A program of an image whose `scope` is `template`
  is called by every agent that declares it, and tells them apart by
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
