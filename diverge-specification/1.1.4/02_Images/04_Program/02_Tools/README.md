---
summary: 'A tool template states an image, what a container of it is given beyond what the image needs, its arguments, its authorizer and its exposures, and is named by the SHA-256 of its canonical bytes; an agent has the tools its agent template lists, for as long as the agent exists, and the tools attached to it, until each is detached; a tool is one tool template under one owner, is made when an agent first has it or an authorizer first names it, and is kept until it is deleted.'
files:
  tools: diverge-sdk-rs/src/civilization/endpoints/tools/mod.rs
  agent_template: diverge-sdk-rs/src/civilization/template/template.rs
  template: diverge-sdk-rs/src/civilization/endpoints/tools/templates/template.rs
  expose: diverge-sdk-rs/src/civilization/expose/expose.rs
  door: diverge-sdk-rs/src/civilization/expose/door.rs
---

A **tool** is what an agent calls: one container of a tool image,
served to the agent through the [proxy](../../05_Proxy/01_MCP/). A tool
is made from a **tool template**. This section states who has a tool,
the form of a tool template, its id, how an agent comes to have a tool,
the rules by which a tool is made, and how long a tool exists.

## Who has a tool

- **An agent.** Only an agent has tools. A tool has none.
- **Not chosen by the program.** No program states, at its registration
  or in its document, what its agent has. The caller decides it, by the
  template the agent is made from and by the requests that attach a
  tool and detach one.
- **Registered as every tool container is.** The container of a tool is
  registered as [Registration](../01_Registration/) states, with the
  `arguments` its template states, the id of its template, and its
  `owner`.

## The tool template

A tool template is one JSON object.

| Member | Value | Required |
|--------|-------|----------|
| `image` | the image, as [The image](../01_Registration/#the-image) states one | yes |
| `extra_memory` | a whole number of bytes, at least `0` and at most `18446744073709551615` | yes |
| `extra_disk` | a whole number of bytes, at least `0` and at most `18446744073709551615` | yes |
| `arguments` | any JSON value | yes |
| `authorizer` | an authorizer, as [Authorizers](../03_Authorizers/#the-forms) states one | yes |
| `expose` | an array of exposures | no |

- **One kind of template.** There is exactly one kind of tool
  template, whichever way an agent has a tool of it.
- **Made by a request.** A caller makes a tool template by a request of
  the civilization protocol, which this part does not define. Nothing
  else makes one.
- **`image`.** The tool image the tool is a container of.
- **`extra_memory`.** What the container has beyond the `memory` the
  image's document states. The limit of the container is the sum of
  the two. The value `0` gives the container what the image states
  and no more.
- **`extra_disk`.** What the container may write beyond the `disk`
  the image's document states, summed as `extra_memory` is.
- **`arguments`.** The arguments the tool's container is registered
  with, verbatim.
- **`authorizer`.** What decides which requests of the civilization
  the tool's program is served, as [Authorizers](../03_Authorizers/)
  states. A template that lacks the member is no tool template.
- **`expose`.** The doors of the tool that are reached at a public
  URL. The array is absent when it is empty.
- **The `door` of an exposure.** An exposure names the door `frontend`
  only where the document of the template's image states `frontend` as
  `true`, and names the door `api` only where that document states
  `api` as `true`. No tool is made from a template of which an exposure
  names a door that the document does not state as `true`.
- **The `path` of an exposure.** An exposure names a `path` only where
  the `scope` that the document of the template's image states is
  `template`. No tool is made from a template whose image's `scope` is
  `instance` and of which an exposure names a `path`. An exposure of
  such a template may name a `provider`.
- **No provider.** A tool template names no provider for the
  container. The container runs where the caller chooses at each
  start. The `provider` of an exposure is the provider that serves the
  URL, and states nothing of where the container runs.
- **What the template does not state.** How the container is kept
  running, how far it is shared, and the memory and the disk it
  needs, are stated by the document of the image the template names,
  in its `mode`, its `scope`, its `memory` and its `disk`. No tool
  template states any of them.
- **No name and no instructions.** A tool template has no member that
  names it and none that describes it.

## The id

- **The hash.** The id of a tool template is the lowercase
  hexadecimal SHA-256 of its canonical bytes: sixty-four characters.
- **The canonical bytes.** The canonical bytes are the template as
  compact JSON, with every absent member omitted, the `references` of
  its `image` omitted, and the keys of every object, at every depth,
  sorted. The `arguments`, the `authorizer` and every exposure are
  included.
- **One id, one template.** Two tool templates of one id are one
  template.
- **A member that differs makes another template.** A template that
  differs from another in its `arguments`, in its `authorizer`, or in
  any other member its
  canonical bytes include, has another id and is another template.
- **The template and the owner name the tool.** A **tool** is exactly
  one tool template under exactly one owner. The owner is the one
  agent the tool is for, where the document of the template's image
  states the `scope` `instance`, and is no agent, where it states the
  `scope` `template`, as
  [Mode and Scope](../../07_Tool/04_Mode%20and%20Scope/#the-scope)
  states. The same template under the same owner is the same tool,
  whichever agent has it. It is joined, and it is not deployed
  again.
- **No name and no index.** A tool has no name and no index. Its
  template's id and its owner are the whole of what names it.

## How an agent has a tool

An agent **has** a tool in exactly one of two ways. The agent's
template **lists** the tool's template, or the tool is **attached** to
the agent. No agent has one tool both ways.

- **The list of an agent template.** An agent template has the member
  `tools`, an array of the ids of zero or more tool templates. The
  member is absent when the array is empty. The array and its order are
  among the canonical bytes of the agent template, and so part of its
  id.
- **Every template listed exists.** The caller makes no agent template
  that lists an id of which it holds no tool template, and none that
  lists one id twice. The caller asks nothing else of the templates
  listed when it makes the agent template.
- **Had from the making of the agent.** An agent has, from its making
  until its deletion, one tool of each tool template that its template
  lists. The caller finds each tool, or makes it, when it makes the
  agent. Where one of the tools may not be made, the caller makes
  neither the agent nor any of them.
- **Never detached.** The caller refuses a request that detaches a tool
  whose template the agent's template lists, and detaches nothing that
  the request names. The caller refuses a request that attaches such a
  tool.
- **Attached.** A tool that is attached to an agent is the agent's from
  the request that attaches it until a request that detaches it, or
  until the deletion of the agent. A tool may be attached to an
  agent, and detached from it, while the agent's container runs.
- **The order.** The tools that the agent's template lists precede the
  tools attached to the agent. The first are in the order of the list.
  The second are in the order in which they were attached.
- **Not whether it runs.** The making of an agent does not ask whether
  a container of each of its tools is able to run. A tool whose
  container does not start fails the start of the agent's container.

## The making of a tool

The caller makes a tool where an agent first has it, or where a template
or an account first names it as an [authorizer](../03_Authorizers/#the-forms)
by its template alone, and where it does not exist. Nothing else makes a
tool. The caller makes no tool that does not keep the following rules.

1. **A tool image.** The image the template names is a tool image, and
   its document is one the caller can read.
2. **The sums are within the limit.** Neither the sum of the image's
   `memory` and `extra_memory`, nor the sum of the image's `disk` and
   `extra_disk`, exceeds `18446744073709551615`.
3. **The exposures are admitted.** Every exposure keeps the rules of
   [an exposure](#the-tool-template).
4. **No path is another tool's.** No exposure of the tool has the path
   of an exposure of another tool that exists, where both name the same
   provider or where either names none.

- **A tool that is not made.** The making of an agent, the attachment
  or the naming that would have made the tool is refused, whole.
- **A path is kept.** A tool has the paths of its exposures from its
  making until its deletion, whether or not an agent has it and
  whether or not it is named.
- **A tool that exists.** A tool that exists is held to none of these
  rules again.

## The life of a tool

- **A tool is kept until it is deleted.** A tool that no agent has
  continues to exist. The caller keeps its compartment of the scope
  `instance` and the database of that compartment. The caller does not
  keep the tool's container running, whatever the `mode` its image
  states, and opens no exposure of the tool, except where the tool is
  [named](../03_Authorizers/#a-named-tool) as an authorizer.
- **Had again, it is the same tool.** An agent that comes to have a tool
  that exists has that tool. The tool's program finds in the compartment
  of the scope `instance` everything that the compartment held.
- **What deletes a tool.** A tool is deleted by a request that names
  it, by the deletion of the agent that owns it, and by the deletion
  of an agent that deletes the tool's template. The caller
  refuses the request while any agent has the tool, and while the tool
  is [named](../03_Authorizers/#a-named-tool) as an authorizer. An
  attachment that fails after it made a tool removes that tool where no
  other agent has it. Nothing else deletes a tool.
  With a tool whose owner is an agent, the caller deletes the tool's
  compartment of the scope `instance`, and the database of that
  compartment, as
  [Postgres](../../05_Proxy/03_Postgres/#the-three-scopes) states the
  compartment.
- **The template stays.** The deletion of the last tool of a template
  deletes nothing of the template. A tool template is deleted by a
  request that names it, and the caller refuses that request while
  a tool of the template exists and while an agent template lists the
  tool template. A tool template is also deleted by
  the deletion of an agent, where the template names a tool of that
  agent's as its authorizer, as
  [Authorizers](../03_Authorizers/#the-deletion-of-an-agent-that-owns-a-named-tool)
  states. Nothing else deletes a tool template. The compartment of the scope
  `template` of a tool template is deleted with the template, and by
  nothing else.
- **The deletion of an agent.** The caller deletes, with an agent,
  every tool whose owner is that agent. Where such a tool is
  [named](../03_Authorizers/#a-named-tool) as an authorizer, the
  caller either refuses the deletion or deletes what names the tool
  too, as
  [Authorizers](../03_Authorizers/#the-deletion-of-an-agent-that-owns-a-named-tool)
  states. The caller deletes no other tool that the agent had.

The rules are stated by `diverge-sdk-rs/src/civilization/endpoints/tools/mod.rs`:

```rust
{{ tools }}
```

An agent template is defined by `diverge-sdk-rs/src/civilization/template/template.rs`:

```rust
{{ agent_template }}
```

A tool template is defined by `diverge-sdk-rs/src/civilization/endpoints/tools/templates/template.rs`:

```rust
{{ template }}
```

An exposure is defined by `diverge-sdk-rs/src/civilization/expose/expose.rs`:

```rust
{{ expose }}
```

and by `diverge-sdk-rs/src/civilization/expose/door.rs`:

```rust
{{ door }}
```
