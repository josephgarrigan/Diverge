# Tools in detail

A tool is one **tool template** under one **owner**. Nothing on the daemon's wire creates, edits or deletes
a tool: an agent comes to have it, and the tool exists for as long as something has it.

## The tool template

One object. You make it with `diverge run tools templates create`, or an agent's image declares it when its
container registers; either way it is the same template with the same id. For the agent-loop images in this
repository a declaration is copied from the agent template's `arguments.dependencies`; a custom agent image
may hard-code its own. Check the agent image's `DIVERGE.md` (`diverge run images read --info`,
`diverge-images`).

```json
{
  "image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/memory"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {},
  "agent_fuse_directory_mounts": [{"agent_path": ["workspace"], "tool_path": ["workspace"]}]
}
```

```json
{
  "image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/taskboard"}]},
  "extra_memory": 134217728,
  "extra_disk": 0,
  "arguments": {}
}
```

The first is the `memory` image, whose `DIVERGE.md` says `"mode":"lazy","scope":"instance"`, so it may name
an agent mount. The second is the `taskboard` image, whose document says `"mode":"eager","scope":"template"` and
`"memory":268435456`: with `"extra_memory":134217728` its container's memory limit is the sum, 402653184
bytes.

| member | meaning |
|---|---|
| `image` | digest and references, as in any template. References are not in the id. The image must ship a valid `DIVERGE.md` that the daemon can read, and that document's `type` must be `tool`; otherwise a registration that declares it fails (the agent does not start), and an `agents edit` that lists it fails for that entry. `tools templates create` does not read the image. |
| `extra_memory`, `extra_disk` | bytes, required: what the container gets beyond the `memory` and `disk` its image's document says it needs. The limit is the sum. `0` is what the image needs and no more. |
| `arguments` | handed to the tool's program verbatim; the tool image's `DIVERGE.md` gives the schema. A credential the tool needs is a member of them. |
| `provider` | optional: `{"identity":{"issuer","subject"},"volume_mounts":[…]}`, the one provider the tool runs on and that provider's volumes mounted in it, shaped as on an agent template. `volume_mounts` must not be empty. Absent, the daemon picks a provider at each start. Allowed for any mode and scope. |
| `fuse_file_mounts`, `fuse_directory_mounts` | optional: files or directories of any provider's **volume**, served live through the daemon, shaped as on an agent template (`provider`, `volume_name`, `volume_relative_path`, `volume_mode`, `container_path`, and `overlay_disk` for an ephemeral volume). Allowed for any mode and scope. |
| `expose` | optional: `[{"door":"frontend"\|"api","provider"?:{…},"path"?:"…"}]`, public URLs for the tool's frontend or API (see `expose` in the main file). Open while the tool exists; the tool's list item shows them under `exposures`. Allowed for any mode and scope. |
| `agent_fuse_file_mounts`, `agent_fuse_directory_mounts` | optional. Allowed only where the tool image's document says `"mode":"lazy"` and `"scope":"instance"`; a template that names a mount of an image of any other mode or scope is refused where an agent comes to have it. Each `{"agent_path":[…],"tool_path":[…]}`: a file or a directory of the **agent's** container served live into the tool's container. Nothing is copied; both containers see the same path while both run. Neither path may be the root. |

There is no `type`, no name and no description, and there is no `mode` and no `scope`: the tool image's own
`DIVERGE.md` states those two (`"mode"`: `"lazy"`, or `"eager"`, held up as well while any agent has the
tool; `"scope"`: `"instance"` or `"template"`, whose the tool is and so how far its container is shared).
Read them with `diverge run images read --info`. The **id** is the lowercase hex SHA-256 of the template's
canonical JSON: compact, keys sorted at every depth, absent members omitted, image references dropped, the
provider, every mount and every exposure included. Declaring the same template twice in one registration is
refused.

**Volumes of a tool template.** What a **declared** template's `provider`, `fuse_file_mounts` and
`fuse_directory_mounts` name is checked when the agent registers: the provider must be one the daemon knows
and each volume must exist, or the registration fails and the agent does not start (the reason is in its
log). No `mount` grant is asked for a declaration. `tools templates create` checks the same things at once
(an unknown provider or a missing volume answers `{"error":…}`) and does need `mount` over each volume it
names, else `"forbidden"`. A template holds the volumes it names for as long as the
template exists: they answer `"in_use"` to a delete until the template itself is deleted. A tool that names
a provider runs only there; if that provider is not connected, the tool does not start. Losing a volume's
FUSE serve ends the tool's run (`mount_lost`).

## Mode, scope, owner

| the tool image says | one tool per | `owner` in references and list items | container deployed |
|---|---|---|---|
| `lazy` + `instance` | agent | `{"agent":{"template":…,"index":…}}` | when the agent's container starts, or by the first thing that uses it |
| `lazy` + `template` | tool template | `"template"` | when an agent that has it starts, or by the first thing that uses it; one container for every agent that has it |
| `eager` + `instance` | agent | `{"agent":{…}}` | when that agent comes to have it; held while it does |
| `eager` + `template` | tool template | `"template"` | when the first agent comes to have it; held while any does |

A third owner, `{"daemon":{"daemon":"<daemon record id>","route":[…],"agent":{…}}}` (`route` and `agent`
optional), is another daemon's tool that an agent here lists. It has no `mode` here, and its `scope` is
`"instance"` where `agent` is given, else `"template"`.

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
  `SKILL.md`. An agent merely having it holds an eager tool and no other. An eager tool whose container ends
  is started again while any agent has it, and at every daemon start.
- An `instance` tool can go down while its agent's container is up and idle; the next message for
  the agent brings it back before it is delivered. One that mounts its agent's files holds that container
  up while it is up, and goes down with it.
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
| `mode`, `scope` | what the tool image's document says: `"lazy"` or `"eager"`, and `"instance"` or `"template"`. Members of the item itself, not of its `template`. Another daemon's tool has no `mode`, and the `scope` its entry says |
| `created`, `creator` | when the tool was made, and who made it: the agent whose registration first declared the template under this owner, or whoever's edit first listed it |
| `tags` | the tool's own tags (not the template's, not in the hash); absent when none |
| `template` | the template; its `arguments` only when the request said `"arguments": true`. Absent for another daemon's tool |
| `agents` | the agents that have it now, each `{"agent":{template,index,name},"declared":"<time>","listed":<bool>}`. `declared` is when the agent's registration last declared it, absent where its image does not. Absent when no agent has it (a tool only a connect keeps) |
| `active`, `last_active` | a call or read in flight; when that last changed |
| `deployed`, `last_deployed` | container up; when that last changed. For another daemon's tool: this daemon's connect to it is open |
| `run` | `{"provider":{…},"id":"<container id>"}` while its container is up; absent otherwise, and for another daemon's tool |
| `permissions` | the grants its program declared at its last start; absent when none or never started |
| `exposures` | one per `expose` entry of its template: `door`, `provider`, `path`, and `url` or `closed`; absent when none |

There is no `name` and no `index`.

## List filters

All optional except `arguments`; lists match any one of, except where noted.

| member | matches |
|---|---|
| `tools` | exactly these tools, each `{"template":"<id>","owner":"template"}` or `{"template":"<id>","owner":{"agent":{"template":…,"index":…}}}` |
| `ids` | of any of these tool template ids |
| `owners` | owned by any of these (`{"agent":…}`, `"template"`, `{"daemon":{…}}`) |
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
  `diverge run agents edit '{"agent":…,"patch":[{"op":"remove","path":"/tools/<id>"}]}'`. Answers
  `{"partly_edited":{"failed":[{"template":"<id>","reason":"active"}]}}` while that agent has a call or a
  read into the tool unanswered.
- **A declared tool:** the agent must register without declaring it (for the agent-loop images, that means
  an agent made from a template whose `arguments.dependencies` leaves it out), or the agent must be deleted.
- **An agent's delete** deletes the tools it owns, whatever is connected to them, and any other tool it had
  that nothing else has. It answers `"active"` while such a tool has a call or a read unanswered.
- An `instance` tool's `instance` database goes with the tool. Nothing brings it back: an agent that comes
  to have the same template again gets a new tool with an empty `instance` database.
- The tool **template** stays through all of this, with its `template` database. Delete it by hand,
  `diverge run tools templates delete '{"id":"<id>"}'`: `"in_use"` while any tool is made from it. Deleting
  the template removes its `template` database, and is the only thing that does.
- At its start the daemon removes every tool no agent has: a connect scope does not survive a restart.

## Operating on a tool

`filetree`, `download`, `upload`, `transfer`, `exec`, `terminal`, `frontend`, `api` all take
`"tool":{"template":…,"owner":…}`. A tool whose container is not running is **deployed** for the
request and held up while it runs; it is undeployed `idle_seconds` after nothing holds it. None of them
makes the tool active.

`memory-usage` and `disk-usage` take the same `"tool"` and are the exception: they deploy nothing, and
a tool that is not running answers `"not_deployed"`.

A tool that mounts its agent's files brings its agent's container up with it. That start is an ordinary
start: the agent's program declares its dependencies again, and if the agent no longer has this tool the
request answers `"not_found"`.

```bash
ID="$(diverge run tools list --jq '.added.id // empty' '{"arguments":false,"owners":[{"agent":{"name":"echo"}}]}' | tr -d '"' | head -1)"
diverge run tools exec --raw "{\"tool\":{\"template\":\"$ID\",\"owner\":{\"agent\":{\"name\":\"echo\"}}},\"argv\":[\"ls\",\"/\"]}"
```

The log, by contrast, is readable at any time:

```bash
diverge run logs "{\"of\":{\"type\":\"tool\",\"template\":\"$ID\",\"owner\":{\"agent\":{\"name\":\"echo\"}}}}"
```
