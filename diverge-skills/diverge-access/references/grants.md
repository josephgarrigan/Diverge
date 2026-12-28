# Every grant kind, every action

A grant is `{"<kind>": <permission>}`. The permission's shapes:

- **Make**: `["<make action>", …]`
- **Over**: `{"actions":["<over action>", …], "within": "any" | <filter>}`
- **Tagging**: `{"actions":["tag"|"untag", …], "within": "any" | <filter>, "tags": "any" | ["<tag>", …]}`
- **Attach** (`tools_templates` only): `{"actions":["attach"|"detach", …], "within": "any" | <tool template filter>, "agents": "any" | <agent filter>}`
- **The one thing** (`postgres`, `events`, `images`): `["<action>", …]`

An administrator (an account the civilization's `admins` setting names) is allowed everything and needs no grant.
`diverge run info` needs no grant. Print the authoritative schema with
`diverge run roles create request-schema --jq '."$defs"'`.

Command names below are `diverge run …` leaves.

## `within`: all, specific records, or tags

**One grant reaches all, exactly the records it names, or by tags. Never two of them.**

| Reach | `within` | Reaches |
|---|---|---|
| All | `"any"` | every record of the kind |
| Specific records | the kind's naming member, e.g. `{"ids":[…]}`, `{"names":[…]}` | exactly those records |
| Tags | `{"all_tags":[…]}`, `{"any_tags":[…]}` or both | records carrying every one of `all_tags` and any one of `any_tags` |

- **Naming records and tags in one grant is refused**, and so is naming records by two different members. The
  role create or edit, or the tool's registration, fails to decode.
- **"These records, or anything tagged so" is two grants.** Grants only add: a request is allowed when any one
  grant allows it, and no grant takes away what another gives.
- In a role's grant the kind's other filter members narrow whichever reach it is, and all must hold. A tool's
  grant carries the reach and nothing else.

What names one exact record, per kind. The same in a role's grant and in a tool's:

| Kind | Member | One item |
|---|---|---|
| `accounts` | `identities` | `{"issuer":…,"subject":…}` |
| `agents` | `agents` | `{"template":"<agent template id>","index":<n>}` |
| `agents_templates` | `ids` | the template's id |
| `tools` | `tools` | `{"template":"<tool template id>","owner":<owner>}`; owner is `{"agent":{"template":…,"index":…}}` or `"template"` |
| `tools_templates` | `ids` | the template's id |
| `postgres_compartments` | `compartments` | a compartment as the civilization answers it: `{"instance":{"agent":{…}}}`, `{"instance":{"tool":{"template":…,"owner":…}}}`, `{"template":{"kind":"agent"\|"tool","template":…}}` or `{"image":{"digest":…}}`, an agent in it by template and index |
| `civilizations` | `ids` | the remote civilization's id |
| `identities` | `identities` | `{"issuer":…,"subject":…}` |
| `roles` | `names` | the role's name |
| `providers`, `images` | `identities` | the provider, `{"issuer":…,"subject":…}` |

- `template`, `index`, a civilization's id and a tool's `id` and `owner` are what each record's list item shows.
- In a role's grant these also count as naming records, and so are never written with tags or with each other:
  `names` (agents) and `subjects` (identities). A name can be given
  to another record later; the members in the table cannot.
- An empty list reaches nothing.

## agents

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `agents create` |
| Over | `get` | `agents get` |
| Over | `list` | `agents list` (sends what the grant reaches) |
| Over | `rename` | `agents rename` |
| Over | `delete` | `agents delete` |
| Over | `message` | `agents message` (a chat message and a structured decision alike) |
| Over | `logs` | `logs` with `of.type` = `agent` |
| Over | `download` | `agents download` |
| Over | `upload` | `agents upload`, and a transfer landing in the agent |
| Over | `transfer` | `agents transfer` (source side) |
| Over | `filetree` | `agents filetree` |
| Over | `exec` | `agents exec`, and `agents terminal` (a terminal is judged as `exec`) |
| Over | `usage` | `agents memory-usage` and `agents disk-usage` |
| Over | `connect` | `agents connect …`: MCP exchanges run as the agent, with its tools, logged as its calls. Opening the scope deploys the agent and holds its container up while the scope is open. It does not make the agent active, writes nothing to its log, and does not block its rename or delete |
| Over | `request` | being asked by `requests create`: a request reaches the agent (named by itself, by a tag, or through `"all"`) only where this grant reaches it |
| Tagging | `tag`, `untag` | `agents tag`, `agents untag` |

`within` members: `agents` (exact), `names`, `templates`, `creators`, `active` (`true`/`false`, or `"ever"`/`"never"`),
`deployed`, `tool_templates` (has a tool of any of these tool templates, declared or listed), `all_tags`, `any_tags`, `created_from`, `created_to`.

## agents_templates

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `agents templates create` |
| Over | `get`, `list`, `delete` | the `agents templates` request of the same name |
| Over | `arguments` | a `get` or `list` whose body says `"arguments": true` being answered with the template's arguments; held beside `get` / `list`, never instead |
| Tagging | `tag`, `untag` | `agents templates tag` / `untag` |

`within`: `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`.

## tools

No making shape: nothing makes a tool but an agent having it (its image declares the tool's template, or its
record lists it). There is no `create`, `edit` or `delete` action.

| Shape | Action | Allows |
|---|---|---|
| Over | `get`, `list` | `tools get` / `list` |
| Over | `arguments` | a `get` or `list` whose body says `"arguments": true` being answered with the template's arguments; held beside `get` / `list`, never instead |
| Over | `download`, `upload`, `transfer`, `filetree` | the file requests; `upload` also covers a transfer landing in the tool |
| Over | `exec` | `tools exec` and `terminal` |
| Over | `usage` | `tools memory-usage` and `disk-usage` |
| Over | `frontend` | `tools frontend` |
| Over | `api` | `tools api` |
| Over | `logs` | `logs` with `of.type` = `tool` |
| Over | `request` | being asked by `requests create`: a request reaches the tool (named by itself, by a tag, or through `"all"`) only where this grant reaches it |
| Tagging | `tag`, `untag` | `tools tag` / `untag` |

`within`: `tools` (exact), `ids` (of these templates), `owners`, `creators`, `modes`, `scopes`, `declared`, `listed`,
`agents`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`.

## tools_templates

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `tools templates create` |
| Over | `get`, `list`, `delete` | the request of the same name |
| Over | `arguments` | a `get` or `list` whose body says `"arguments": true` being answered with the template's arguments; held beside `get` / `list`, never instead |
| Attach | `attach` | `agents attach` |
| Attach | `detach` | `agents detach` |
| Tagging | `tag`, `untag` | `tools templates tag` / `untag` |

`within`: `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`.

### The attach grant

```json
{"tools_templates":{"actions":["attach","detach"],"within":<tool template filter>,"agents":<agent filter>}}
```

It is the grant for giving agents tools and taking them. It has **two reaches**: `within` over tool
templates (`"any"` or the `tools_templates` filter above) and `agents` over agents (`"any"` or the `agents`
filter above).

- **One grant must reach both.** A change is allowed only where one grant holds the action, reaches the
  tool's template and reaches the agent. Grants add up everywhere else, but never across this pair: one
  grant reaching the template and another reaching the agent allow nothing together.
- **It is the whole permission.** No grant over the agent itself and no other grant over the template is
  asked for.
- **A detach is judged whole.** `agents detach` takes a list of templates: one that no grant reaches makes
  the whole request `"forbidden"`, and nothing is taken.

One template on any agent:

```json
{"tools_templates":{"actions":["attach","detach"],"within":{"ids":["<tool template id>"]},"agents":"any"}}
```

Any template on one agent:

```json
{"tools_templates":{"actions":["attach","detach"],"within":"any","agents":{"names":["echo"]}}}
{"tools_templates":{"actions":["attach","detach"],"within":"any","agents":{"agents":[{"template":"<agent template id>","index":1}]}}}
```

Tag to tag (any template tagged `approved`, on any agent tagged `crew`):

```json
{"tools_templates":{"actions":["attach","detach"],"within":{"all_tags":["approved"]},"agents":{"all_tags":["crew"]}}}
```

## providers

`within` here is `"any"` or a **provider reach**: `{"identities":[{"issuer":…,"subject":…}],"all_tags":[…],"any_tags":[…]}`,
each member optional. A grant names providers by `identities`, or by tags (every one of `all_tags` and any one
of `any_tags`), and never both in one grant: that is refused. Write a grant for each. No other member decodes. The same reach is the `within` of
`images`.

| Shape | Action | Allows |
|---|---|---|
| Make | `add` | `providers add` |
| Over | `get`, `list` | `providers get` / `list` |
| Over | `edit` | `providers edit` |
| Over | `enable`, `disable` | `providers enable` / `disable` |
| Over | `delete` | `providers delete` |
| Over | `read` | `images read` (whether an image can be supplied, and its manifests, blobs, proof and DIVERGE.md): the civilization asks only the providers the grant reaches |
| Tagging | `tag`, `untag` | `providers tag` / `untag` |

## images

The civilization's Stores: the images it owns on each provider. Over shape only; `within` is `"any"` or a provider
reach (identities, tags, or both: see `providers` above). **A bare array, `{"images":["push"]}`, does not
decode.**

| Action | Allows |
|---|---|
| `push` | `images push` to a provider the grant reaches. Its `source` needs no grant: `civilization` has the civilization find the image as itself, as it does for a run |
| `get` | `images get` of an image in the Store on a provider the grant reaches |
| `delete` | `images delete` of an image, or some of its platforms, in the Store on a provider the grant reaches |
| `merge` | `images merge` done on a provider the grant reaches. Where the images are brought from needs no grant |
| `publish` | `images publish` done on a provider the grant reaches: the one named, or one the civilization picks from those reached. Where the parts are brought from needs no grant |
| `list` | `images list`: only the Stores on reached providers are listed |

Every action is judged by the provider alone, never by the image's digest. The Store on a provider is the
civilization's: every account whose grant reaches the provider sees and adds to the same Store. `images read`, an
image's DIVERGE.md included, is not held here: it is judged by `read` over providers and `relay` over civilizations.

Examples: `{"images":{"actions":["push","list"],"within":"any"}}`,
`{"images":{"actions":["push"],"within":{"all_tags":["release"]}}}`.

## civilizations

Remote civilizations' records.

| Shape | Action | Allows |
|---|---|---|
| Make | `add` | `civilizations add` |
| Over | `get`, `list`, `edit`, `delete` | the request of the same name |
| Over | `relay` | **using** the remote civilization, whatever the use: any request whose `relay` starts with the record's ID; `images read`, which asks only the remote civilizations the grant reaches |
| Tagging | `tag`, `untag` | `civilizations tag` / `untag` |

`relay` is the one permission to use a remote civilization. There is no `connect` or `read` over civilizations: a role
that lists either does not decode. What the remote civilization then allows
the account the record names is the remote's own to judge.

`within`: `ids`, `issuers`, `creators`, `connected`, `all_tags`, `any_tags`, `created_from`, `created_to`.
`connected` is whether this civilization has a connection open to the remote now. It keeps connections open
whether or not anything uses them, so `connected` reads "reached now", never "in use".

## accounts

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `accounts create` (plus `grant` over each role named) |
| Over | `get`, `list`, `delete` | the request of the same name |
| Over | `edit` | `accounts edit` (plus, when the roles change, `grant` over every role in the resulting list) |
| Over | `logs` | `logs` with `of.type` = `account`: the account's command log |
| Over | `disconnect` | `accounts disconnect` |
| Over | `request` | being asked by `requests create`: a request reaches the record (named by itself, by a tag, or through `"all"`) only where this grant reaches it |
| Tagging | `tag`, `untag` | `accounts tag` / `untag` |

`within`: `identities`, `self`, `roles`, `connected`, `creators`, `all_tags`, `any_tags`, `created_from`,
`created_to`. `{"self":true}` reaches the account that holds the grant, for every action above: one role
can give each of its holders `{"accounts":{"actions":["get","logs","disconnect"],"within":{"self":true}}}`
over itself alone. It counts as naming records, so it never stands beside tags or `identities`. An
administrator is an account, reached and its command log read as any other's.

## roles

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `roles create` |
| Over | `get`, `list`, `edit`, `delete` | the request of the same name |
| Over | `grant` | naming the role in an account's `roles` at `accounts create` / `accounts edit` |
| Tagging | `tag`, `untag` | `roles tag` / `untag` |

`within`: `names`, `accounts`, `creators`, `all_tags`, `any_tags`, `created_from`, `created_to`.

Note the escalation paths: `edit` over a role lets the holder rewrite the grants of a role it may itself
hold; `create` over roles plus `grant` within `"any"` plus `edit` over accounts is full control. Scope
`grant` and `edit` with `within`.

## postgres, events (bare arrays)

| Kind | Actions | Allows |
|---|---|---|
| `postgres` | `get`, `list` | `postgres get` (which database, no password), `postgres list` (container connections) |
| `events` | `list` | `events list` |

Examples: `{"postgres":["get","list"]}`, `{"events":["list"]}`.

## postgres_compartments

No making shape: `create` and `connect` are over actions, like the rest. A compartment is made by the first
connection opened to it, a container's or a `connect`'s, or early by a `create`.

| Shape | Action | Allows |
|---|---|---|
| Over | `get`, `list` | `postgres compartments get` / `list` |
| Over | `delete` | `postgres compartments delete`. Only an `image` compartment is ever deleted this way: an `instance` compartment goes with its agent or its tool, and a `template` compartment with its template |
| Over | `create` | `postgres compartments create`: making one before any connection has. A compartment not made yet has no tags, so `within` by tag reaches none |
| Over | `connect` | `postgres compartments connect`: a Postgres connection into one, every statement its owner may run over everything it holds |
| Tagging | `tag`, `untag` | `postgres compartments tag` / `untag` |

`within`: `compartments` (exact), `scopes`, `kinds`, `templates`, `images`, `deletable`, `all_tags`,
`any_tags`, `created_from`, `created_to`.

Example: `{"postgres_compartments":{"actions":["get","list"],"within":"any"}}`.

## identities

The identities the civilization is signed in with, in its database or on its host.

| Shape | Action | Allows |
|---|---|---|
| Make | `login` | `identities login` of an identity the civilization does not have yet |
| Over | `get` | `identities get` |
| Over | `list` | `identities list` |
| Over | `login` | `identities login` of an identity the civilization already has |
| Over | `delete` | `identities delete` |
| Tagging | `tag`, `untag` | `identities tag` / `untag` |

`within`: `identities` (exact), `issuers`, `subjects`, `all_tags`, `any_tags`.

## A read-only "observer" role

```json
{"name":"observer","grants":[
 {"agents":{"actions":["get","list","logs"],"within":"any"}},
 {"agents_templates":{"actions":["get","list"],"within":"any"}},
 {"tools":{"actions":["get","list","logs"],"within":"any"}},
 {"tools_templates":{"actions":["get","list"],"within":"any"}},
 {"providers":{"actions":["get","list","read"],"within":"any"}},
 {"civilizations":{"actions":["get","list"],"within":"any"}},
 {"accounts":{"actions":["get","list"],"within":"any"}},
 {"roles":{"actions":["get","list"],"within":"any"}},
 {"postgres":["get","list"]},
 {"postgres_compartments":{"actions":["get","list"],"within":"any"}},
 {"events":["list"]},
 {"identities":{"actions":["list"],"within":"any"}}]}
```

## Grants a container's image declares

A container is not an account. A tool's container and an agent's container each hold the grants their
program declared at registration, declared again at every start, written in the same vocabulary; an agent
may declare any grant a tool may. For every kind, `within` is one of the three reaches above and nothing
else: `"any"`, the kind's naming member from the table (`{"ids":[…]}`, `{"tools":[…]}`,
`{"identities":[…]}`, …), or tags. A declared grant has no narrowing members.

- An image never fixes a list of records: a record is one civilization's. A program whose **arguments** name
  records (the agents to message, the civilization to relay to) declares those, so the same
  image declares one list here and another there.

Four kinds have one word more, `"attached"`, in the `within` of an Over grant and of a tagging grant alike.
It reaches the records on the other side from the container that holds the grant, and nothing on its own
side. An agent **has** a tool when its image declares the tool's template or its record lists it:

| the requester | `"attached"` over `agents` | `"attached"` over `tools` |
|---|---|---|
| a tool | the agents that have it, declared or listed (for a tool an agent owns, that one agent) | nothing |
| an agent | nothing | the tools it has, declared or listed |

The two template kinds take the word too, and it reaches the templates of those same records:

| the requester | `"attached"` over `agents_templates` | `"attached"` over `tools_templates` |
|---|---|---|
| a tool | the agent template of every agent that has it | nothing |
| an agent | nothing | the tool template of every tool it has |

- There is no `"self"` over templates: a container's own template is not attached to it.
- It is judged at every request, whether or not what it reaches is running.
- An action held only within `"attached"` is held at all only while something of that kind is attached: a
  tool no agent has that lists agents on such a grant alone is answered `"forbidden"`.
- Over agents alone there is one word besides, `"never_active"`: agents that have never run.
- A tagging grant within `"attached"` still names the tags it may touch. A tool that tags only its own
  agents, and only with two tags:
  `{"agents":{"actions":["tag","untag"],"within":"attached","tags":["at:hall","at:lab"]}}`.

Two kinds have a third word, `"self"`: the container's own record. An agent's container holding a grant
over `agents` within `"self"` reaches that agent; a tool's over `tools`, that tool. Held by any other
container it reaches nothing. It is separate from `"attached"`, which never includes the container itself.
Like `"attached"`, it works in Over grants and in tagging grants. A tool that may read its own record, for
instance to learn its public URL: `{"tools":{"actions":["get"],"within":"self"}}`.

**The attach grant, declared by a container.** A container's image may declare the attach grant too. Its
`within` takes what `tools_templates` takes here (`"any"`, `"attached"`, `{"ids":[…]}`, tags) and its
`agents` takes what `agents` takes here (`"any"`, `"attached"`, `"self"`, `"never_active"`,
`{"agents":[…]}`, tags), with the same rule: one grant must reach both.

```json
{"tools_templates":{"actions":["attach","detach"],"within":"any","agents":"self"}}
{"tools_templates":{"actions":["attach"],"within":{"ids":["<tool template id>"]},"agents":"attached"}}
```

The first is an agent that may give itself any tool and take any tool from itself. The second is a tool
that may give one named template to the agents that have it.

None of these words is valid in a role's grant. A container may use every request its grants reach,
`frontend` and `api` included. See `diverge-tools`, `diverge-agents` and `diverge-images`.
