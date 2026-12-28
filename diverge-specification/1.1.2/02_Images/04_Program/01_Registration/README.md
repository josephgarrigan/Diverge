---
summary: 'The proxy sends every program exactly one POST /register, before any other request: a JSON object of the arguments, the template id, which record of the template the container is, the image, and the kind of the container; the program answers 2xx with a JSON object of the dependencies it declares and the permissions it holds, or refuses.'
files:
  register: diverge-sdk-rs/src/container_proxy/inside/register/mod.rs
  request: diverge-sdk-rs/src/container_proxy/inside/register/request/request.rs
  response: diverge-sdk-rs/src/container_proxy/inside/register/response/response.rs
  which: diverge-sdk-rs/src/shared/containers/request/which.rs
  image: diverge-sdk-rs/src/shared/containers/request/image.rs
  reference: diverge-sdk-rs/src/shared/containers/request/reference.rs
---

The **registration** is the request `POST /register`. The proxy sends
it to the program of every container exactly once, before any other
request. It hands the program what the container was made with, and
the program answers with what it depends on and what it may ask of
the civilization. This section states the request, the answer, the status,
and what follows the answer.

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
  container, and a [tool template](../02_Dependencies/#the-id) for a
  tool container. The template of a tool container is one template,
  whether an agent's program declared it or a caller made it by a
  request.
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
  [Dependencies](../02_Dependencies/#the-id) states.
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

The program answers a registration it accepts with a status in the
range `200` to `299` and a body that is exactly one JSON object.

| Member | Value | Absent |
|--------|-------|--------|
| `dependencies` | an array of tool templates, as [Dependencies](../02_Dependencies/) defines one | the program declares no dependency |
| `permissions` | an array of grants, as [Permissions](../03_Permissions/) defines one | the program holds no permission |

- **Both are optional.** The object `{}` is a complete answer: the
  program depends on nothing and may ask the civilization for nothing.
- **An empty array is an absent member.** A member whose value is an
  empty array states what its absence states.
- **`dependencies` is an agent's.** The order of the array is the
  order in which the program declares its dependencies. The proxy of
  a tool container does not carry the member on: a tool's program
  that answers with dependencies has declared none.
- **`permissions` is either type's.** The array is every permission
  the program holds over the civilization for the life of the container. A
  program that answers with no permission is refused every request
  of the civilization that a permission judges, as
  [Permissions](../03_Permissions/#the-declaration) states.
- **Fixed for the life of the container.** The answer is given once.
  Nothing the program sends afterwards adds to it, removes from it or
  replaces it.
- **Declared again at every start.** The answer of one container does
  not bind another. The program of every container of the image
  answers its own registration.

## The status

- **`2xx` with the answer.** A status in the range `200` to `299`
  whose body is the JSON object of [The answer](#the-answer) is the
  registration accepted. The program holds the arguments, the
  template, the record, the image and the kind from then on.
- **`2xx` with any other body.** A status in that range whose body is
  not such an object is a refusal. The registration has not happened.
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

- **The proxy carries the answer on.** The proxy hands the
  dependencies and the permissions to the provider's server, which
  hands them to the caller. Neither reads them.
- **The dependencies are deployed first.** The caller deploys every
  dependency the program declared before the container is held out
  as running. A dependency the caller cannot deploy ends the
  container.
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

**Remark.** A caller that is the reference civilization serves nothing a
program asks of it until the registration is complete: until the
permissions are held and every dependency is on record and deployed.
A request the program makes of a dependency it declared a moment
before is therefore answered by that dependency, and is not refused
for arriving early.

The registration is stated by `diverge-sdk-rs/src/container_proxy/inside/register/mod.rs`:

```rust
{{ register }}
```

The request is defined by `diverge-sdk-rs/src/container_proxy/inside/register/request/request.rs`:

```rust
{{ request }}
```

The answer is defined by `diverge-sdk-rs/src/container_proxy/inside/register/response/response.rs`:

```rust
{{ response }}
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
