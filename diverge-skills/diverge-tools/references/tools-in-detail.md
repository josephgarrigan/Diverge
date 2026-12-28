# Tools in detail

A tool is one **tool template** under one **owner**. Nothing on the civilization's wire creates, edits or deletes
a tool: an agent comes to have it, and the tool exists for as long as something has it.

## The tool template

One object. You make it with `diverge run tools templates create`, or an agent's image declares it when its
container registers; either way it is the same template with the same id. Which templates an agent image
declares is its own, written into its program or taken from its arguments. Check the agent image's
`DIVERGE.md` (`diverge run images read --info`, `diverge-images`).

```json
{
  "image": {"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "<namespace>/<image>"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

```json
{
  "image": {"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "diverge/messenger"}]},
  "extra_memory": 134217728,
  "extra_disk": 0,
  "arguments": {}
}
```

The first is an image whose `DIVERGE.md` says `"mode":"lazy","scope":"instance"`. The second is the `diverge/messenger` image, whose document says `"mode":"lazy","scope":"template"`:
with `"extra_memory":134217728` its container's memory limit is the sum of the image's `memory` and
134217728 bytes.

| member | meaning |
|---|---|
| `image` | digest and references, as in any template. References are not in the id. The image must ship a valid `DIVERGE.md` that the civilization can read, and that document's `type` must be `tool`; otherwise a registration that declares it fails (the agent does not start), and an `agents attach` of it fails. `tools templates create` does not read the image. |
| `extra_memory`, `extra_disk` | bytes, required: what the container gets beyond the `memory` and `disk` its image's document says it needs. The limit is the sum. `0` is what the image needs and no more. |
| `arguments` | handed to the tool's program verbatim; the tool image's `DIVERGE.md` gives the schema. A credential the tool needs is a member of them. |
| `expose` | optional: `[{"door":"frontend"\|"api","provider"?:{…},"path"?:"…"}]`, public URLs for the tool's frontend or API (see `expose` in the main file). Open while the tool exists; the tool's list item shows them under `exposures`. Allowed for any mode and scope, but `path` only where the image's `scope` is `template`. |

There is no `type`, no name and no description, and there is no `mode` and no `scope`: the tool image's own
`DIVERGE.md` states those two (`"mode"`: `"lazy"`, or `"eager"`, held up as well while any agent has the
tool; `"scope"`: `"instance"` or `"template"`, whose the tool is
and so how far its container is shared).
Read them with `diverge run images read --info`. The **id** is the lowercase hex SHA-256 of the template's
canonical JSON: compact, keys sorted at every depth, absent members omitted, image references dropped,
every exposure included. Declaring the same template twice in one registration is
refused.

**No member says where a tool runs.** The civilization chooses a provider at each start. An `expose` entry's `provider`
says only who serves that URL.

## Mode, scope, owner

| the tool image says | one tool per | `owner` in references and list items | container deployed |
|---|---|---|---|
| `lazy` + `instance` | agent | `{"agent":{"template":…,"index":…}}` | when the agent's container starts, or by the first thing that uses it |
| `lazy` + `template` | tool template | `"template"` | when an agent that has it starts, or by the first thing that uses it; one container for every agent that has it |
| `eager` + `instance` | agent | `{"agent":{…}}` | when that agent comes to have it; held while it does |
| `eager` + `template` | tool template | `"template"` | when the first agent comes to have it; held while any does |

What a tool keeps in Postgres does not follow its scope. Its program dials the port of a database, as every
container does (see `postgres` in `diverge-storage`):

| database | shared by | removed |
|---|---|---|
| `instance` | that one agent's tool of this tool template. A tool whose owner is `"template"` has none: the connection is refused | with the tool: when nothing has it any more, or when its agent is deleted |
| `template` | every tool of this tool template, under whatever owner | only with the tool template (`tools templates delete`). No compartments delete removes it |
| `image` | every tool of the same image digest | by `postgres compartments delete`, only while no tool template of that image exists |

- An agent **has** a tool when its **last** registration declared the template, or its record lists it, or
  both. A registration with the declaration makes the agent declare it; a registration without it makes the
  agent declare it no more. The agent's container stopping changes nothing: an eager tool stays up between
  its agents' runs.
- Every tool is undeployed `idle_seconds` after nothing holds it, by the one list of holds in the skill's
  `SKILL.md`. An agent merely having it holds an eager tool and no other. An eager tool whose container
  ends is started again while any agent has it, and at every civilization start while an agent has it.
- An `instance` tool can go down while its agent's container is up and idle; the next message for
  the agent brings it back before it is delivered.
- In a request you may name an agent owner either way (`{"agent":{"name":"echo"}}` works); answers always use
  the template-and-index form.
- The same template under the same owner is the same tool: a second agent that comes to have a
  `scope: "template"` tool joins it.

## The list item

`diverge run tools list '{"arguments":false}'` prints `{"added":<item>}` per tool then `"listed"`;
`tools get` prints `{"found":<item>}`. Both bodies must state `arguments`, `true` or `false`; a body without
it is refused. `true` needs the `arguments` grant over `tools` beside `get` / `list`: a `get` without it
answers `"forbidden"`, and a `list` answers `"forbidden"` unless the grant reaches every tool it would show.

| member | meaning |
|---|---|
| `id` | the tool template's id |
| `owner` | as above |
| `mode`, `scope` | what the tool image's document says: `"lazy"` or `"eager"`, and `"instance"` or `"template"`. Members of the item itself, not of its `template` |
| `created`, `creator` | when the tool was made, and who made it: the agent whose registration first declared the template under this owner, or whoever's attach first listed it |
| `tags` | the tool's own tags (not the template's, not in the hash); absent when none |
| `template` | the template; its `arguments` only when the request said `"arguments": true` |
| `agents` | the agents that have it now, each `{"agent":{template,index,name},"declared":"<time>","listed":<bool>}`. `declared` is when the agent's registration last declared it, absent where its image does not |
| `active`, `last_active` | a call or read in flight; when that last changed |
| `deployed`, `last_deployed` | container up; when that last changed |
| `run` | `{"provider":{…},"id":"<container id>"}` while its container is up; absent otherwise |
| `permissions` | the grants its program declared at its last start; absent when none or never started |
| `exposures` | one per `expose` entry of its template: `door`, `provider`, `path`, and `url` or `closed`; absent when none |

There is no `name` and no `index`.

## List filters

All optional except `arguments`; lists match any one of, except where noted.

| member | matches |
|---|---|
| `tools` | exactly these tools, each `{"template":"<id>","owner":"template"}` or `{"template":"<id>","owner":{"agent":{"template":…,"index":…}}}` |
| `ids` | of any of these tool template ids |
| `owners` | owned by any of these (`{"agent":…}`, `"template"`) |
| `creators` | made by any of these |
| `modes` | `"lazy"`, `"eager"` |
| `scopes` | `"instance"`, `"template"` |
| `declared` | `true`: some agent's last registration declared it; `false`: none did |
| `listed` | `true`: some agent's record lists it; `false`: none does |
| `agents` | agent names; the tool must be had by **every** one, either way |
| `in_use` | `true`: its container runs now |
| `all_tags`, `any_tags` | tags |
| `created_from`, `created_to` | inclusive RFC 3339 bounds |
| `count` | keep to the first N that match |

From the agent's side, `diverge run agents list '{"tool_templates":["<id>"]}'` finds the agents that have a
tool of a template, declared or listed, and each agent's item shows its `tools` (listed) and its
`dependencies` (declared).

## Deleting

There is no `tools delete`. A tool is deleted when nothing has it.

- **A listed tool:** take it from the agent,
  `diverge run agents detach '{"agent":…,"templates":["<id>"]}'`. Answers
  `{"active":{"templates":["<id>"]}}` while that agent has a call or a
  read into the tool unanswered.
- **A declared tool:** the agent must register without declaring it (for an image that takes its
  declarations from its arguments, an agent made from a template whose arguments leave it out), or the agent
  must be deleted.
- **An agent's delete** deletes the tools it owns and any other tool it had that nothing else has. It answers `"active"` while such a tool has a call or a read
  unanswered.
- An `instance` tool's `instance` database goes with the tool. Nothing brings it back: an agent that comes
  to have the same template again gets a new tool with an empty `instance` database.
- The tool **template** stays through all of this, with its `template` database. Delete it by hand,
  `diverge run tools templates delete '{"id":"<id>"}'`: `"in_use"` while any tool is made from it. Deleting
  the template removes its `template` database, and is the only thing that does.
- At its start the civilization removes every tool no agent has.

## Operating on a tool

`filetree`, `download`, `upload`, `transfer`, `exec`, `terminal`, `frontend`, `api` all take
`"tool":{"template":…,"owner":…}`. A tool whose container is not running is **deployed** for the
request and held up while it runs; it is undeployed `idle_seconds` after nothing holds it. None of them
makes the tool active.

`memory-usage` and `disk-usage` take the same `"tool"` and are the exception: they deploy nothing, and
a tool that is not running answers `"not_deployed"`.

```bash
ID="$(diverge run tools list --jq '.added.id // empty' '{"arguments":false,"owners":[{"agent":{"name":"echo"}}]}' | tr -d '"' | head -1)"
diverge run tools exec --raw "{\"tool\":{\"template\":\"$ID\",\"owner\":{\"agent\":{\"name\":\"echo\"}}},\"argv\":[\"ls\",\"/\"]}"
```

The log, by contrast, is readable at any time:

```bash
diverge run logs "{\"of\":{\"type\":\"tool\",\"template\":\"$ID\",\"owner\":{\"agent\":{\"name\":\"echo\"}}}}"
```
