# Every grant kind, every action

A grant is `{"<kind>": <permission>}`. The permission's shapes:

- **Make**: `["<make action>", …]`
- **Over**: `{"actions":["<over action>", …], "within": "any" | <filter>}`
- **Tagging**: `{"actions":["tag"|"untag", …], "within": "any" | <filter>, "tags": "any" | ["<tag>", …]}`
- **Attach** (`tools_templates` only): `{"actions":["attach"|"detach", …], "within": "any" | <tool template filter>, "agents": "any" | <agent filter>}`
- **The one thing** (`postgres`, `events`, `images`): `["<action>", …]`

An administrator (an identity in the daemon's `admins` setting) is allowed everything and needs no grant.
`diverge run info` needs no grant. Print the authoritative schema with
`diverge run roles create request-schema --jq '."$defs"'`.

Command names below are `diverge run …` leaves.

## `within`: all, specific records, or tags

**One grant reaches all, exactly the records it names, or by tags. Never two of them.**

| Reach | `within` | Reaches |
|---|---|---|
| All | `"any"` | every record of the kind |
| Specific records | the kind's naming member, e.g. `{"ids":[…]}`, `{"volumes":[…]}` | exactly those records |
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
| `postgres_compartments` | `compartments` | a compartment as the daemon answers it: `{"instance":{"agent":{…}}}`, `{"instance":{"tool":{"template":…,"owner":…}}}`, `{"template":{"kind":"agent"\|"tool","template":…}}` or `{"image":{"digest":…}}`, an agent in it by template and index |
| `daemons` | `ids` | the remote daemon's id |
| `identities` | `identities` | `{"issuer":…,"subject":…}` |
| `roles` | `names` | the role's name |
| `volumes` | `volumes` | `{"provider":{"issuer":…,"subject":…},"name":"<name>"}` |
| `providers`, `providers_daemons`, `images` | `identities` | the provider, `{"issuer":…,"subject":…}` |

- `template`, `index`, a daemon's id and a tool's `id` and `owner` are what each record's list item shows.
- A tool another daemon runs cannot be named in a `tools` list: its owner is the other daemon. Reach it by
  `"any"` or by `owners`.
- In a role's grant these also count as naming records, and so are never written with tags or with each other:
  `names` (agents, volumes) and `subjects` (identities). A name can be given
  to another record later; the members in the table cannot.
- An empty list reaches nothing.

## agents

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `agents create` |
| Over | `get` | `agents get` |
| Over | `list` | `agents list` (sends what the grant reaches) |
| Over | `edit` | `agents edit` of the agent's name, provider or mounts. **Not** needed for a patch that changes only the agent's `tools`: that is judged by an attach grant over `tools_templates` alone |
| Over | `delete` | `agents delete` |
| Over | `message` | `agents message` (a chat message and a structured decision alike) |
| Over | `logs` | `logs` with `of.type` = `agent` |
| Over | `download` | `agents download` |
| Over | `upload` | `agents upload`, and a transfer landing in the agent |
| Over | `transfer` | `agents transfer` (source side) |
| Over | `filetree` | `agents filetree` |
| Over | `exec` | `agents exec`, and `agents terminal` (a terminal is judged as `exec`) |
| Over | `usage` | `agents memory-usage` and `agents disk-usage` |
| Over | `connect` | `agents connect …`: MCP exchanges run as the agent, with its tools, logged as its calls. Opening the scope deploys the agent and holds its container up while the scope is open. It does not make the agent active, writes nothing to its log, and does not block its edit or delete |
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
| Over | `connect` | `tools connect …`: serving the tool's MCP exchanges to a client, **including another daemon whose agent lists this tool** |
| Over | `logs` | `logs` with `of.type` = `tool` |
| Over | `request` | being asked by `requests create`: a request reaches the tool (named by itself, by a tag, or through `"all"`) only where this grant reaches it |
| Tagging | `tag`, `untag` | `tools tag` / `untag` |

`within`: `tools` (exact), `ids` (of these templates), `owners`, `creators`, `modes`, `scopes`, `declared`, `listed`,
`agents`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`.

A tool another daemon runs, which an agent here lists, is a tool here too: `get`, `list` and `logs` reach it
(it carries no tags, so reach it by `"any"` or `owners`). None of the other actions does anything for it
here; its container is the other daemon's.

## tools_templates

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `tools templates create` (plus `mount` over each volume the template names) |
| Over | `get`, `list`, `delete` | the request of the same name |
| Over | `arguments` | a `get` or `list` whose body says `"arguments": true` being answered with the template's arguments; held beside `get` / `list`, never instead |
| Attach | `attach` | an `agents edit` that **adds** an entry to the agent's `tools` |
| Attach | `detach` | an `agents edit` that **removes** an entry from the agent's `tools` |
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
- **It is the whole permission.** No `edit` over the agent and no other grant over the template is asked for
  a change to `tools`. A patch that also changes the agent's name, provider or mounts needs `edit` over the
  agent for that part.
- Each entry of a patch is judged by itself: one refused is reported in `partly_edited` with reason
  `"forbidden"`, and the others are made.
- A replaced entry needs both `detach` (for the old value) and `attach` (for the new).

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

**Another daemon's tool** has no template on this daemon, so nothing here can test its tags, creator or
dates. An attach grant reaches it only where `within` is `"any"`, or is a filter that names its template's
id in `ids` **and nothing else**. Adding one also needs `relay` over the daemon's record:

```json
{"tools_templates":{"actions":["attach","detach"],"within":{"ids":["<tool template id>"]},"agents":"any"}}
{"daemons":{"actions":["relay"],"within":{"ids":["<daemon record id>"]}}}
```

## providers

`within` here is `"any"` or a **provider reach**: `{"identities":[{"issuer":…,"subject":…}],"all_tags":[…],"any_tags":[…]}`,
each member optional. A grant names providers by `identities`, or by tags (every one of `all_tags` and any one
of `any_tags`), and never both in one grant: that is refused. Write a grant for each. No other member decodes. The same reach is the `within` of
`providers_daemons` and of `images`.

| Shape | Action | Allows |
|---|---|---|
| Make | `add` | `providers add` |
| Over | `get`, `list` | `providers get` / `list` |
| Over | `edit` | `providers edit` |
| Over | `enable`, `disable` | `providers enable` / `disable` |
| Over | `delete` | `providers delete` |
| Over | `read` | `images read` (whether an image can be supplied, and its manifests, blobs, proof and DIVERGE.md): the daemon asks only the providers the grant reaches |
| Tagging | `tag`, `untag` | `providers tag` / `untag` |

## providers_daemons

What is done *through* providers to the daemons connected to them. Over shape only; `within` is `"any"` or
a provider reach (identities, tags, or both: see `providers` above).

| Action | Allows |
|---|---|
| `list` | `providers daemons list`: only routes through reached providers are listed |
| `listen` | `providers daemons listen`: only messages that came through reached providers |
| `message` | `providers daemons message`: sent through no provider the grant does not reach |

Examples: `{"providers_daemons":{"actions":["list","listen","message"],"within":"any"}}`,
`{"providers_daemons":{"actions":["list"],"within":{"identities":[{"issuer":"…","subject":"ronald.provider"}]}}}`.

## images

The daemon's Stores: the images it owns on each provider. Over shape only; `within` is `"any"` or a provider
reach (identities, tags, or both: see `providers` above). **A bare array, `{"images":["build"]}`, does not
decode.**

| Action | Allows |
|---|---|
| `build` | `images build` on a provider the grant reaches (plus `mount` over the context volume, where one is named) |
| `push` | `images push` to a provider the grant reaches. Its `source` needs no grant: `daemon` has the daemon find the image as itself, as it does for a run |
| `get` | `images get` of an image in the Store on a provider the grant reaches |
| `delete` | `images delete` of an image, or some of its platforms, in the Store on a provider the grant reaches |
| `merge` | `images merge` done on a provider the grant reaches. Where the images are brought from needs no grant |
| `publish` | `images publish` done on a provider the grant reaches: the one named, or one the daemon picks from those reached. Where the parts are brought from needs no grant |
| `list` | `images list`: only the Stores on reached providers are listed |

Every action is judged by the provider alone, never by the image's digest. The Store on a provider is the
daemon's: every account whose grant reaches the provider sees and adds to the same Store. `images read`, an
image's DIVERGE.md included, is not held here: it is judged by `read` over providers and `relay` over daemons.

Examples: `{"images":{"actions":["build","push","list"],"within":"any"}}`,
`{"images":{"actions":["build"],"within":{"all_tags":["build"]}}}`.

## daemons

Remote daemons' records.

| Shape | Action | Allows |
|---|---|---|
| Make | `add` | `daemons add` |
| Over | `get`, `list`, `edit`, `delete` | the request of the same name |
| Over | `relay` | **using** the remote daemon, whatever the use: any request whose `relay` starts with the record's ID; an `agents edit` that adds a tool on it to an agent's `tools` (beside the attach grant); naming it as `daemon` in a container's FUSE mount; `images read`, which asks only the remote daemons the grant reaches |
| Tagging | `tag`, `untag` | `daemons tag` / `untag` |

`relay` is the one permission to use a remote daemon. There is no `connect` or `read` over daemons: a role
that still lists either does not decode and must be edited to `relay`. What the remote daemon then allows
the account the record names is the remote's own to judge.

`within`: `ids`, `issuers`, `creators`, `connected`, `all_tags`, `any_tags`, `created_from`, `created_to`.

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

`within`: `identities`, `roles`, `connected`, `creators`, `all_tags`, `any_tags`, `created_from`,
`created_to`. An administrator is reached through `identities`, `connected` and its tags.
An administrator's command log is read like any account's (`of.type` = `account`, with `logs` over
accounts reaching it); the older `of.type` = `admin` form is read by administrators alone.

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

## volumes

| Shape | Action | Allows |
|---|---|---|
| Make | `create` | `volumes create` |
| Over | `get`, `list`, `edit`, `delete`, `stat` | the request of the same name |
| Over | `download`, `upload`, `transfer`, `filetree` | the file requests; `upload` also covers a transfer landing in the volume |
| Over | `mount` | naming the volume in a container's mounts at its create or edit (beside the container's grant) |
| Over | `fuse_serve` | `volumes fuse_serve`: having the volume served over FUSE to the caller. What **another daemon's account** needs here so that its containers can FUSE-mount the volume. `mount` does not imply it |
| Tagging | `tag`, `untag` | `volumes tag` / `untag` |

`within`: `volumes` (exact), `providers`, `names`, `modes`, `mounted`, `all_tags`, `any_tags`, `created_from`, `created_to`.
A grant reaches a volume or a container whole; it cannot narrow by path.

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

The identities signed in on the daemon's host.

| Shape | Action | Allows |
|---|---|---|
| Make | `login` | `identities login` of an identity not on the host yet |
| Over | `get` | `identities get` |
| Over | `list` | `identities list` |
| Over | `login` | `identities login` replacing an identity already on the host |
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
 {"providers_daemons":{"actions":["list"],"within":"any"}},
 {"daemons":{"actions":["get","list"],"within":"any"}},
 {"accounts":{"actions":["get","list"],"within":"any"}},
 {"roles":{"actions":["get","list"],"within":"any"}},
 {"volumes":{"actions":["get","list","stat"],"within":"any"}},
 {"postgres":["get","list"]},
 {"postgres_compartments":{"actions":["get","list"],"within":"any"}},
 {"events":["list"]},
 {"identities":{"actions":["list"],"within":"any"}}]}
```

## Grants a container's image declares

A container is not an account. A tool's container and an agent's container each hold the grants their
program declared at registration, declared again at every start, written in the same vocabulary; an agent
may declare any grant a tool may. For every kind, `within` is one of the three reaches above and nothing
else: `"any"`, the kind's naming member from the table (`{"ids":[…]}`, `{"volumes":[…]}`,
`{"identities":[…]}`, …), or tags. A declared grant has no narrowing members.

- An image never fixes a list of records: a record is one daemon's. A program whose **arguments** name
  records (the agents to message, the daemon to relay to, the volume to read) declares those, so the same
  image declares one list here and another there.

Four kinds have one word more, `"attached"`, in the `within` of an Over grant and of a tagging grant alike.
It reaches the records on the other side from the container that holds the grant, and nothing on its own
side. An agent **has** a tool when its image declares the tool's template or its record lists it:

| the requester | `"attached"` over `agents` | `"attached"` over `tools` |
|---|---|---|
| a tool | the agents that have it, declared or listed (for a tool an agent owns, that one agent) | nothing |
| an agent | nothing | the tools it has, declared or listed, another daemon's among them |

The two template kinds take the word too, and it reaches the templates of those same records:

| the requester | `"attached"` over `agents_templates` | `"attached"` over `tools_templates` |
|---|---|---|
| a tool | the agent template of every agent that has it | nothing |
| an agent | nothing | the tool template of every tool it has that this daemon runs |

- Another daemon's tool has no template here: `"attached"` over `tools_templates` does not reach it.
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
that may give one named template to the agents that have it. `"attached"` as the `within` reaches no tool
of another daemon.

None of these words is valid in a role's grant. A container may use every request its grants reach,
`frontend`, `api` and `tools connect` included. See `diverge-tools`, `diverge-agents` and `diverge-images`.
