---
name: diverge-tools
description: Diverge tools (MCP-server containers served to agents) through `diverge run tools` — tool templates (`tools templates create|get|list|delete|tag|untag`, `extra_memory`, `extra_disk`, mounts, `expose`, the required `arguments` choice on `get` and `list`), how an agent comes to have a tool (its image declares the template, or its record lists it — `diverge run agents edit` with a JSON Patch on `/tools/<tool template id>`), adding and taking a tool while the agent runs, per-tool failures (`partly_edited`, `active`), a tool's owner and the image's `mode` (lazy or eager) and `scope` (instance or template), why a tool exists only while something has it, another daemon's tool as a `tools` entry, `tools get|list|tag|untag`, how an agent sees a tool's MCP tools (the prefix is the tool server's own name), `tools connect list-tools|call-tool|list-resources|read-resource`, tool logs, a tool's permissions, and tool files/exec/terminal/frontend/api/usage (`filetree|download|upload|transfer|exec|terminal|frontend|api|memory-usage|disk-usage`; `frontend` is a website for people, `api` is plain HTTP for a caller that knows the protocol; both are a tool's alone). Load it when asked to give an agent a tool, take one away, make a tool template, inspect or debug a tool, or work with the example tools courier, taskboard, memory, alarm, chat.
---

# Diverge tools

A **tool** is a container running an MCP server. The daemon runs it and serves its MCP tools and resources
to agents: an agent's program sees one merged tool list, and the daemon routes each call to the container
that serves it. A tool never calls an agent's tools; it may ask the daemon for things (for example to message
an agent) within the permissions its own program declares.

There is **one family of tools**, `diverge run tools …`. Three things to keep straight:

| thing | what it is | made by |
|---|---|---|
| **tool template** | what a tool is made from: an image, its arguments, extra limits, mounts, exposures. Named by its id, a hash | you (`tools templates create`), or an agent's image declaring it. Same template, same id, either way |
| **tool** | one tool template under one **owner**. No name, no index | nothing you run. It exists because an agent **has** it |
| **having a tool** | an agent has a tool when its image **declares** the template (a dependency) or its record **lists** the template | the agent's image, or you with `agents edit` |

**No command creates, edits or deletes a tool.** A tool comes to exist when the first agent has it and is
deleted at once when nothing has it any more. To give an agent a tool you change the agent, not the tool.

Every command is `diverge run <family> <leaf> '<JSON body>'`, one compact JSON line per answer. Run
`<leaf> request-schema` / `<leaf> response-schema` for exact shapes. Every body may carry `relay`
(`diverge-daemons`). Agents and agent templates are in `diverge-agents`; images and each image's
`DIVERGE.md` are in `diverge-images`.

There is one kind of tool **image**: its `DIVERGE.md` says `"type":"tool"`. The image states a `mode` and a
`scope`, and both apply to every tool made from it, however an agent came to have it.

## Naming a tool

`"tool": {"template":"<tool template id>","owner":<owner>}`. The owner is one of:

| owner | when |
|---|---|
| `{"agent":{"name":"alice"}}` or `{"agent":{"template":"<agent template id>","index":1}}` | the image's `scope` is `instance`: one tool per agent, that agent's own |
| `"template"` | the image's `scope` is `template`: one tool for every agent that has the template; nobody's in particular |
| `{"daemon":{"daemon":"<daemon record id>"}}`, optionally with `"route":[…]` and `"agent":{…}` | another daemon's tool that an agent here lists (see below) |

- You do not choose the owner. The image's `scope` decides it; you only have to name it correctly.
- A wrong template id, or an owner the template has no tool under, answers `"not_found"`.
- Answers always name an agent owner by template and index (with `name` beside when it has one).
- Agents are named as in `diverge-agents`: `{"name":…}` or `{"template":…,"index":…}`.

## Giving an agent a tool: the whole path

```bash
# 1. a tool template; answers {"created":"<id>"} or {"exists":"<id>"}
TPL="$(diverge run tools templates create --jq '.created // .exists' '{
  "image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/chat"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}' | tr -d '"')"

# 2. list it on the agent: one JSON Patch operation, keyed by the template id
diverge run agents edit "{\"agent\":{\"name\":\"echo\"},\"patch\":[{\"op\":\"add\",\"path\":\"/tools/$TPL\",\"value\":{}}]}"
#    "edited"

# 3. see it
diverge run agents get '{"agent":{"name":"echo"}}' --jq '.found.tools'          # {"<id>":{}}
diverge run tools list '{"arguments":false,"agents":["echo"]}'                   # {"added":…}… "listed"
diverge run agents connect list-tools '{"agent":{"name":"echo"}}'               # as the agent sees it

# 4. take it away again
diverge run agents edit "{\"agent\":{\"name\":\"echo\"},\"patch\":[{\"op\":\"remove\",\"path\":\"/tools/$TPL\"}]}"
```

### The agent's `tools`

An agent's record has `tools`: an object keyed by **tool template id**. The value says where the tool runs:

- `{}`: a tool of this daemon.
- `{"daemon":"<daemon record id>"}`, optionally with `"route":[…]` and `"agent":{…}`: another daemon's tool.

One tool per template id per agent. `tools` is changed only by `agents edit`; `agents create` cannot set it,
and an agent template carries no tools. What the agent's image declares is separate: `agents get` shows it
as `dependencies` (a list of template ids), and no edit changes it.

| patch operation | does |
|---|---|
| `{"op":"add","path":"/tools/<id>","value":{}}` | lists the template: the agent has the tool |
| `{"op":"remove","path":"/tools/<id>"}` | lists it no more |
| `{"op":"replace","path":"/tools/<id>","value":{"daemon":"…"}}` | takes the entry as it was and adds it as it now is |

**Adding** (`"value":{}`):

- The template must already exist on the daemon, or that entry fails with `"not_found"`. Create it first.
- The template is checked as an image's declaration of it is: its image must be a tool image, and it may
  mount the agent's files only where the image says `"mode":"lazy"` and `"scope":"instance"`.
- The tool is found or made under the owner the image's `scope` gives it.
- **Agent's container running:** the tool is deployed and waited for, then served to the agent, and the
  agent is told its tool list changed. If the tool cannot be deployed, the add is undone and that entry fails.
- **Agent's container down:** only the record is written. The agent's next start deploys it.

**Taking:**

- Refused with `"active"` while **this agent** has a tool call or a resource read into that tool unanswered,
  whether its own program made it or it was made as the agent through `agents connect`. Wait and ask again.
- Otherwise the agent is served the tool no more and is told its tool list changed.
- If the agent's image also declares the same template, the agent still has the tool and it stays served.
- A tool nothing has any more is deleted at once.

**While the agent runs.** A `tools` change is allowed whether the agent's container is down, up, or in the
middle of a turn. Every other member of the agent keeps its old rule (`"active"` when changed while the
container runs, except FUSE mounts appended; see `diverge-agents`).

**Each tool change stands alone.** Everything else in the patch (name, provider, mounts) is judged and made
first, whole; if that part is refused, nothing of the request is made, the tools included. Then every entry
taken, then every entry added, each by itself:

```json
"edited"
{"partly_edited":{"failed":[{"template":"<id>","reason":"active"}]}}
```

| `reason` | meaning |
|---|---|
| `"active"` | the entry was to be taken and the agent is in the middle of a call or read into that tool |
| `"forbidden"` | no grant you hold allows this over this template and this agent together |
| `"not_found"` | the entry was to be added and no tool template has that id (or, for another daemon's tool, the daemon named is no record here) |
| `{"error":…}` | the tool could not be made or deployed, in the daemon's own words |

`"partly_edited"` means every change **not** named in `failed` was made and stays made. Fix the named ones
and send only those again.

**Grants.** Each tool change takes one grant over tool templates that holds `attach` (to add) or `detach`
(to take) and reaches **both** the template and the agent. A patch that changes only `tools` needs no `edit`
over the agent. See `diverge-access`.

### Another daemon's tool

An agent here can have a tool that another daemon runs. List it with a value that names the daemon:

```bash
diverge run agents edit '{"agent":{"name":"echo"},"patch":[
  {"op":"add","path":"/tools/<tool template id on the other daemon>","value":{"daemon":"3kTq9ZbW1xY"}}
]}'
```

| member | meaning |
|---|---|
| `daemon` | the id of **this** daemon's record of the other daemon (`diverge run daemons list`, in `diverge-daemons`) |
| `route` | optional: further daemon record ids, each a record of the daemon before it, for a tool beyond the first daemon |
| `agent` | optional: the agent that owns the tool **there**, as that daemon names it. Leave it out for a tool that is nobody's in particular there (`scope: "template"`) |

- The key is the tool template's id. It is a hash of the template's content, so it is the same on every daemon.
- Nothing runs here. This daemon opens the other daemon's `tools connect` on the tool and serves the agent
  over it. The tool must already exist there (some agent there has it): a connect never makes a tool.
- It shows in `tools get` and `tools list` here with owner `{"daemon":{…}}`. It has a log here. It has no
  tags, no `template`, `mode`, `scope`, `run`, `permissions` or `exposures` here, and none of the container
  leaves work on it (files, `exec`, `terminal`, `frontend`, `api`, usage): the container is the other daemon's.
- If it cannot be reached, the agent's start fails, as for any tool.
- Grants: the attach grant must reach it by `"within":"any"` or by a filter naming only its id in `ids`, and
  you also need `relay` over the daemon's record. The account this daemon uses there needs `connect` over
  the tool. See `diverge-access` and `diverge-daemons`.

## Tool templates

A tool template is one JSON object:

| member | meaning |
|---|---|
| `image` | `{"digest":…,"references":[…]}`. Must be a tool image (`"type":"tool"` in its `DIVERGE.md`) |
| `extra_memory`, `extra_disk` | bytes, required: what the container gets beyond what its image's document says it needs. The limit is the sum; `0` is what the image needs and no more |
| `arguments` | whatever the image's `DIVERGE.md` schema says; the example tools all take `{}`. A credential an image needs is a member of them |
| `provider` | optional: `{"identity":{…},"volume_mounts":[…]}`, the one provider the tool runs on and that provider's volumes mounted in it. Never a provider alone |
| `fuse_file_mounts`, `fuse_directory_mounts` | optional: files or directories of any provider's volume, served live |
| `agent_fuse_file_mounts`, `agent_fuse_directory_mounts` | optional: each `{"agent_path":[…],"tool_path":[…]}`, a path of the **agent's** container served live into the tool. Only where the image says `"mode":"lazy"` and `"scope":"instance"` |
| `expose` | optional: public URLs for the tool's frontend or API (see `expose` below) |

- These members and no others. There is no `type`, no name, no description, no `mode`, no `scope`, no
  `memory` and no `disk`: the image's `DIVERGE.md` states those.
- The **id** is the lowercase hex SHA-256 of the template's canonical JSON (compact, keys sorted, absent
  members omitted, image references dropped). Change any member and it is a different template, so a
  different tool with different data.
- **A template is made two ways and is the same template either way:** `tools templates create`, or an
  agent's image declaring it when its container registers (which makes it if the daemon has none). Creating
  one that exists answers `{"exists":"<id>"}`.
- A template cannot be edited.
- **Nothing cleans a template up.** It stays until you delete it, however it was made. The delete answers
  `"in_use"` while any tool is made from it. Deleting the template is also the only thing that removes its
  `template` database (`diverge-storage`).
- A template holds the volumes it names: they answer `"in_use"` to a delete until the template is deleted.
  `tools templates create` needs `mount` over each volume it names; a declaration by an agent's image asks
  no grant.
- Agent templates and tool templates are two namespaces; an id of one is not found by the other family.

| command | body | answers |
|---|---|---|
| `tools templates create` | the template | `{"created":"<id>"}`, `{"exists":"<id>"}` |
| `tools templates get` | `{"id":"<id>","arguments":false}` | `{"found":{id, created, creator, tags, template}}`, `"not_found"`, `"forbidden"` |
| `tools templates list` | `{"arguments":false}`, plus any of `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`, `count` | `{"added":…}` each, then `"listed"` (`--watch` keeps it open) |
| `tools templates delete` | `{"id":"<id>"}` | `"deleted"`, `"not_found"`, `"in_use"` (a tool is made from it) |
| `tools templates tag` / `untag` | `{"id":"<id>","tags":[…]}` | `"tagged"` / `"untagged"`, `"not_found"` |

**`arguments` is required on `get` and `list`**, `true` or `false`; a body without it, a bare `list`
included, is refused. `false`: the `template` in the answer has no `arguments`. `true`: it carries them,
which needs the `arguments` grant beside `get` / `list`; a `get` without it answers `"forbidden"`, and a
`list` answers `"forbidden"` unless `arguments` grants reach everything it would show. Arguments carry
credentials: say `false` unless you need them. The same holds for `tools get` and `tools list`.

## Declared tools (dependencies)

An agent's **image** can declare tool templates itself: its program answers its registration with a list of
them, and the daemon makes each template (if it has none), makes or joins each tool, and deploys them
before the agent's first turn. For the agent-loop images in this repository the declaration is the agent
template's `arguments.dependencies`:

```json
"arguments": {
  "model": "…",
  "dependencies": [
    {"image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/memory"}]},
     "extra_memory": 0, "extra_disk": 0, "arguments": {}},
    {"image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/courier"}]},
     "extra_memory": 0, "extra_disk": 0, "arguments": {}}
  ]
}
```

- Each entry is a tool template, exactly as `tools templates create` takes one, with the same id.
- **Every registration resets what the agent declares** to exactly the templates it declared then. A tool
  it no longer declares is declared no more. A tool its record **lists** is untouched by a registration, and
  what it declares is untouched by an edit.
- Declared and listed at once is one tool, served once.
- **A changed argument is a different template, so a different tool.** The old tool is deleted with its
  data when it is no longer declared, unless the agent's record lists it or a connect is open on it.
- What a declared template names (provider, volumes) is checked when the agent registers: an unknown
  provider or a missing volume fails the agent's start. No `mount` grant is asked.
- Declaring the same template twice in one list, or an agent image, fails the registration.
- A tool declares no dependencies of its own.

## Mode, scope, owner, lifetime

| the tool image says | one tool per | owner | container |
|---|---|---|---|
| `lazy`, `scope: "instance"` | agent | that agent | deployed when the agent's container starts, or by the first thing that uses it; undeployed when idle |
| `lazy`, `scope: "template"` | tool template | `"template"` | one container for every agent that has it; the same |
| `eager`, `scope: "instance"` | agent | that agent | held up as well for as long as the agent has it |
| `eager`, `scope: "template"` | tool template | `"template"` | one for every agent that has it; held up as well while any has it |

**A tool exists while any of these holds:**

1. an agent's last registration **declared** its template;
2. an agent's record **lists** its template;
3. a `tools connect` scope is open on it.

When none holds, the tool is deleted at once. A tool an agent owns (`scope: "instance"`) is deleted with its
own `instance` database. The template stays. **No tool runs without something having it.**

Deleting an agent deletes the tools it owns, closing any connect open on them, and any other tool it had
that nothing else has. The delete answers `"active"` while such a tool has a call or a read unanswered.

**Deployed and undeployed.** A tool's container is **deployed** by the first thing that uses it, the start
of an agent that has it among them, and **undeployed** `idle_seconds` (default 10) after the last thing
holding it lets go. What **holds** a tool:

1. An agent that has it is **starting** (from its registration on), has **a message on its way** into it,
   or is **active**. A deployed agent that is none of the three holds nothing. An agent's start deploys
   every tool it has, all together, and **fails if any one cannot be deployed**; a message for an agent that
   is already up first brings back any that went down, and fails if one cannot be brought back.
2. An MCP exchange in flight into it: a call, a read, a tools list or a resources list.
3. An open `tools connect` scope, with or without an exchange in flight.
4. A `filetree` watch, a `download`, an `upload` or a `transfer` in progress.
5. An `exec` in progress, or an open `terminal`.
6. A `frontend` or an `api` request in progress.
7. Any scope the tool's own program has open on its daemon connection, an endless stream included. A tool
   that wants to go idle closes its streams.
8. `eager` only: any agent that has it, running or not.

Rules 2 to 6 also deploy a tool that is not running. None of the eight makes a tool **active**: a tool is
active only while a tool call or a resource read it was asked is unanswered. Every hold ending starts the
idle countdown from that moment.

- `eager`: started when the first agent comes to have it, started again if its container ends while an
  agent has it, and started at daemon boot. An image says this when its tool holds live state between calls
  (open sockets, timers).
- An `instance` tool has its own idle time. It can go down while its agent's container is up and idle, and
  the next message for the agent brings it back before it is delivered.
- An `instance` tool that mounts its agent's files needs the agent's container: deploying it starts that
  container if it is down, it holds that container up for as long as it is up itself, and it goes down
  when that container does.
- A tool that will not deploy fails the agent's start, whatever it is: declared or listed, of either scope
  and mode, another daemon's. The message (or the file operation or connect that asked for the start)
  answers `{"error":…}` and the agent's log keeps an `error` naming the tool.

`scope` decides how far the **container** is shared, not the data. Every tool reaches three databases
(`instance`, `template`, `image`, one loopback port each; see `postgres` in `diverge-storage`): `template`
is shared by every tool of the same tool template, and `image` by every tool of the same image. A tool whose
owner is `"template"` has no `instance` database.

## Get, list, tag

```bash
diverge run tools list '{"arguments":false}'                                         # {"added":…}… "listed"
diverge run tools list '{"arguments":false,"modes":["eager"],"listed":true}'
diverge run tools list '{"arguments":false,"owners":[{"agent":{"name":"echo"}}]}'
diverge run tools get '{"tool":{"template":"<id>","owner":"template"},"arguments":false}'
diverge run tools tag '{"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}},"tags":["keep"]}'   # "tagged"
diverge run tools untag '{"tool":{"template":"<id>","owner":"template"},"tags":["keep"]}'                # "untagged"
```

There is no `tools create`, `tools edit` or `tools delete`. A list item carries `id` (the template's),
`owner`, `mode`, `scope`, `created`, `creator`, `tags`, `template`, `agents` (each
`{"agent":{…},"declared":"<time>","listed":<bool>}`, `declared` absent where the agent's image does not
declare it), `active`, `last_active`, `deployed`, `last_deployed`, `run`, `permissions`, `exposures`. Fields
and filters are in [references/tools-in-detail.md](references/tools-in-detail.md).

## How an agent sees a tool's MCP tools

The agent's program sees one MCP server. Every MCP tool in it is exposed as `<prefix>_<tool name>`, and a
call is routed by the text before the first `_`.

- **The prefix is always the tool server's own name**: the `serverInfo.name` its MCP server answers
  `initialize` with, folded: lowercased, every character outside `[a-z0-9]` made `-`, runs of `-` made one,
  none leading or trailing (`"My Notes"` → `my-notes`).
- **There is no fallback.** A tool whose server gives no name, or a name with no letter or digit in it,
  does not start. You cannot choose or rename a prefix from the daemon; it is the image's.
- Two tools an agent has whose names fold alike: the first keeps the name, the next get `name-2`, `name-3`,
  in the order the agent came to have the tools.
- A prefix is assigned when the tool's container is first found up for the agent's container, and kept
  for as long as that container runs and the agent has the tool. Each start of the agent assigns them
  again, in the same order.
- Example: the chat image's server names itself `chat`, so an agent sees `chat_read_messages` and
  `chat_send_message`. The memory image's sees `memory_remember`, and so on.
- Resources are not renamed: a read is by URI.
- Each listed tool, resource and result carries who serves it under `_meta` → `diverge.network`:
  `{"kind":"tool","image":…,"template":"<id>","owner":…}`. Each request reaching a tool carries the caller
  there the same way: `{"kind":"agent",…}`, `{"kind":"client",…}` or `{"kind":"tool",…}`. The daemon sets
  these; values sent from outside are replaced.

To see exactly what an agent has, list as the agent: `diverge run agents connect list-tools '{"agent":…}'`.

## `tools connect`: MCP straight into one tool

This is the scope another daemon uses to reach a tool here. From the CLI it runs one MCP exchange against
the tool's own server, unprefixed, as the client:

```bash
T='{"tool":{"template":"<id>","owner":"template"}}'
diverge run tools connect list-tools     "$T"
diverge run tools connect call-tool --name send_message --arguments '{"text":"hi"}' "$T"
diverge run tools connect list-resources "$T"
diverge run tools connect read-resource --uri '<uri>' "$T"
```

- Works on any tool of this daemon: lazy or eager, either scope. Never on another daemon's tool
  (`"not_found"`).
- **It never makes a tool.** A template no agent has under that owner answers `"not_found"`, whether or not
  the template exists.
- Starts the tool's container if it is down and holds it while the scope is open. While open it also keeps
  the tool in existence: a tool whose last agent stops having it is deleted when the last connect ends.
- Prints the MCP result's JSON; `--cursor` pages the two lists. Cannot be opened → `"not_found"`,
  `"forbidden"`, `{"error":…}`.
- Names here are the tool's own (`send_message`), not the prefixed names an agent sees.
- The tool sees the caller as `kind: client` (your account's identity), not as an agent. A tool may refuse
  that: the MCP tools of `chat` are for agents only and refuse a client over a connect. To call a tool
  **as an agent**, use `diverge run agents connect call-tool` with the prefixed name.
- The wire's fifth exchange, the notifications stream, is not carried by the CLI. Notifications a tool sent
  are in its log.
- Needs the `connect` grant over the tool.

## Tool logs

The daemon keeps a log per tool of every call and read it routed into it. Read it with the root `logs`
command (`diverge-logs` has every filter):

```bash
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":"template"}}'
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":{"agent":{"name":"echo"}}},"include":["call_error"]}'
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":"template"},"watch":true}'
```

Item types: the lifecycle `deployed`, `active`, `inactive`, `undeployed` (as for an agent; a tool is
`active` while a call or read is in flight); `call` then `call_result`, `call_error` or `call_interrupted`;
`read` then `read_result`, `read_error` or `read_interrupted`; `notification`; `error`; `command`. Each call
records the caller the daemon attested. A tool's log is readable whether or not it runs, another daemon's
tool included. Needs the `logs` grant over the tool.

## A tool's permissions

A tool's program declares, each time its container starts, what it may ask of the daemon: a list of grants.
For every kind a grant reaches `"any"`, exactly the records it lists, or by tags, and never two of those in
one grant. A tool's program has these words besides:

| word | over | reaches |
|---|---|---|
| `"attached"` | `agents` | the agents that have this tool, declared or listed |
| `"attached"` | `agents_templates` | the agent template of every agent that has this tool |
| `"self"` | `tools` | this tool itself |
| `"never_active"` | `agents` | agents that have never run |

`"attached"` over `tools` or `tools_templates` reaches nothing for a tool: that direction is an agent's
(see `diverge-agents`). Example, the alarm tool: `[{"agents":{"actions":["message"],"within":"attached"}}]`.
Tagging grants take the same reaches and name the tags they may touch:
`[{"agents":{"actions":["tag","untag"],"within":"attached","tags":["at:hall"]}}]`.

- A list names records by what names each once and for all: `{"agents":[{"template":"<id>","index":<n>}, …]}`,
  `{"tools":[{"template":"<id>","owner":"template"}]}`, `{"ids":["<daemon id>"]}` for remote daemons, and so
  on. The member for each kind is in the `diverge-access` skill's grants reference.
- A list is never fixed in the image. It is for a tool whose arguments name records: the program declares the
  records its arguments gave it, so the list differs from one tool to the next.
- "These records, or anything tagged so" is two grants.
- You do not set these; the image does. They are reported as `permissions` on the tool's list item after its
  first start (absent before, or when it declares none).
- The daemon holds the tool to exactly those. A tool that messages an agent that does not have it is
  refused. An action held only within `"attached"` is held at all only while some agent has the tool.
- A tool's program may itself give agents tools: it declares the attach grant,
  `{"tools_templates":{"actions":["attach","detach"],"within":…,"agents":"attached"}}` (see `diverge-access`).
- No request is closed to a tool's container as such. With the grant, it may use another tool's `frontend`
  and `api` and `tools connect`; the tool reached is told the caller is this tool.
- The program is told which record it is when it registers: its template's id and its `owner` (`"template"`,
  or `{"agent":{"template":…,"index":…}}`), with `"kind":"tool"`.
- Every request a tool puts to the daemon is kept in the tool's own log as a `command` item: the request's
  path and body and `allowed` (`false` exactly when the daemon answered `forbidden`). Read these to see why a
  tool could not reach an agent.

## Files, exec, terminal, frontend, api

Tools have the six file, `exec` and `terminal` leaves agents have, with the same flags and answers (see
`diverge-agents` for the full description), and two leaves that are a tool's alone: `frontend` and `api`.
Every body names the tool as `"tool":{"template":…,"owner":…}`.

```bash
T='"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}}'
diverge run tools filetree "{$T}"                                                # --watch for changes
diverge run tools download --path ./db.bak "{$T,\"path\":[\"data\",\"db.bak\"]}"
diverge run tools upload --path ./seed.json "{\"kind\":\"file\",$T,\"path\":[\"data\",\"seed.json\"]}"
diverge run tools transfer "{$T,\"path\":[\"data\"],\"to\":{\"agent\":{\"name\":\"echo\"},\"path\":[\"import\"]}}"
diverge run tools exec --raw "{$T,\"argv\":[\"ls\",\"-la\",\"/\"]}"
diverge run tools terminal "{$T,\"cols\":120,\"rows\":40}"
diverge run tools frontend "{$T,\"method\":\"GET\",\"path\":\"/frontend/\",\"headers\":[]}" </dev/null
echo '{"q":"hello"}' | diverge run tools api '{"tool":{"template":"<id>","owner":"template"},"method":"POST","path":"/api/query","headers":[["Content-Type","application/json"]]}'
```

- A tool whose container is not running is **deployed** for the operation and held up while it runs;
  undeployed `idle_seconds` after nothing holds it. One that mounts its agent's files brings its agent's
  container up with it; if that agent, started, no longer has the tool, the answer is `"not_found"`.
- A transfer's destination is `{"agent":<agent>,"path":[…]}`, `{"tool":<tool>,"path":[…]}` or
  `{"volume":{…},"path":[…]}`. A tool is written only while it runs: one that does not is
  `"no_destination"`, and nothing is started for it.
- Grants: `download`, `upload`, `transfer`, `filetree`, `exec` (also `terminal`), `frontend`, `api`, each over
  `tools`.
- Another daemon's tool has none of these here: its files and container are on the other daemon.

### memory-usage, disk-usage

```bash
diverge run tools memory-usage '{"tool":{"template":"<id>","owner":"template"}}'         # {"usage":{"bytes":183500800}}
diverge run tools disk-usage   '{"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}}}'
```

- One poll each: the provider's reading of the tool's container right now, in bytes. `memory-usage` is the
  memory it holds; `disk-usage` is what it has written to its own disk, without its image or its mounted
  volumes.
- **Unlike every leaf above, these deploy nothing.** A tool with no container running answers
  `"not_deployed"`, and a poll neither holds a container up nor counts as use of it.
- `"unsupported"`: the provider does not measure that number.
- Nothing is stored. A tool that wants history polls and keeps it; give its image the `usage` grant over
  what it should poll, for example `{"agents":{"actions":["usage"],"within":"attached"}}`.
- Grant: `usage` over `tools`.

### frontend and api: two doors into a tool's program

A tool's program is one HTTP server. Two parts of it can be reached from outside, each only if the image's
`DIVERGE.md` declares it:

| | reaches paths beneath | declared by | for | undeclared answers |
|---|---|---|---|---|
| `frontend` | `/frontend` | `"frontend": true` | pages a person looks at | `"no_frontend"` |
| `api` | `/api` | `"api": true` | plain HTTP, for a caller that already knows the program's protocol | `"no_api"` |

They work the same way. One command is one HTTP request:

- **BODY** carries the request's head: the tool, `method`, `path` and `headers`, a list of
  `[name, value]` pairs. There are no flags for these.
- **The request's body is the command's stdin**, sent as it is read. Use `</dev/null` for none.
- **The answer's head** is one JSON line on **stderr**: `{"head":{"status":…,"headers":[…]}}`. **Its body**
  is raw on **stdout**. Exit `0` for a whole response.
- **A `101` answer** switches protocols: from then on stdin is sent to the program and what the program
  sends comes out on stdout, both ways at once, until either side ends.
- A refusal is one JSON line on stderr and exit `1`: `"not_found"`, `"forbidden"`, `"no_frontend"` or
  `"no_api"`, `{"error":…}`.
- Each deploys a tool that is down and holds it up while the request is in progress. Neither makes the
  tool active.
- An agent has neither. Another daemon's tool has neither here.
- Of the examples, `chat` and `human-desk` have a frontend, and `human-desk` has an API.

**Who is calling.** Any requester the grants reach may call either: an account, an agent's container, a
tool's container. The daemon sets one header on the request, `diverge.network`, replacing any the caller
sent, whose value is JSON saying who it is:

```json
{"kind":"client","identity":{"issuer":"…","subject":"…"},"scope":"<uuid>"}
{"kind":"agent","image":{…},"template":"<id>","index":3,"name":"echo"}
{"kind":"tool","tool":{"kind":"tool","image":{…},"template":"<id>","owner":"template"},"scope":"<uuid>"}
```

- A `client`'s and a `tool`'s `scope` is new for each request; an `agent` has none and is the same caller
  as on its MCP calls.
- `name` is absent where the agent has none. A program decides for itself whom it serves: `chat`'s
  frontend refuses a caller that is not a `client`.
- A fourth form, `{"kind":"public","scope":"<uuid>"}`, is a request that came through a public URL: see
  `expose` below.

### expose: a public URL for a tool's frontend or API

A tool can be reached from outside Diverge, by anyone with the URL, through a provider that has `expose`
turned on (`diverge-config`). You say what to expose with an `expose` list on the **tool template**; the
daemon does the rest.

```json
"expose": [
  {"door": "frontend"},
  {"door": "api", "provider": {"issuer": "…", "subject": "ronald.provider"}, "path": "bot"}
]
```

| member | meaning |
|---|---|
| `door` | `"frontend"` or `"api"`. The image's `DIVERGE.md` must declare that door, or every request is refused. |
| `provider` | optional: the provider that serves the URL. Absent, the daemon picks once: the tool's own provider if it exposes, else one at random among the connected providers that do. It keeps that pick while the provider stays connected; if the provider goes, or the daemon restarts, it picks again and the URL changes. Name the provider when the URL must not move. |
| `path` | optional: the last part of the URL (letters, digits, `-`, `.`, `_`, `~`; one segment). Absent, the daemon derives a fixed 32-character one from the tool (its template and its owner), the same after every restart. |

- `expose` is part of the template, so part of its id, and cannot be changed: another list is another
  template. It is the same member whether you create the template or an agent's image declares it.
- The URL is `<the provider's URL for this daemon>/<path>`, and everything beneath it. `tools get` and
  `tools list` show it: each tool has `exposures`, one per entry, with `door`, `provider`, `path`, and either
  `url` or `closed` (a sentence saying why it is not open).
- **The exposure does not depend on the tool running.** A request to the URL starts the tool if it is down,
  exactly as a `frontend` or `api` request through the daemon does, and holds it up while the request lasts.
- **The program sees the caller `{"kind":"public","scope":"<uuid>"}`** in the `diverge.network` header. No
  grant is checked for the public: anyone with the URL gets through, and the program must decide what the
  public may do. Refuse it by default and allow only what you mean to publish.
- **An exposure lasts as long as its tool exists**: while an agent has it, declared or listed, or a connect
  is open on it. If it closes (the provider disconnects), the daemon opens it again as soon as it can, and
  `get` shows `closed` meanwhile. Another daemon's tool exposes nothing here.
- **No two exposures may be at the same place.** Two entries conflict when they have the same `path` and
  either name the same provider or at least one names none. This holds across every tool that exists. An
  `agents edit` that would conflict fails for that entry, and an agent's registration that would conflict is
  refused. A tool nothing has any more holds no place.
- A named `path` on a template whose image says `scope: "instance"` can be open for one agent's tool only;
  a second agent's tool of that template conflicts. Leave `path` out on a template more than one agent will
  have.
- **A tool that is not exposed counts as failed.**
  - Adding a tool with `agents edit` fails for that entry unless every exposure opens (a provider that
    exposes must be connected at that moment).
  - An agent's registration is refused if a tool it declares has an exposure that does not open.
  - A tool's container is not started while any of its exposures is closed, and an agent's start fails if
    any tool it has has a closed exposure.
  - A tool already running when its exposure closes keeps running, and running agents keep using it. Only
    new starts fail until the exposure is open again.
  - After the daemon restarts, tools that expose, and the agents that use them, cannot start until a
    provider that exposes has connected.
- A tool finds its own URL with a `get` of itself: its program is told its template id and its owner when it
  registers, and declares `{"tools":{"actions":["get"],"within":"self"}}` to be allowed to.
- Requests through an exposure go: caller, provider, daemon, the tool's provider, tool. The daemon must be
  connected to the exposing provider for the URL to work.

## The example tools

Each is an image under `diverge-examples/` with a `DIVERGE.md` (read it with `diverge run images read --info`). All take
`arguments: {}`. Details and the exact MCP tools of each are in
[references/example-tools.md](references/example-tools.md).

| example | what it is | what its `DIVERGE.md` says it is | its server names itself |
|---|---|---|---|
| `courier` | an inbox between agents; notifies the recipient by messaging it | tool, `eager`, `template` | `courier` |
| `taskboard` | a shared board of tasks agents post, claim and complete | tool, `eager`, `template` | `taskboard` |
| `memory` | an agent's notebook: remember, recall, forget | tool, `lazy`, `instance` | `memory` |
| `alarm` | an agent sets alarms that message it later (once or cron) | tool, `eager`, `template` | `alarm` |
| `chat` | a person chats with the agent that has it through the tool's frontend | tool, `eager`, `instance`, has a frontend | `chat` |
| `human-desk` | the page a person answers as the `human` agent at | tool, `eager`, `instance`, has a frontend and an API | `human-desk` |
| `human` | not a tool: an **agent** image with no model (`diverge-examples/agents/human`), answered by a person at its `human-desk` | agent | |

## Pitfalls

- A tool template alone does nothing: no tool exists until an agent declares it or lists it.
- There is no way to keep a tool, or its `instance` data, without an agent having it (or a connect open on
  it). Take a tool from its last agent and it is gone, with its `instance` database.
- **A tool's MCP server must name itself.** A server with no `serverInfo.name` fails the tool's start.
- The names an agent's prompt relies on are `<the tool server's name>_<tool>`. They do not come from the
  template's id, and not from anything you name on the daemon.
- A changed argument in a declared dependency is a new tool with empty `instance` and `template` data; the
  old tool is deleted when nothing has it.
- Deleting order: take the tool from every agent (and stop declaring it) → delete the tool template. The
  template's delete answers `"in_use"` until no tool is made from it.
- `tools connect call-tool` uses the tool's own names; `agents connect call-tool` uses prefixed names.
  Mixing them gives an MCP error, not a Diverge one.
- `tools connect` on a template nobody has answers `"not_found"`: it does not start a tool for you.
- The first message to an agent with tools can fail while they are still deploying ("connection ended
  before the channel answered"). Send it again.
- `"forbidden"` as an edit's `reason` means no single grant reaches both that template and that agent. Two
  grants, one over each, allow nothing. See `diverge-access`.

## Reference files

- [references/tools-in-detail.md](references/tools-in-detail.md) — the template members, owners, the list
  item and its filters, databases, lifetimes and deleting.
- [references/answers.md](references/answers.md) — every leaf with its body and answers, and the grant each
  takes.
- [references/example-tools.md](references/example-tools.md) — the example tools' MCP tools, permissions and
  worked setups.

## Not verified

- `tools terminal`, `frontend`, `api` and the container leaves were not run live while writing this;
  behaviour is from the CLI, SDK and daemon source.
- Giving an agent another daemon's tool was not run live between two daemons.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
