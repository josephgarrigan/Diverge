---
summary: 'A program declares, in the answer to its registration, zero or more grants: each exactly one JSON object of exactly one member, named for one of seventeen kinds, whose value states the actions held and how far they reach; the grants are the whole of what the program may ask of the daemon for the life of its container.'
files:
  permission: diverge-sdk-rs/src/shared/permission/mod.rs
  grant: diverge-sdk-rs/src/shared/permission/grant.rs
  reach: diverge-sdk-rs/src/shared/permission/reach.rs
  tags: diverge-sdk-rs/src/shared/permission/tags.rs
  tagging: diverge-sdk-rs/src/shared/permission/tagging.rs
  within: diverge-sdk-rs/src/shared/permission/within.rs
  agents_permission: diverge-sdk-rs/src/shared/permission/agents/permission.rs
  agents_within: diverge-sdk-rs/src/shared/permission/agents/within.rs
  agents_templates_within: diverge-sdk-rs/src/shared/permission/agents_templates/within.rs
  standalone_tools_within: diverge-sdk-rs/src/shared/permission/standalone_tools/within.rs
  standalone_tools_templates_within: diverge-sdk-rs/src/shared/permission/standalone_tools_templates/within.rs
  connected_standalone_tools_within: diverge-sdk-rs/src/shared/permission/connected_standalone_tools/within.rs
  dependency_tools_within: diverge-sdk-rs/src/shared/permission/dependency_tools/within.rs
---

A **permission** is what a program may ask of the daemon. A program
declares its permissions as an array of **grants**, in the member
`permissions` of the answer to its
[registration](../01_Registration/#the-answer). This section states
what a declaration is, the form of a grant, the seventeen kinds, how
far a grant reaches, and the words a reach may be.

## The declaration

- **Either type.** The program of an agent container and the program
  of a tool container each declare permissions, in the same form.
- **The whole of it.** The grants a program declares are the whole of
  its authority over the daemon for the life of its container. The
  program holds no permission it did not declare.
- **None declared, none held.** A program that declares no grant is
  refused everything it asks of the daemon.
- **Grants only add.** No grant takes from another. A program that is
  to reach two sets of records declares one grant for each.
- **Fixed at the registration.** A declaration is made once for a
  container, and nothing the program sends afterwards changes it.
- **Relayed unread.** The proxy and the provider's server carry the
  array to the caller as the program wrote it, and read none of it.
- **What an action permits is not defined here.** Which request of
  the daemon each action permits is defined by the `daemon` module of
  the reference crate, as [Images](../../#not-defined) states. This
  section defines the form of a declaration and what each reach
  names.

## The grant

A grant is exactly one JSON object of exactly one member. The name of
the member is the **kind**. The value of the member is the kind's
permission, in exactly one of the following shapes.

| Shape | Form | States |
|-------|------|--------|
| To make | an array of making actions: `["create"]` | the making actions held; nothing is judged but that the action is held |
| Over what exists | an object of exactly two members, `actions` and `within` | the actions held over records that exist, and how far they reach |
| Tagging | an object of exactly three members, `actions`, `within` and `tags` | the tagging actions held, how far they reach, and which tags they may touch |
| The one thing | an array of actions: `["get","list"]` | the actions held over a kind of which there is exactly one |

- **`actions`.** An array of strings, each an action of the kind and
  of the shape. In a tagging shape, each is exactly `tag` or exactly
  `untag`.
- **`within`.** How far the actions reach, as
  [The reach](#the-reach) states.
- **`tags`.** Which tags a tagging grant may put on or take off: the
  string `any`, or an array of strings, the tags themselves.
- **An object that is none of the shapes does not decode.** An action
  of one shape among the actions of another, a member that is
  missing, a member that is not of its shape, and a `within` that is
  not a reach of the kind, each make the object no grant.
- **One that does not decode.** An answer whose `permissions` holds
  an element that is not a grant is not the answer of
  [Registration](../01_Registration/#the-status), and the
  registration is refused.

## The kinds

| Kind | To make | Over what exists | Tagging | A list names by |
|------|---------|------------------|---------|-----------------|
| `agents` | `create` | `get`, `delete`, `edit`, `message`, `logs`, `list`, `download`, `upload`, `transfer`, `filetree`, `exec`, `connect`, `request` | yes | `agents` |
| `agents_templates` | `create` | `get`, `arguments`, `attach`, `delete`, `list` | yes | `ids` |
| `standalone_tools` | `create` | `get`, `edit`, `attach`, `detach`, `delete`, `list`, `download`, `upload`, `transfer`, `filetree`, `exec`, `frontend`, `api`, `connect`, `logs`, `request` | yes | `tools` |
| `standalone_tools_templates` | `create` | `get`, `arguments`, `delete`, `list` | yes | `ids` |
| `connected_standalone_tools` | `create` | `get`, `list`, `edit`, `delete`, `attach`, `detach`, `logs` | yes | `tools` |
| `dependency_tools` | none | `get`, `list`, `arguments`, `download`, `upload`, `transfer`, `filetree`, `exec`, `frontend`, `api`, `logs`, `request` | yes | `tools` |
| `providers` | `add` | `get`, `list`, `read`, `edit`, `delete`, `enable`, `disable` | yes | `identities` |
| `providers_daemons` | none | `list`, `listen`, `message` | no | `identities` |
| `daemons` | `add` | `get`, `list`, `edit`, `delete`, `relay` | yes | `ids` |
| `accounts` | `create` | `get`, `list`, `delete`, `edit`, `logs`, `disconnect`, `request` | yes | `identities` |
| `roles` | `create` | `get`, `list`, `delete`, `edit`, `grant` | yes | `names` |
| `volumes` | `create` | `get`, `list`, `delete`, `edit`, `stat`, `download`, `upload`, `transfer`, `mount`, `filetree`, `fuse_serve` | yes | `volumes` |
| `postgres_compartments` | none | `get`, `list`, `delete` | yes | `compartments` |
| `images` | none | `build`, `push`, `get`, `list`, `delete`, `publish`, `merge` | no | `identities` |
| `identities` | `login` | `get`, `list`, `login` | yes | `identities` |
| `postgres` | the one thing: `get`, `list` | | no | |
| `events` | the one thing: `list` | | no | |

- **Seventeen kinds.** No other name is a kind.
- **The shapes of a kind.** A kind has the making shape where the
  table states a making action, the tagging shape where the table
  states `yes`, and the shape over what exists where the table states
  actions over what exists. `postgres` and `events` have the shape of
  the one thing and no other.
- **Exactly as written.** Every name of a kind and of an action is
  compared byte for byte, in lowercase, with `_` between its words.

## The reach

The `within` of a grant is exactly one of the following, and never
two.

1. **All.** The string `any`: every record of the kind.
2. **Exactly these.** An object of exactly one member, the member the
   table of [The kinds](#the-kinds) names for the kind, whose value
   is an array that names records one by one. It reaches those
   records and no other, whatever their tags. A record that does not
   exist is reached by nothing. An empty array reaches nothing.
3. **By tags.** An object of the members `all_tags` and `any_tags`,
   each an array of strings and each absent when it is empty. It
   reaches every record that carries every tag of `all_tags` and at
   least one tag of `any_tags`. A member that is absent passes every
   record.
4. **A word of the kind.** One of the strings that
   [The words](#the-words) states, for a kind that has it.

- **Never a list and tags together.** An object that has the member
  of a list and a member of the tags does not decode.
- **A string that is no word does not decode.** A `within` that is a
  string is exactly `any` or exactly a word of its kind.
- **Judged at every request.** A reach is not fixed when it is
  declared. Whether a record is within it is decided at each request
  the program makes.

### How a record is listed

| The list names by | Each element is |
|-------------------|-----------------|
| `agents` | an object of exactly two members: `template`, a string, and `index`, an unsigned whole number |
| `tools`, of `standalone_tools` | an object of exactly two members: `template`, a string, and `index`, an unsigned whole number |
| `tools`, of `connected_standalone_tools` | an object of exactly three members: `daemon`, the id of the caller's record of another daemon; `tool`, the tool as that daemon names it; and `index`, an unsigned whole number |
| `tools`, of `dependency_tools` | an object of exactly two members: `template`, a string, and `owner`, as [Which record](../01_Registration/#which-record) states an owner |
| `ids`, of `agents_templates` and of `standalone_tools_templates` | a string: the id of a template |
| `ids`, of `daemons` | the id of the caller's record of another daemon |
| `names`, of `roles` | a string: the name of a role |
| `volumes` | an object of exactly two members: `provider`, an identity, and `name`, a string |
| `compartments` | a compartment of the caller's Postgres server, as the reference crate defines one |
| `identities` | an identity: an object of exactly two members, `issuer`, a string, and `subject`, a string |

- **A list is the arguments', never the image's.** A record is one
  daemon's: an id, an index or a name that means nothing on another.
  An image that is run by more than one caller therefore declares no
  list of its own choosing. A program whose arguments name records
  reads them from the `arguments` of its registration and declares a
  list of those.
- **What an image may declare as a constant.** The string `any`, the
  words of [The words](#the-words), and a reach by tags, name no
  record. An image may declare any of them without regard to its
  arguments.

## The words

Six kinds have one or more words besides `any`. A word names no
record. What it reaches is decided by which container holds the
grant.

| Word | Kinds that have it | Reaches |
|------|--------------------|---------|
| `attached` | `agents` | held by a tool's program: every agent attached to the tool. Held by an agent's program: nothing. |
| `attached` | `standalone_tools`, `connected_standalone_tools`, `dependency_tools` | held by an agent's program: every tool of that kind that the agent is served. Held by a tool's program: nothing. |
| `attached` | `agents_templates` | held by a tool's program: the template of every agent attached to the tool, and every agent template the tool is attached to. Held by an agent's program: nothing. |
| `attached` | `standalone_tools_templates` | held by an agent's program: the template of every standalone tool attached to the agent or to the agent's template. Held by a tool's program: nothing. |
| `self` | `agents` | held by an agent's program: that agent. Held by a tool's program: nothing. |
| `self` | `standalone_tools`, `dependency_tools` | held by the program of a tool of that kind: that tool. Held by any other program: nothing. |
| `never_active` | `agents` | every agent for which no container has ever been started. |

- **The agents attached to a tool.** For a tool a caller made by its
  own choice: every agent it is attached to directly, and every agent
  of every agent template it is attached to. For a dependency: every
  agent whose latest registration declares its template, which for a
  dependency whose image states the `scope` `instance` is the one
  agent it was deployed for.
- **The tools an agent is served.** The dependencies its latest
  registration declares, and the tools attached to it directly or to
  the agent template it was made from.
- **`attached` never includes the holder.** A container is not
  attached to itself. A program that is to reach what is attached to
  it and itself declares one grant for each.
- **Held only where it reaches something.** An action held within
  `attached` is held at all only while at least one record of the
  kind is attached to the holder.
- **A word is of both shapes.** A word is a reach of a grant over
  what exists and of a tagging grant alike.
- **No word over a template names the holder's own.** There is no
  `self` over `agents_templates` and none over
  `standalone_tools_templates`.

## An example

**Remark.** The array below is a declaration of two grants. It is not
normative. A tool's program that declares it may message the agents
attached to it, and may put the tag `at:hall` on them and take it
off.

```json
[
  { "agents": { "actions": ["message"], "within": "attached" } },
  { "agents": { "actions": ["tag", "untag"], "within": "attached", "tags": ["at:hall"] } }
]
```

The permissions are stated by `diverge-sdk-rs/src/shared/permission/mod.rs`:

```rust
{{ permission }}
```

A grant is defined by `diverge-sdk-rs/src/shared/permission/grant.rs`:

```rust
{{ grant }}
```

The three shapes of a kind are defined, for `agents`, by `diverge-sdk-rs/src/shared/permission/agents/permission.rs`:

```rust
{{ agents_permission }}
```

A reach is defined by `diverge-sdk-rs/src/shared/permission/reach.rs`:

```rust
{{ reach }}
```

A reach by tags is defined by `diverge-sdk-rs/src/shared/permission/tags.rs`:

```rust
{{ tags }}
```

The tagging actions are defined by `diverge-sdk-rs/src/shared/permission/tagging.rs`:

```rust
{{ tagging }}
```

The `tags` of a tagging grant is defined by `diverge-sdk-rs/src/shared/permission/within.rs`:

```rust
{{ within }}
```

The reach over `agents` is defined by `diverge-sdk-rs/src/shared/permission/agents/within.rs`:

```rust
{{ agents_within }}
```

The reach over `agents_templates` is defined by `diverge-sdk-rs/src/shared/permission/agents_templates/within.rs`:

```rust
{{ agents_templates_within }}
```

The reach over `standalone_tools` is defined by `diverge-sdk-rs/src/shared/permission/standalone_tools/within.rs`:

```rust
{{ standalone_tools_within }}
```

The reach over `standalone_tools_templates` is defined by `diverge-sdk-rs/src/shared/permission/standalone_tools_templates/within.rs`:

```rust
{{ standalone_tools_templates_within }}
```

The reach over `connected_standalone_tools` is defined by `diverge-sdk-rs/src/shared/permission/connected_standalone_tools/within.rs`:

```rust
{{ connected_standalone_tools_within }}
```

The reach over `dependency_tools` is defined by `diverge-sdk-rs/src/shared/permission/dependency_tools/within.rs`:

```rust
{{ dependency_tools_within }}
```
