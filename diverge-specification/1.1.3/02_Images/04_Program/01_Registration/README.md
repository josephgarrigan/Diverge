---
summary: 'The proxy sends every program exactly one POST /register, before any other request: a JSON object of the arguments, the template id, which record of the template the container is, the image, and the kind of the container; the program accepts it with a 2xx, whose body no party reads, or refuses.'
files:
  register: diverge-sdk-rs/src/container_proxy/inside/register/mod.rs
  request: diverge-sdk-rs/src/container_proxy/inside/register/request/request.rs
  which: diverge-sdk-rs/src/shared/containers/request/which.rs
  image: diverge-sdk-rs/src/shared/containers/request/image.rs
  reference: diverge-sdk-rs/src/shared/containers/request/reference.rs
---

The **registration** is the request `POST /register`. The proxy sends
it to the program of every container exactly once, before any other
request. It hands the program what the container was made with, and
the program accepts it or refuses it. This section states the request,
the answer, and what follows the answer.

## The request

The proxy sends `POST /register` with the header
`Content-Type: application/json`. The body is exactly one JSON object
of exactly five members.

| Member | Value | States |
|--------|-------|--------|
| `arguments` | any JSON value | the arguments the container was made with, verbatim |
| `template` | a string of exactly 64 characters, each a digit or a letter of `a` to `f` | the id of the template the container was made from |
| `index`, or `owner` | as [Which record](#which-record) states | which record of that template the container is |
| `image` | a JSON object, as [The image](#the-image) states | the image the container runs |
| `kind` | exactly the string `agent` or exactly the string `tool` | the kind of the container |

- **`arguments`.** The value is the `arguments` of the request that
  made the container, as the caller sent them. The proxy does not
  read the value and does not alter it. What the value may be is
  stated by the `schema` of the image's
  [document](../../02_Document/#the-members-of-every-type), and the
  program is asked for no schema.
- **`template`.** The value is the lowercase hexadecimal SHA-256 of
  the canonical bytes of the template: an agent template for an agent
  container, and a [tool template](../02_Tools/#the-id) for a
  tool container.
- **`kind`.** The value is the string `agent` in the registration of
  an agent container, and the string `tool` in the registration of a
  tool container. No other string is a `kind`. The proxy fills the
  member from the begin it was given. The provider's server does not
  send it.
- **What names the compartments.** The `template`, the `index` or
  the `owner`, the `kind` and the `digest` of the `image` are what the
  name of each of the container's compartments is computed from, as
  [The compartment's name](../../05_Proxy/03_Postgres/#the-compartments-name)
  states. The program computes the name of every role of its
  compartments from them.
- **Held for the life of the container.** The five members do not
  change for the life of the container. The proxy hands them to the
  program once and never again.

### Which record

Exactly one of the members `index` and `owner` is present, beside
`template`.

- **`index`.** An unsigned whole number. It is present in the
  registration of every agent container, and in the registration of
  no tool container. It is the number of the agent among all the
  agents the caller made from the template.
- **`owner`.** It is present in the registration of every tool
  container, and in the registration of no agent container. Its value
  is one of exactly two forms.
  - The string `template`: the tool is no one agent's, and the
    container serves every agent that has the tool. The image's
    `scope` is `template`.
  - The object `{"agent":{"template":<id>,"index":<number>}}`: the
    tool is the one agent's that the object names, by the id of that
    agent's template and that agent's `index`. The object `agent` has
    the member `name` besides, a string, where that agent has a name.
    The image's `scope` is `instance`.
- **A tool has no index.** No registration of a tool container
  carries `index`. A tool is named by its template and its owner, as
  [Tools](../02_Tools/#the-id) states.
- **The record's own name.** The `template` and the `index` of an
  agent, and the `template` and the `owner` of a tool, together name
  the record the container is of. A program names itself by them in
  whatever it asks of the civilization.

### The image

The value of `image` is a JSON object.

- **`digest`.** A string, required: the manifest digest of the image,
  in the form `<algorithm>:<hex>`. The digest identifies the image.
- **`references`.** An array, present only when it is not empty. Each
  element is an object of exactly two members: `registry`, a string,
  the host of a registry, with no scheme and no path; and `name`, a
  string, the path of a repository at that registry, with no host and
  no tag. A reference states where the bytes of the image may be
  fetched. It does not identify the image.
- **The provider supplies it.** The value is the `image` of the
  request that made the container, as the provider carried it.

## The answer

- **`2xx`.** A status in the range `200` to `299` is the registration
  accepted. The program holds the arguments, the template, the record,
  the image and the kind from then on.
- **The body is not read.** The proxy reads nothing of the body of an
  answer whose status is in that range, whatever the body is. An empty
  body is a complete answer.
- **The program declares no tool.** The tools an agent has are those
  its template lists and those attached to it, as
  [Tools](../02_Tools/#how-an-agent-has-a-tool) states. Nothing the
  program answers adds one or removes one.
- **The program declares nothing of its authority.** Which requests of
  the civilization the program is served is decided by the authorizer
  of the template its container was made from, as
  [Authorizers](../03_Authorizers/) states.
- **Any other status.** A status outside that range is the program
  refusing the registration, as
  [A refusal](../#a-refusal) states. The reason is the body. The
  container does not begin, and the provider's server is answered
  with the error.
- **A second registration.** A program that has accepted a
  registration answers every later `POST /register`, whatever its
  body, with the status `409` and the body exactly
  `{"kind":"registered"}`.

## After the answer

- **A tool's server is asked its name.** When a tool's program has
  answered its registration, the proxy sends the program's MCP server
  exactly one `server/discover` on the protocol version `2026-07-28`,
  and exactly one `initialize` on the protocol version `2025-11-25`
  where the `server/discover` is not answered with a name, as
  [MCP Server](../../07_Tool/01_MCP%20Server/#the-name) states. A
  tool's program serves the Model Context Protocol at `/mcp` by the
  time it answers its registration. A server that answers neither
  with a name is a container that does not begin.
- **The program may ask at once.** From the moment it has answered,
  the program may open connections to the [proxy](../../05_Proxy/).
- **What the program asks early waits.** A connection the program
  opens to the proxy before the proxy has told the provider's server
  that the container has begun is held by the proxy. Nothing the
  program sends on it is lost, and nothing on it is answered, until
  then. What waited is then served in the order the program sent it.
- **A program that withholds its answer waits on itself.** A program
  that opens a connection to the proxy before it has answered the
  registration, and that does not answer the registration until that
  connection is answered, is never answered. Such an image does not
  conform.

**Remark.** The reference civilization holds the tools of an agent on
record before it asks for the agent's container. A request that the
program makes of a tool of its agent as soon as it has answered its
registration is answered by that tool. Where the tool is not running,
the request waits until the start of the agent is complete, and is not
refused for arriving early.

The registration is stated by `diverge-sdk-rs/src/container_proxy/inside/register/mod.rs`:

```rust
{{ register }}
```

The request is defined by `diverge-sdk-rs/src/container_proxy/inside/register/request/request.rs`:

```rust
{{ request }}
```

Which record a container is, is defined by `diverge-sdk-rs/src/shared/containers/request/which.rs`:

```rust
{{ which }}
```

The image is defined by `diverge-sdk-rs/src/shared/containers/request/image.rs`:

```rust
{{ image }}
```

A reference is defined by `diverge-sdk-rs/src/shared/containers/request/reference.rs`:

```rust
{{ reference }}
```
