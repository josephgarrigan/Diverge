---
summary: 'The payload of the channel request the server sends: the tag byte 15 and the ask, the run’s id and the permissions as JSON, with no dependencies.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/registration/request/request.rs
  grant: diverge-sdk-rs/src/shared/permission/grant.rs
  reach: diverge-sdk-rs/src/shared/permission/reach.rs
  permission_within: diverge-sdk-rs/src/shared/permission/within.rs
  agents_within: diverge-sdk-rs/src/shared/permission/agents/within.rs
  tools_within: diverge-sdk-rs/src/shared/permission/tools/within.rs
  tools_key: diverge-sdk-rs/src/shared/permission/tools/key.rs
  tools_templates_permission: diverge-sdk-rs/src/shared/permission/tools_templates/permission.rs
  key: diverge-sdk-rs/src/shared/permission/agents/key.rs
  tags: diverge-sdk-rs/src/shared/permission/tags.rs
---

```text
[15][request JSON …]
```

- **`id`.** A string: the id of the run the container is registered
  for, as the server minted it and as the response carries it after
  the channel has ended. The server has
  entered the container among those it runs when it sends this, so a
  [containers.fuse_serve](../../../../03_containers.fuse_serve/) naming the id is
  answered while the channel is open.
- **`dependencies`.** Absent. A tool container declares no
  dependencies, and the server carries none on a tools-run scope.
- **`permissions`.** An array of grants, in the order the program
  declared them; absent when empty. Each grant is an object of
  exactly one member named for a kind, whose value is a bare array of
  making actions, an object of `actions` and `within`, an object
  of `actions`, `within` and `tags`, or, for the kind
  `tools_templates` alone, an object of `actions`, `within` and
  `agents`, whose actions are `attach` and `detach`, whose `within`
  is a `within` over tool templates and whose `agents` is a `within`
  over agents. A `within` is exactly one of
  three forms. The first form is the string `any`, which reaches
  every record of the kind. The second form is an object of exactly
  one member, the kind's list, an array that names records one by
  one; it reaches exactly the records listed and no other, whatever
  their tags, and an empty list reaches nothing. The third form is an
  object of `all_tags` and `any_tags`, which reaches the records
  whose tags pass both. No `within` carries a list and tags together:
  an object that has a list's member and a tags member does not
  decode. The list's member is `identities` for accounts, for
  identities, for providers, for the daemons through providers and
  for images; `ids` for agent templates, for tool templates and for
  remote daemons; `agents` for agents; `tools` for tools; `names` for
  roles; `compartments` for the
  Postgres compartments; and `volumes` for volumes. An agent is
  listed as an object of exactly two members, `template`, a string,
  and `index`, an unsigned integer: the agent of that index among
  the agents made from that template. A tool is listed as an object
  of exactly two members, `template`, a string, the id of its tool
  template, and `owner`, exactly the string `template` or an object
  of exactly one member, `agent`, an agent as a list states one.
  Over agents, over agent
  templates, over tools and over tool templates,
  a `within` may also be the string `attached`, in an object of
  `actions` and `within` and in an object of `actions`, `within` and
  `tags` alike. Over agents and over tools, it may also be the
  string `self`, in either
  object. Over agents alone, it may also be the string
  `never_active`, in either object. The kinds are `agents`,
  `agents_templates`, `tools`, `tools_templates`, `providers`,
  `providers_daemons`, `daemons`, `accounts`, `roles`, `volumes`,
  `postgres`, `postgres_compartments`, `events`, `images` and
  `identities`, and no other name is a kind. The server relays the array as the
  proxy sent it and reads none of it.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/registration/request/request.rs`:

```rust
{{ request }}
```

and by `diverge-sdk-rs/src/shared/permission/grant.rs`:

```rust
{{ grant }}
```

and by `diverge-sdk-rs/src/shared/permission/reach.rs`:

```rust
{{ reach }}
```

and, for the tags a tagging grant may touch, by
`diverge-sdk-rs/src/shared/permission/within.rs`:

```rust
{{ permission_within }}
```

and, for the grant over agents, by
`diverge-sdk-rs/src/shared/permission/agents/within.rs`:

```rust
{{ agents_within }}
```

and, for the grant over tools, by
`diverge-sdk-rs/src/shared/permission/tools/within.rs`:

```rust
{{ tools_within }}
```

and by `diverge-sdk-rs/src/shared/permission/tools/key.rs`:

```rust
{{ tools_key }}
```

and, for the grant over tool templates, by
`diverge-sdk-rs/src/shared/permission/tools_templates/permission.rs`:

```rust
{{ tools_templates_permission }}
```

and by `diverge-sdk-rs/src/shared/permission/agents/key.rs`:

```rust
{{ key }}
```

and by `diverge-sdk-rs/src/shared/permission/tags.rs`:

```rust
{{ tags }}
```
