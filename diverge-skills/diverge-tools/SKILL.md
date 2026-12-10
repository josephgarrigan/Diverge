---
name: diverge-tools
description: Diverge tools (MCP-server containers served to agents) through `diverge run standalone-tools` and `diverge run dependency-tools` — standalone tool templates (`standalone-tools templates create|get|list|delete|tag|untag`, `extra_memory`, `extra_disk`, the required `arguments` choice on `get` and `list`), standalone tools (`standalone-tools create|get|list|edit|delete|tag|untag`), attaching and detaching a tool to one agent or to an agent template (`attach-agent-instance`, `attach-agent-template`, `detach-agent-instance`, `detach-agent-template`), dependency tools an agent's image declares (the tool image's `mode` lazy or eager and `scope` instance or template, owner; `dependency-tools get|list|tag|untag`), how an agent sees a tool's MCP tools (name prefixes), `standalone-tools connect list-tools|call-tool|list-resources|read-resource`, tool logs, a tool's permissions, and tool files/exec/terminal/frontend/api (`filetree|download|upload|transfer|exec|terminal|frontend|api` in both families; `frontend` is a website for people, `api` is plain HTTP for a caller that knows the protocol; both are a tool's alone). Load it when asked to give an agent a tool, make, attach, detach, inspect, debug or delete a tool, or work with the example tools courier, taskboard, memory, alarm, chat.
---

# Diverge tools

A **tool** is a container running an MCP server. The daemon runs it and serves its MCP tools and resources
to agents: an agent's program sees one merged tool list, and the daemon routes each call to the container
that serves it. A tool never calls an agent's tools; it may ask the daemon for things (for example to message
an agent) within the permissions its own program declares.

There are three kinds of tool on a daemon. They are separate families: a request of one family never finds a tool of another.

| kind | made by | lives | commands |
|---|---|---|---|
| **standalone tool** | you: a tool template of a tool image, then `standalone-tools create`, then an attach | a record until deleted; one container however many agents it is attached to | `diverge run standalone-tools …` |
| **dependency tool** | the agent's image: its program declares a dependency template of a tool image when its container registers, and the daemon deploys it | deployed when its agent's container starts or by the first thing that uses it; undeployed `idle_seconds` after nothing holds it. eager: held as well while any agent is attached. Either one per agent, or one for all. Which of these is the tool image's own `mode` and `scope` | `diverge run dependency-tools …` (inspect only; nothing here makes one) |
| **connected standalone tool** | you: a record here pointing at a standalone tool on another daemon | a record here; the container is the other daemon's | `diverge run connected-standalone-tools …` — see `diverge-daemons` |

Every command is `diverge run <family> <leaf> '<JSON body>'`, one compact JSON line per answer. Run
`<leaf> request-schema` / `<leaf> response-schema` for exact shapes. Every body may carry `relay`
(`diverge-daemons`). Agents and agent templates are in `diverge-agents`; images and each image's
`DIVERGE.md` are in `diverge-images`.

There is one kind of tool **image**: its `DIVERGE.md` says `"type":"tool"`. Any tool image can become a
standalone tool (a tool template of it) or a dependency tool (an agent declares it), and the same image can
be both at once. The image states a `mode` and a `scope`: `mode` applies either way; `scope` applies only
when the image is a dependency, and a standalone tool ignores it.

## Naming a tool

- Standalone tool, `"tool": <reference>`: `{"name":"chat"}` (optional name; unique across standalone **and**
  connected tools together; a tool and an agent may share a name) or `{"template":"<tool template id>","index":2}`
  (its number among all tools ever made from that template; always works, never reused).
- Dependency tool, `"dependency": {"template":"<dependency template id>","owner":<owner>}` where owner is
  `{"agent":{"name":"alice"}}`, `{"agent":{"template":"<agent template id>","index":1}}`,
  or the string `"template"`.
- Agents are named as in `diverge-agents`: `{"name":…}` or `{"template":…,"index":…}`.

## Standalone tools: the whole path

```bash
# 1. a tool template (type "tool"); answers {"created":"<id>"} or {"exists":"<id>"}
TPL="$(diverge run standalone-tools templates create --jq '.created // .exists' '{
  "type": "tool",
  "image": {"digest": "sha256:…", "references": [{"registry": "docker.io", "name": "diverge-local/chat"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}' | tr -d '"')"

# 2. a tool from it; nothing runs yet
diverge run standalone-tools create "{\"template\":\"$TPL\",\"name\":\"chat\"}"          # "created"

# 3. attach it: to one agent, or to every agent of an agent template
diverge run standalone-tools attach-agent-instance '{"tool":{"name":"chat"},"agent":{"name":"echo"}}'   # "attached"
diverge run standalone-tools attach-agent-template '{"tool":{"name":"chat"},"template":"<agent template id>"}'

# 4. see it as the agent sees it
diverge run agents connect list-tools '{"agent":{"name":"echo"}}'
```

### Tool templates

The same shape as an agent template (`image`, `extra_memory` and `extra_disk` in bytes, `arguments`, and
optionally `provider` with its `volume_mounts` (never a provider alone), `fuse_file_mounts` and
`fuse_directory_mounts`, which every tool made from the template gets and whose volumes the template holds
until it is deleted; id = SHA-256 of the canonical JSON; image references not in the hash;
cannot be edited) with two differences:

- `"type":"tool"`. Agent templates and tool templates are two namespaces; an id of
  one is not found by the other family.
- Optionally `expose`, a list of public URLs for the tool's frontend or API (see `expose` under
  "Files, exec, terminal, frontend, api"). Agent templates have none.

A tool template has these members and no others. It has no `mode`, no `memory`, no `disk` and no
`description`: the image's `DIVERGE.md` states those.

- `extra_memory`, `extra_disk`: what the container gets beyond what its image's document says it needs.
  The container's limit is the sum: the image's `memory` plus `extra_memory`, the image's `disk` plus
  `extra_disk`. `0` is what the image needs and no more.
- The image must be a tool image (`"type":"tool"`). `templates create` does not read the image; a template of
  an agent image is refused when a tool is created from it.

A tool's container is **deployed** by the first thing that uses it, the start of an agent it is served to
among them, and **undeployed** `idle_seconds` (default 10) after the last thing holding it lets go. The rule is the same for every tool, standalone,
connected or dependency. What **holds** a tool:

1. An agent it is served to is **starting** (from its registration on), has **a message on its way** into
   it, or is **active**. A deployed agent that is none of the three holds nothing. Served means attached to
   the agent or its template, or, for a dependency tool, declared by the agent's latest registration. An
   agent's start deploys every tool it is served, all together, and **fails if any one cannot be
   deployed**; a message for an agent that is already up first brings back any that went down, and fails if
   one cannot be brought back.
2. An MCP exchange in flight into it: a call, a read, a tools list or a resources list.
3. An open `standalone-tools connect` scope, with or without an exchange in flight.
4. A `filetree` watch, a `download`, an `upload` or a `transfer` in progress.
5. An `exec` in progress, or an open `terminal`.
6. A `frontend` or an `api` request in progress.
7. Any scope the tool's own program has open on its daemon connection, an endless stream included. A tool
   that wants to go idle closes its streams.
8. `eager` only: any agent attached to it, running or not.

Rules 2 to 6 also deploy a tool that is not running. None of the eight makes a tool **active**: a tool is
active only while a tool call or a resource read it was asked is unanswered. Every hold ending starts the
idle countdown from that moment.

The image's `mode`, stated in its `DIVERGE.md`, decides only rule 8:

- `lazy`: an attachment alone holds nothing.
- `eager`: an attachment holds it, to any agent or template, whether or not an agent runs. It is started at
  the first attach, started again if its container ends while attached, and started at daemon boot. Once
  nothing is attached it is held and undeployed exactly as a lazy tool is. An image says this when its tool
  holds live state between calls (open sockets, timers).

`arguments` is whatever the image's `DIVERGE.md` schema says; the example tools all take `{}`. A credential
an image needs is a member of them.

| command | body | answers |
|---|---|---|
| `standalone-tools templates create` | the template | `{"created":"<id>"}`, `{"exists":"<id>"}` |
| `standalone-tools templates get` | `{"id":"<id>","arguments":false}` | `{"found":{id, created, creator, tags, template}}`, `"not_found"`, `"forbidden"` |
| `standalone-tools templates list` | `{"arguments":false}`, plus any of `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`, `count` | `{"added":…}` each, then `"listed"` (`--watch` keeps it open) |
| `standalone-tools templates delete` | `{"id":"<id>"}` | `"deleted"`, `"not_found"`, `"in_use"` (a tool was made from it) |
| `standalone-tools templates tag` / `untag` | `{"id":"<id>","tags":[…]}` | `"tagged"` / `"untagged"`, `"not_found"` |

**`arguments` is required on `get` and `list`**, `true` or `false`; a body without it, a bare `list`
included, is refused. `false`: the `template` in the answer has no `arguments`. `true`: it carries them,
which needs the `arguments` grant over the template beside `get` / `list`; a `get` without it answers
`"forbidden"`, and a `list` answers `"forbidden"` unless `arguments` grants reach every template it would
show (kept open with `--watch`, it does not show a later template outside that reach). Arguments carry
credentials: say `false` unless you need them.

### Create, get, list, edit, delete, tag

`standalone-tools create` takes exactly what `agents create` takes: `template` (required), optional `name`,
and the tool's own beside its template's: `provider` (an identity, only when the template names none),
`volume_mounts`, `fuse_file_mounts`, `fuse_directory_mounts`, and `expose`. All of these are added to what the template
says and replace none of it. Mount shapes and rules are the agents' own, a FUSE mount of a volume on another
daemon and the `mount_lost` end included: see the `diverge-agents` skill's `references/mounts.md`. Answers `"created"`, `"in_use"` (the name is a standalone or connected tool's
already), `"forbidden"`, `{"error":…}`. A create runs nothing.

```bash
diverge run standalone-tools get  '{"tool":{"name":"chat"}}'                 # {"found":{…}} | "not_found"
diverge run standalone-tools list '{"attached_agent_instances":["echo"]}'    # {"added":…}… "listed"
diverge run standalone-tools edit '{"tool":{"name":"chat"},"patch":[{"op":"replace","path":"/name","value":"lobby"}]}'
diverge run standalone-tools tag  '{"tool":{"name":"chat"},"tags":["ui"]}'   # "tagged"
diverge run standalone-tools untag '{"tool":{"name":"chat"},"tags":["ui"]}'  # "untagged"
diverge run standalone-tools delete '{"tool":{"name":"chat"}}'               # "deleted" | "not_found" | "attached"
```

- A list item carries `name`, `template`, `index`, `mode` (the image's), `provider`, `id` (container id while it runs),
  `creator`, `created`, `active`, `last_active`, `deployed`, `last_deployed`, `attached_agent_instances`,
  `attached_agent_templates`, `permissions`, `tags`, `exposures`. Filters: `names`, `templates`, `creators`, `modes`,
  `active`, `deployed`, `attached_agent_instances` (agent names; attached to every one),
  `attached_agent_templates`, `all_tags`, `any_tags`, `created_from`, `created_to`, `count`.
- `edit` is a JSON Patch over the tool's own `name`, `provider`, `volume_mounts`, `fuse_file_mounts`,
  `fuse_directory_mounts`, `expose`; nothing its template names can be edited. `/expose` may be changed
  while the tool runs. `provider` can be set, changed or
  cleared only when the template names none.
  Answers `"edited"`, `"not_found"`, `"in_use"`, `"active"`. While the container runs, only FUSE
  mounts appended are accepted; anything else is `"active"`. An eager tool that is attached is always
  running, so detach it and wait until nothing holds it and `idle_seconds` have passed before any other edit.
- `delete` answers `"attached"` while the tool is attached to any agent or agent template: detach it
  everywhere first (`get` lists where). Delete is irreversible; the name is free afterwards.

### Attach and detach

| command | body | answers |
|---|---|---|
| `standalone-tools attach-agent-instance` | `{"tool":<ref>,"agent":<ref>}` | `"attached"`, `"no_tool"`, `"no_agent"` |
| `standalone-tools detach-agent-instance` | `{"tool":<ref>,"agent":<ref>}` | `"detached"`, `"no_tool"`, `"no_agent"` |
| `standalone-tools attach-agent-template` | `{"tool":<ref>,"template":"<agent template id>"}` | `"attached"`, `"no_tool"`, `"no_template"` |
| `standalone-tools detach-agent-template` | `{"tool":<ref>,"template":"<agent template id>"}` | `"detached"`, `"no_tool"`, `"no_template"` |

- Idempotent: attaching twice, or detaching what is not attached, is not a failure.
- Takes effect at once, on a running agent too: its tool list changes immediately and the agent is told so.
  A call already in flight is still answered.
- A template attach covers every agent of that template, those already made and those made later.
- An agent attached both directly and through its template has the tool once. Each attachment is removed
  the way it was made: a `detach-agent-instance` leaves a template attachment in place, and the reverse.
- One container serves every agent the tool is attached to. The tool tells callers apart by the caller the
  daemon attests on each request, never by what the caller claims.
- Grants: `attach` / `detach` over the tool, plus `edit` over the agent (instance) or `attach` over the agent
  template (template).

## Dependency tools

A dependency tool is declared by the **agent's program**, not by you and not by the agent template's own
members. For the agent-loop images in this repository the declaration is the agent template's
`arguments.dependencies`: a list of dependency templates, each deployed by the daemon when the agent's
container registers, before the agent's first turn.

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

A declaration states neither `mode` nor `scope`: the tool image's own `DIVERGE.md` does. Here the `memory`
image says `"mode":"lazy","scope":"instance"` and the `courier` image says `"mode":"eager","scope":"template"`.

| the tool image says | lives | owner |
|---|---|---|
| `lazy`, `scope: "instance"` | deployed when the agent's container starts, or by the first thing that uses it; then held and undeployed as any tool | that agent |
| `lazy`, `scope: "template"` | one container for every agent that declares it, from any agent template; deployed when any of them starts, or by the first thing that uses it; undeployed once nothing holds it | nobody (`"template"`) |
| `eager`, `scope: "instance"` | held as well while its agent declares it | that agent |
| `eager`, `scope: "template"` | one for every agent that declares it, from any agent template; held as well while any declares it | nobody (`"template"`) |

`scope` decides how far the **container** is shared, not the data. Every dependency tool reaches the
same three databases (`instance`, `template`, `image`, one loopback port each; see `postgres` in `diverge-storage`):
`template` is shared by every tool of the same dependency template across all agents, and `image` by
every tool of the same image. A `template` tool has no `instance` database.

- The dependency template's **id** is the SHA-256 of its canonical JSON. The same
  declaration under the same owner is the same tool, joined and not made again. Change any member and it is
  a different tool, with different `instance` and `template` databases.
- The image must be a tool image (`"type":"tool"`). A declaration of an agent image fails the
  registration.
- `extra_memory` and `extra_disk` are what the tool's container gets beyond what its image's document says
  it needs: the limit is the sum, and `0` is what the image needs and no more.
- A declaration whose tool image says `"mode":"lazy"` and `"scope":"instance"` may also mount the agent's own paths live: `agent_fuse_file_mounts` /
  `agent_fuse_directory_mounts`, each `{"agent_path":[…],"tool_path":[…]}`. No other dependency mounts anything of an agent's; a declaration that names an agent mount of an image of any other mode or scope is refused.
- A declaration of **any** mode and scope may name the provider the tool runs on and volumes it mounts,
  with the same members an agent or tool template uses: `provider` (`{"identity":{…},"volume_mounts":[…]}`,
  never a provider alone) and `fuse_file_mounts` / `fuse_directory_mounts` of any provider's volume. They are
  checked when the agent registers: an unknown provider or a volume that does not exist fails the agent's
  start. No `mount` grant is needed. While some agent's latest registration declares the tool, those volumes
  (and that provider) answer `"in_use"` to a delete; they are freed when every such agent is deleted or
  registers again without declaring it.
- Every registration **resets** what the agent depends on to exactly what it declared then. An eager tool no
  agent declares any more is undeployed once nothing else holds it and `idle_seconds` have passed; its record
  and its databases stay.
- An `instance` tool has its own idle time. It can go down while its agent's container is up and idle, and
  the next message for the agent brings it back before it is delivered.
- An `instance` tool that mounts its agent's files needs the agent's container: deploying it starts that
  container if it is down, it holds that container up for as long as it is up itself, it goes down when
  that container does, and a mount that is lost fails it. One with no mounts is deployed alone.
- A tool that will not deploy fails the agent's start, whatever its kind: a dependency of either scope and
  mode, an attached standalone tool, a connected tool. The message (or the file operation or connect that
  asked for the start) answers `{"error":…}` and the agent's log keeps an `error` naming the tool.
- An instance tool is deleted with its agent. A template-scoped tool's record goes when no agent is
  attached to it and its dependency template has no `template` compartment, which is made only by a
  connection to that database. Where the compartment exists, the record goes only when the compartment is
  deleted (`postgres compartments delete`, in `diverge-storage`), which removes every tool of that
  template.
- A tool declares no dependencies of its own.

```bash
diverge run dependency-tools list '{"arguments":false}'             # {"added":…}… "listed"
diverge run dependency-tools list '{"arguments":false,"modes":["eager"],"in_use":true}'
diverge run dependency-tools get '{"dependency":{"template":"<id>","owner":"template"},"arguments":false}'
diverge run dependency-tools tag '{"dependency":{"template":"<id>","owner":{"agent":{"name":"echo"}}},"tags":["keep"]}'
diverge run dependency-tools untag '{"dependency":{"template":"<id>","owner":"template"},"tags":["keep"]}'
```

There is no `dependency-tools delete`. List item fields and filters are in
[references/dependency-tools.md](references/dependency-tools.md).

## How an agent sees a tool's MCP tools

The agent's program sees one MCP server. Every tool in it is exposed as `<prefix>_<tool name>`, and a call
is routed by the text before the first `_`:

| served tool | prefix |
|---|---|
| named standalone or connected tool | its name folded to `[a-z0-9-]`: lowercased, every other run of characters one `-` (`"My Notes"` → `my-notes`) |
| unnamed standalone tool | first 8 hex characters of its tool template id, `-`, its index (`3fa9c2d1-1`) |
| unnamed connected tool | `connected-<daemon record id>-<index>` |
| dependency tool | first 8 hex characters of its dependency template id (`b6dd4f61`) |

- Two tools folding to the same prefix: the later one gets `name-2`, `name-3`, …. Direct attachments come
  first in attach order, then the template's, so prefixes are stable from run to run.
- Example: standalone tool `lobby` running the chat image exposes `lobby_read_messages` and
  `lobby_send_message`. The memory image, a dependency, exposes `b6dd4f61_remember` and so on.
- Renaming a standalone tool changes its prefix, and so the names an agent's prompt may rely on.
- Resources are not renamed: a read is by URI.
- Each listed tool, resource and result carries who serves it under `_meta` → `diverge.network`:
  `{"kind":"created"|"connected"|"dependency","image":…,"template":…}`. Each request reaching a tool carries
  the caller there the same way: `{"kind":"agent",…}` or `{"kind":"client",…}`. The daemon sets these; values
  sent from outside are replaced.

To see exactly what an agent has, list as the agent: `diverge run agents connect list-tools '{"agent":…}'`.

## `standalone-tools connect`: MCP straight into one tool

This is the scope another daemon uses to reach a tool here (a connected standalone tool there). From the
CLI it runs one MCP exchange against the tool's own server, unprefixed, as the client:

```bash
diverge run standalone-tools connect list-tools     '{"tool":{"name":"chat"}}'
diverge run standalone-tools connect call-tool --name send_message --arguments '{"text":"hi"}' '{"tool":{"name":"chat"}}'
diverge run standalone-tools connect list-resources '{"tool":{"name":"chat"}}'
diverge run standalone-tools connect read-resource --uri '<uri>' '{"tool":{"name":"chat"}}'
```

- Starts the tool's container if it is down and holds it while the exchange runs. Prints the MCP result's
  JSON; `--cursor` pages the two lists. Cannot be opened → `"not_found"`, `"forbidden"`, `{"error":…}`.
- Names here are the tool's own (`send_message`), not the prefixed names an agent sees.
- The tool sees the caller as `kind: client` (your account's identity), not as an agent. A tool may refuse
  that: the MCP tools of `chat` are for agents only and refuse a client over a connect. To call a tool
  **as an agent**, use `diverge run agents connect call-tool` with the prefixed name.
- The wire's fifth exchange, the notifications stream, is not carried by the CLI. Notifications a tool sent
  are in its log.
- Needs the `connect` grant over the tool. There is no `dependency-tools connect`: reach a dependency tool
  through its agent.

## Tool logs

The daemon keeps a log per tool of every call and read it routed into it. Read it with the root `logs`
command (`diverge-logs` has every filter):

```bash
diverge run logs '{"of":{"type":"standalone_tool","name":"chat"}}'
diverge run logs '{"of":{"type":"dependency_tool","template":"<id>","owner":"template"},"include":["call_error"]}'
diverge run logs '{"of":{"type":"standalone_tool","name":"chat"},"watch":true}'
```

Item types: the lifecycle `deployed`, `active`, `inactive`, `undeployed` (as for an agent; a tool is
`active` while a call or read is in flight); `call` then `call_result`, `call_error` or `call_interrupted`;
`read` then `read_result`, `read_error` or `read_interrupted`; `notification`; `error`; `command`. Each call
records the caller the daemon attested. A dependency tool's log is readable whether or not it runs. Needs the
`logs` grant over the tool.

## A tool's permissions

A tool's program declares, each time its container starts, what it may ask of the daemon: a list of grants.
For every kind a grant reaches `"any"`, exactly the records it lists, or by tags, and never two of those in
one grant. Over agents there are two words more: `"attached"` (the agents attached to this tool, or for a
dependency the agents that declare it) and `"never_active"` (agents that have never run). `"attached"` over
a tool kind reaches nothing for a tool: that direction is an agent's (see `diverge-agents`).
`"attached"` over `agents_templates` reaches the template of every agent attached to this tool, and every
agent template a standalone tool is attached to:
`[{"agents_templates":{"actions":["get","arguments"],"within":"attached"}}]`.
Example, the alarm tool: `[{"agents":{"actions":["message"],"within":"attached"}}]`.
Tagging grants take the same reaches, `"attached"` included, and name the tags they may touch:
`[{"agents":{"actions":["tag","untag"],"within":"attached","tags":["at:hall"]}}]`.

- A list names records by what names each once and for all: `{"agents":[{"template":"<id>","index":<n>}, …]}`,
  `{"ids":["<daemon id>"]}` for remote daemons, `{"volumes":[{"provider":…,"name":…}]}`, and so on. The member
  for each kind is in the `diverge-access` skill's grants reference.
- A list is never fixed in the image. It is for a tool whose arguments name records: the program declares the
  records its arguments gave it, so the list differs from one tool to the next.
- "These records, or anything tagged so" is two grants.

- You do not set these; the image does. They are reported as `permissions` on the tool's list item after its
  first start (absent before, or when it declares none).
- The daemon holds the tool to exactly those. A tool that messages an agent it is not attached to is
  refused. An action held only within `"attached"` is held at all only while an agent is attached.
- No request is closed to a tool's container as such. With the grant, it may use another tool's `frontend`
  and `api` and `standalone-tools connect`; the tool reached is told the caller is this tool.
- The program is told which record it is when it registers: its template's id and, for a standalone tool,
  its own `index`; for a dependency tool, its `owner` (`"template"`, or `{"agent":{"template":…,"index":…}}`).
- A tool reaches its own record with `"within":"self"`, over `standalone_tools` for a standalone tool and
  over `dependency_tools` for a dependency tool: `{"standalone_tools":{"actions":["get"],"within":"self"}}`.
  `"attached"` never includes the tool itself.
- Every request a tool puts to the daemon is kept in the tool's own log as a `command` item: the request's
  path and body and `allowed` (`false` exactly when the daemon answered `forbidden`). Read these to see why a
  tool could not reach an agent.

## Files, exec, terminal, frontend, api

Both families have the six file, `exec` and `terminal` leaves agents have, with the same flags and answers
(see `diverge-agents` for the full description), and two leaves that are a tool's alone: `frontend` and
`api`. Only the reference member differs between the families: `"tool":<ref>` for standalone,
`"dependency":{"template":…,"owner":…}` for dependency tools.

```bash
diverge run standalone-tools filetree '{"tool":{"name":"chat"}}'                       # --watch for changes
diverge run standalone-tools download --path ./db.bak '{"tool":{"name":"chat"},"path":["data","db.bak"]}'
diverge run standalone-tools upload --path ./seed.json '{"kind":"file","tool":{"name":"chat"},"path":["data","seed.json"]}'
diverge run standalone-tools transfer '{"tool":{"name":"chat"},"path":["data"],"to":{"agent":{"name":"echo"},"path":["import"]}}'
diverge run standalone-tools exec --raw '{"tool":{"name":"chat"},"argv":["ls","-la","/"]}'
diverge run standalone-tools terminal '{"tool":{"name":"chat"},"cols":120,"rows":40}'
diverge run standalone-tools frontend '{"tool":{"name":"chat"},"method":"GET","path":"/frontend/","headers":[]}' </dev/null
echo '{"q":"hello"}' | diverge run standalone-tools api '{"tool":{"name":"search"},"method":"POST","path":"/api/query","headers":[["Content-Type","application/json"]]}'

diverge run dependency-tools api '{"dependency":{"template":"<id>","owner":"template"},"method":"GET","path":"/api/status","headers":[]}' </dev/null
diverge run dependency-tools exec --raw '{"dependency":{"template":"<id>","owner":"template"},"argv":["env"]}'
diverge run dependency-tools download --path ./out '{"dependency":{"template":"<id>","owner":{"agent":{"name":"echo"}}},"path":["data"]}'
```

What happens when the container is not running:

| | container not running |
|---|---|
| standalone tool | **deployed** for the operation and held up while it runs; undeployed `idle_seconds` after nothing holds it |
| dependency tool | **deployed** for the operation and held up while it runs, the same. One that mounts its agent's files brings its agent's container up with it; if that agent, started, no longer declares the tool, the answer is `"not_found"` (`"no_destination"` as a transfer destination). |

- Grants: `download`, `upload`, `transfer`, `filetree`, `exec` (also `terminal`), `frontend`, `api`, each over
  the tool. For dependency tools the grant is over `dependency_tools`.
- A connected standalone tool's files and container are on the other daemon: none of these leaves find it.

### memory-usage, disk-usage

```bash
diverge run standalone-tools memory-usage '{"tool":{"name":"notebook"}}'                                # {"usage":{"bytes":183500800}}
diverge run standalone-tools disk-usage   '{"tool":{"name":"notebook"}}'
diverge run dependency-tools memory-usage '{"dependency":{"template":"<id>","owner":"template"}}'
diverge run connected-standalone-tools disk-usage '{"tool":{"name":"notes"}}'
```

- One poll each: the provider's reading of the tool's container right now, in bytes. `memory-usage` is the
  memory it holds; `disk-usage` is what it has written to its own disk, without its image or its mounted
  volumes.
- **Unlike every leaf above, these deploy nothing.** A tool with no container running answers
  `"not_deployed"`, and a poll neither holds a container up nor counts as use of it.
- `"unsupported"`: the provider does not measure that number.
- A connected standalone tool is asked of the daemon that owns it, so `"not_deployed"`, `"not_found"` and
  `"forbidden"` there are that daemon's answers about its own tool and about this daemon's account.
- Nothing is stored. A tool that wants history polls and keeps it; give its image the `usage` grant over
  what it should poll, for example `{"agents":{"actions":["usage"],"within":"attached"}}`.
- Grant: `usage`, over `standalone_tools`, `dependency_tools` or `connected_standalone_tools`.

### frontend and api: two doors into a tool's program

A tool's program is one HTTP server. Two parts of it can be reached from outside, each only if the image's
`DIVERGE.md` declares it:

| | reaches paths beneath | declared by | for | undeclared answers |
|---|---|---|---|---|
| `frontend` | `/frontend` | `"frontend": true` | pages a person looks at | `"no_frontend"` |
| `api` | `/api` | `"api": true` | plain HTTP, for a caller that already knows the program's protocol | `"no_api"` |

They work the same way. One command is one HTTP request:

- **BODY** carries the request's head: the reference, `method`, `path` and `headers`, a list of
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
- An agent has neither. A connected tool's are the other daemon's.
- Of the examples, `chat` and `human-desk` have a frontend, and `human-desk` has an API.

**Who is calling.** Any requester the grants reach may call either: an account, an agent's container, a
tool's container. The daemon sets one header on the request, `diverge.network`, replacing any the caller
sent, whose value is JSON saying who it is:

```json
{"kind":"client","identity":{"issuer":"…","subject":"…"},"scope":"<uuid>"}
{"kind":"agent","image":{…},"template":"<id>","index":3,"name":"echo"}
{"kind":"tool","tool":{"kind":"created","image":{…},"template":"<id>","index":1,"name":"chat"},"scope":"<uuid>"}
{"kind":"tool","tool":{"kind":"dependency","image":{…},"template":"<id>","owner":"template"},"scope":"<uuid>"}
```

- A `client`'s and a `tool`'s `scope` is new for each request; an `agent` has none and is the same caller
  as on its MCP calls.
- `name` is absent where the record has none. A program decides for itself whom it serves: `chat`'s
  frontend refuses a caller that is not a `client`.
- A fourth form, `{"kind":"public","scope":"<uuid>"}`, is a request that came through a public URL: see
  `expose` below.

### expose: a public URL for a tool's frontend or API

A tool can be reached from outside Diverge, by anyone with the URL, through a provider that has `expose`
turned on (`diverge-config`). You say what to expose with an `expose` list; the daemon does the rest.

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
| `path` | optional: the last part of the URL (letters, digits, `-`, `.`, `_`, `~`; one segment). Absent, the daemon derives a fixed 32-character one from the tool, the same after every restart. |

Where the list goes:

- **A tool template** (`standalone-tools templates create`): every tool made from it is exposed. Part of the
  template's id; cannot be changed.
- **A standalone tool** (`standalone-tools create`, and `edit` at `/expose`): its own, added to its
  template's. An edit of `/expose` is accepted whether the tool is running or not, and refused if the new
  exposures cannot be opened.
- **A dependency template** (an agent's `arguments.dependencies` entry): exposed while some agent currently
  declares it.

What happens:

- The URL is `<the provider's URL for this daemon>/<path>`, and everything beneath it. `get` and `list` show
  it: each tool has `exposures`, one per entry, with `door`, `provider`, `path`, and either `url` or `closed`
  (a sentence saying why it is not open).
- **The exposure does not depend on the tool running.** A request to the URL starts the tool if it is down,
  exactly as a `frontend` or `api` request through the daemon does, and holds it up while the request lasts.
- **The program sees the caller `{"kind":"public","scope":"<uuid>"}`** in the `diverge.network` header. No
  grant is checked for the public: anyone with the URL gets through, and the program must decide what the
  public may do. Refuse it by default and allow only what you mean to publish.
- **An exposure is permanent.** The daemon holds it open for as long as the standalone tool exists, or for
  as long as some agent declares the dependency tool. If it closes (the provider disconnects), the daemon
  opens it again as soon as it can, and `get` shows `closed` meanwhile.
- **No two exposures may be at the same place.** Two entries conflict when they have the same `path` and
  either name the same provider or at least one names none. This holds across every standalone tool and
  every dependency tool an agent currently declares. A create, an edit, or an agent's registration that
  would conflict is refused. A dependency tool nobody declares any more holds nothing, so an agent may swap
  one dependency tool for another at the same path in one registration.
- A named `path` on a tool template means only one tool can ever be made from it; the second create
  conflicts. Leave `path` out on a template that makes more than one tool.
- **A tool that is not exposed counts as failed.**
  - `standalone-tools create` and an edit of `/expose` are refused unless every exposure opens (a provider
    that exposes must be connected at that moment).
  - An agent's registration is refused if a dependency tool it declares has an exposure that does not open.
  - A tool's container is not started while any of its exposures is closed, and an agent's start fails if
    any tool it is served, standalone or dependency, has a closed exposure.
  - A tool already running when its exposure closes keeps running, and running agents keep using it. Only
    new starts fail until the exposure is open again.
  - After the daemon restarts, tools that expose, and the agents that use them, cannot start until a
    provider that exposes has connected.
- A tool finds its own URL with a `get` of itself: its program is told its template id and its index (or
  owner) when it registers, and declares `get` within `"self"` to be allowed to.
- Requests through an exposure go: caller, provider, daemon, the tool's provider, tool. The daemon must be
  connected to the exposing provider for the URL to work.

`dependency-tools get` and `list` take the same required `arguments` member as the template requests
above, judged by the `arguments` grant over `dependency_tools`: with `true` the item's `template` carries the
declared arguments, with `false` it has none.

## The example tools

Each is an image under `diverge-examples/` with a `DIVERGE.md` (read it with `diverge run images read --info`). All take
`arguments: {}`. Details and the exact MCP tools of each are in
[references/example-tools.md](references/example-tools.md).

| example | what it is | what its `DIVERGE.md` says it is |
|---|---|---|
| `courier` | an inbox between agents; notifies the recipient by messaging it | tool, `eager`, `template` |
| `taskboard` | a shared board of tasks agents post, claim and complete | tool, `eager`, `template` |
| `memory` | an agent's notebook: remember, recall, forget | tool, `lazy`, `instance` |
| `alarm` | an agent sets alarms that message it later (once or cron) | tool, `eager`, `template` |
| `chat` | a person chats with attached agents through the tool's frontend | tool, `eager`, `instance`, has a frontend |
| `human-desk` | the page a person answers as the `human` agent at | tool, `eager`, `instance`, has a frontend and an API |
| `human` | not a tool: an **agent** image with no model (`diverge-examples/agents/human`), answered by a person at its `human-desk` | agent |

## Pitfalls

- Creating a standalone tool does nothing for any agent until it is attached.
- Every example is a tool image and can be used either way, but each is written for one: `memory`,
  `courier`, `taskboard` and `alarm` to be declared as dependencies, `chat` to be a standalone tool.
- A standalone-tools request never finds a dependency or connected tool, and the reverse. Pick the family by
  how the tool came to be.
- Deleting order: detach → delete tool → delete tool template. Each earlier step blocks the later one
  (`"attached"`, `"in_use"`).
- `standalone-tools connect call-tool` uses the tool's own names; `agents connect call-tool` uses prefixed
  names. Mixing them gives an MCP error, not a Diverge one.
- The first message to an agent with dependencies can fail while they are still deploying ("connection ended
  before the channel answered"). Send it again.
- `"forbidden"` on an attach may be about the agent (`edit`) or the template (`attach`), not the tool. See
  `diverge-access`.

## Reference files

- [references/dependency-tools.md](references/dependency-tools.md) — the dependency template shape, owners,
  list item fields and filters, lifetimes.
- [references/answers.md](references/answers.md) — every leaf of both families with its body and answers.
- [references/example-tools.md](references/example-tools.md) — the example tools' MCP tools, permissions and
  worked setups.

## Not verified

- `standalone-tools terminal`, `frontend`, `api` and every `dependency-tools` container leaf were not run live while
  writing this; behaviour is from the CLI and SDK source.
- Whether a dependency tool's exposed prefix escalates (`-2`) when two dependency template ids share their
  first 8 characters; the prefix registry is shared, so it should.
- The task brief mentions a `self` permission; no such word exists in the SDK's permission types at this
  commit.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
