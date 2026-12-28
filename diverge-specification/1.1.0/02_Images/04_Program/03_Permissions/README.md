---
summary: 'A program declares, in the answer to its registration, zero or more grants: each exactly one JSON object of exactly one member, named for one of fourteen kinds, whose value states the actions held and how far they reach; the grants are every permission the program holds over the civilization for the life of its container.'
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
  tools_within: diverge-sdk-rs/src/shared/permission/tools/within.rs
  tools_key: diverge-sdk-rs/src/shared/permission/tools/key.rs
  tools_templates_within: diverge-sdk-rs/src/shared/permission/tools_templates/within.rs
  tools_templates_permission: diverge-sdk-rs/src/shared/permission/tools_templates/permission.rs
  tools_templates_attach: diverge-sdk-rs/src/shared/permission/tools_templates/attach.rs
---

A **permission** is what a program may ask of the civilization. A program
declares its permissions as an array of **grants**, in the member
`permissions` of the answer to its
[registration](../01_Registration/#the-answer). This section states
what a declaration is, the form of a grant, the fourteen kinds, how
far a grant reaches, the words a reach may be, and the grant that
gives an agent a tool.

## The declaration

- **Either type.** The program of an agent container and the program
  of a tool container each declare permissions, in the same form.
- **The whole of it.** The grants a program declares are every
  permission the program holds over the civilization for the life of its
  container. The program holds no permission it did not declare.
- **None declared, none held.** A program that declares no grant
  holds no permission. Every request of the civilization that a permission
  judges is refused to that program.
- **Requests that no permission judges.** A request of the civilization
  that no permission judges is served to a program whatever the
  program declared. Which requests those are is defined by the
  `civilization` module of the reference crate.
- **Grants only add.** No grant takes from another. A program that is
  to reach two sets of records declares one grant for each.
- **Fixed at the registration.** A declaration is made once for a
  container, and nothing the program sends afterwards changes it.
- **Relayed unread.** The proxy and the provider's server carry the
  array to the caller as the program wrote it, and read none of it.
- **What an action permits is not defined here.** Which request of
  the civilization each action permits is defined by the `civilization` module of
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
| Attaching | an object of exactly three members, `actions`, `within` and `agents` | the attaching actions held, the tool templates they reach, and the agents they reach |
| The one thing | an array of actions: `["get","list"]` | the actions held over a kind of which there is exactly one |

- **`actions`.** An array of strings, each an action of the kind and
  of the shape. In a tagging shape, each is exactly `tag` or exactly
  `untag`. In an attaching shape, each is exactly `attach` or exactly
  `detach`.
- **`within`.** How far the actions reach, as
  [The reach](#the-reach) states.
- **`agents`.** The agents an attaching grant reaches, as
  [The attaching grant](#the-attaching-grant) states.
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
| `agents` | `create` | `get`, `delete`, `edit`, `message`, `logs`, `list`, `download`, `upload`, `transfer`, `filetree`, `exec`, `connect`, `request`, `usage` | yes | `agents` |
| `agents_templates` | `create` | `get`, `arguments`, `delete`, `list` | yes | `ids` |
| `tools` | none | `get`, `list`, `arguments`, `download`, `upload`, `transfer`, `filetree`, `exec`, `frontend`, `api`, `connect`, `logs`, `request`, `usage` | yes | `tools` |
| `tools_templates` | `create` | `get`, `arguments`, `delete`, `list` | yes | `ids` |
| `providers` | `add` | `get`, `list`, `read`, `edit`, `delete`, `enable`, `disable` | yes | `identities` |
| `civilizations` | `add` | `get`, `list`, `edit`, `delete`, `relay` | yes | `ids` |
| `accounts` | `create` | `get`, `list`, `delete`, `edit`, `logs`, `disconnect`, `request` | yes | `identities` |
| `roles` | `create` | `get`, `list`, `delete`, `edit`, `grant` | yes | `names` |
| `volumes` | `create` | `get`, `list`, `delete`, `edit`, `stat`, `download`, `upload`, `transfer`, `mount`, `filetree`, `fuse_serve` | yes | `volumes` |
| `postgres_compartments` | none | `get`, `list`, `delete`, `create`, `connect` | yes | `compartments` |
| `images` | none | `build`, `push`, `get`, `list`, `delete`, `publish`, `merge` | no | `identities` |
| `identities` | `login` | `get`, `list`, `login` | yes | `identities` |
| `postgres` | the one thing: `get`, `list` | | no | |
| `events` | the one thing: `list` | | no | |

- **Fourteen kinds.** No other name is a kind, and an object whose
  one member bears another name is no grant.
- **The shapes of a kind.** A kind has the making shape where the
  table states a making action, the tagging shape where the table
  states `yes`, and the shape over what exists where the table states
  actions over what exists. `postgres` and `events` have the shape of
  the one thing and no other. `tools_templates` has the attaching
  shape besides, and no other kind has it.
- **Nothing makes a tool.** `tools` has no making shape. A tool is
  made by an agent declaring its template or by the record of an
  agent listing it, as
  [Dependencies](../02_Dependencies/#what-a-registration-does)
  states, and no grant over `tools` allows or refuses that.
- **No `attach` over `agents_templates`.** The string `attach` is not
  an action over `agents_templates`. No tool is attached to an agent
  template.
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
| `tools` | an object of exactly two members: `template`, a string, the id of a tool template, and `owner`, which is exactly the string `template` or an object of exactly one member, `agent`, an agent as a list of `agents` names one |
| `ids`, of `agents_templates` and of `tools_templates` | a string: the id of a template |
| `ids`, of `civilizations` | the id of the caller's record of another civilization |
| `names`, of `roles` | a string: the name of a role |
| `volumes` | an object of exactly two members: `provider`, an identity, and `name`, a string |
| `compartments` | a compartment of the caller's Postgres server, as the reference crate defines one |
| `identities` | an identity: an object of exactly two members, `issuer`, a string, and `subject`, a string |

- **A listed owner names no agent by name.** The `agent` of a listed
  `owner` has exactly the members `template` and `index`. An object
  that has the member `name` besides does not decode. A tool that
  another civilization runs is not listed: no form of a listed `owner`
  names another civilization.
- **A list is the arguments', never the image's.** A record is one
  civilization's: an id, an index or a name that means nothing on another.
  An image that is run by more than one caller therefore declares no
  list of its own choosing. A program whose arguments name records
  reads them from the `arguments` of its registration and declares a
  list of those.
- **What an image may declare as a constant.** The string `any`, the
  words of [The words](#the-words), and a reach by tags, name no
  record. An image may declare any of them without regard to its
  arguments.

## The words

Four kinds have one or more words besides `any`. A word names no
record. What it reaches is decided by which container holds the
grant.

| Word | Kinds that have it | Reaches |
|------|--------------------|---------|
| `attached` | `agents` | held by a tool's program: every agent that has the tool. Held by an agent's program: nothing. |
| `attached` | `tools` | held by an agent's program: every tool that the agent has. Held by a tool's program: nothing. |
| `attached` | `agents_templates` | held by a tool's program: the template of every agent that has the tool. Held by an agent's program: nothing. |
| `attached` | `tools_templates` | held by an agent's program: the template of every tool that the agent has and that the caller itself runs. Held by a tool's program: nothing. |
| `self` | `agents` | held by an agent's program: that agent. Held by a tool's program: nothing. |
| `self` | `tools` | held by a tool's program: that tool. Held by an agent's program: nothing. |
| `never_active` | `agents` | every agent for which no container has ever been started. |

- **The agents that have a tool.** Every agent whose latest
  registration declares the tool's template under the tool's owner,
  and every agent whose record lists it, as
  [Dependencies](../02_Dependencies/#what-a-registration-does) states
  the two. For a tool whose image states the `scope` `instance`, that
  is the one agent that owns the tool.
- **The tools an agent has.** Every tool the agent declares and every
  tool its record lists. A tool that another civilization runs and that the
  agent's record lists is among them.
- **Another civilization's tool has no template with the caller.** Over
  `tools_templates`, `attached` reaches the template of no tool that
  another civilization runs.
- **`attached` never includes the holder.** A container is not
  attached to itself. A program that is to reach what is attached to
  it and itself declares one grant for each.
- **Held only where it reaches something.** An action held within
  `attached` is held at all only while at least one record of the
  kind is attached to the holder.
- **A word is of both shapes.** A word is a reach of a grant over
  what exists and of a tagging grant alike.
- **No word over a template names the holder's own.** There is no
  `self` over `agents_templates` and none over `tools_templates`.

## The attaching grant

An **attaching grant** is a grant of the kind `tools_templates` in
the attaching shape: exactly
`{"tools_templates":{"actions":[…],"within":…,"agents":…}}`. It
states who may change which tools the record of an agent lists.

- **The actions.** `attach` allows the record of an agent to come to
  list a tool template. `detach` allows the record of an agent to
  list a tool template no more. Neither names a request of its own.
- **Two reaches.** `within` states the tool templates the grant
  reaches. It is a reach of the kind `tools_templates`: the string
  `any`, the word `attached`, an object of the one member `ids`, or a
  reach by tags. `agents` states the agents the grant reaches. It is
  a reach of the kind `agents`: the string `any`, the word
  `attached`, the word `self`, the word `never_active`, an object of
  the one member `agents`, or a reach by tags.
- **One grant carries both reaches.** An attaching grant allows a
  change only where that one grant holds the action, reaches the
  template and reaches the agent. A grant that reaches the template
  and another grant that reaches the agent allow nothing together.
- **The whole of the permission.** An attaching grant that allows a
  change is the whole of what the change takes. No `edit` over the
  agent is consulted for it, and no other grant over the template.
- **The words, in an attaching grant.** `attached` as the `within`
  reaches what `attached` over `tools_templates` reaches. `attached`
  as the `agents` reaches what `attached` over `agents` reaches.
  `self` as the `agents` reaches what `self` over `agents` reaches.
- **Another civilization's tool.** A tool that another civilization runs has no
  template with the caller. An attaching grant reaches it where its
  `within` is the string `any`, or is an object of the one member
  `ids` whose array holds the id of the tool's template. A reach by
  tags and the word `attached` reach no such tool. Listing such a
  tool takes, besides, the action `relay` of the kind `civilizations` over
  the caller's record of that civilization.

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

The reach over `tools` is defined by `diverge-sdk-rs/src/shared/permission/tools/within.rs`:

```rust
{{ tools_within }}
```

A listed tool is defined by `diverge-sdk-rs/src/shared/permission/tools/key.rs`:

```rust
{{ tools_key }}
```

The reach over `tools_templates` is defined by `diverge-sdk-rs/src/shared/permission/tools_templates/within.rs`:

```rust
{{ tools_templates_within }}
```

The shapes of `tools_templates`, the attaching shape among them, are defined by `diverge-sdk-rs/src/shared/permission/tools_templates/permission.rs`:

```rust
{{ tools_templates_permission }}
```

The attaching actions are defined by `diverge-sdk-rs/src/shared/permission/tools_templates/attach.rs`:

```rust
{{ tools_templates_attach }}
```
