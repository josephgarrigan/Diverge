---
name: diverge-tools
description: Diverge tools (MCP-server containers served to agents) through `diverge run tools` — tool templates (`tools templates create|get|list|delete|tag|untag`, `extra_memory`, `extra_disk`, `expose`, the required `arguments` choice on `get` and `list`), how an agent comes to have a tool (its image declares the template, or its record lists it — `diverge run agents attach` and `agents detach`), adding and taking tools while the agent runs, a detach that is all or nothing (`active`), a tool's owner and the image's `mode` (lazy or eager) and `scope` (instance or template), why a tool exists only while something has it, `tools get|list|tag|untag`, how an agent sees a tool's MCP tools (the prefix is the tool server's own name), tool logs, a tool's permissions, and tool files/exec/terminal/frontend/api/usage (`filetree|download|upload|transfer|exec|terminal|frontend|api|memory-usage|disk-usage`; `frontend` is a website for people, `api` is plain HTTP for a caller that knows the protocol; both are a tool's alone). Load it when asked to give an agent a tool, take one away, make a tool template, inspect or debug a tool, or find a tool image to use (the registry's tools, https://diverge.network/registry/tools).
---

# Diverge tools

A **tool** is a container running an MCP server. The civilization runs it and serves its MCP tools and resources
to agents: an agent's program sees one merged tool list, and the civilization routes each call to the container
that serves it. A tool never calls an agent's tools; it may ask the civilization for things (for example to message
an agent) within the permissions its own program declares.

There is **one family of tools**, `diverge run tools …`. Three things to keep straight:

| thing | what it is | made by |
|---|---|---|
| **tool template** | what a tool is made from: an image, its arguments, extra limits, exposures. Named by its id, a hash | you (`tools templates create`), or an agent's image declaring it. Same template, same id, either way |
| **tool** | one tool template under one **owner**. No name, no index | nothing you run. It exists because an agent **has** it |
| **having a tool** | an agent has a tool when its image **declares** the template (a dependency) or its record **lists** the template | the agent's image, or you with `agents attach` |

**No command creates, edits or deletes a tool.** A tool comes to exist when the first agent has it and is
deleted at once when nothing has it any more. To give an agent a tool you change the agent, not the tool.

Every command is `diverge run <family> <leaf> '<JSON body>'`, one compact JSON line per answer. Run
`<leaf> request-schema` / `<leaf> response-schema` for exact shapes. Every body may carry `relay`
(`diverge-civilizations`). Agents and agent templates are in `diverge-agents`; images and each image's
`DIVERGE.md` are in `diverge-images`.

There is one kind of tool **image**: its `DIVERGE.md` says `"type":"tool"`. The image states a `mode` and a
`scope`, and both apply to every tool made from it, however an agent came to have it.

## Naming a tool

`"tool": {"template":"<tool template id>","owner":<owner>}`. The owner is one of:

| owner | when |
|---|---|
| `{"agent":{"name":"alice"}}` or `{"agent":{"template":"<agent template id>","index":1}}` | the image's `scope` is `instance`: one tool per agent, that agent's own |
| `"template"` | the image's `scope` is `template`: one tool for every agent that has the template; nobody's in particular |

- You do not choose the owner. The image's `scope` decides it; you only have to name it correctly.
- A wrong template id, or an owner the template has no tool under, answers `"not_found"`.
- Answers always name an agent owner by template and index (with `name` beside when it has one).
- Agents are named as in `diverge-agents`: `{"name":…}` or `{"template":…,"index":…}`.

## Giving an agent a tool: the whole path

```bash
# 0. the image's latest digest at the registry: {"name":"latest","digest":"sha256:…",…}
curl -s https://registry.diverge.network/namespaces/diverge/repositories/notes/tags/latest

# 1. a tool template; answers {"created":"<id>"} or {"exists":"<id>"}
TPL="$(diverge run tools templates create --jq '.created // .exists' '{
  "image": {"digest": "<that digest>", "references": [{"registry": "registry.diverge.network", "name": "diverge/notes"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}' | tr -d '"')"

# 2. attach it to the agent
diverge run agents attach "{\"agent\":{\"name\":\"echo\"},\"template\":\"$TPL\"}"
#    "attached"

# 3. see it
diverge run agents get '{"agent":{"name":"echo"}}' --jq '.found.tools'          # {"<id>":{}}
diverge run tools list '{"arguments":false,"agents":["echo"]}'                   # {"added":…}… "listed"
diverge run agents connect list-tools '{"agent":{"name":"echo"}}'               # as the agent sees it

# 4. take it away again
diverge run agents detach "{\"agent\":{\"name\":\"echo\"},\"templates\":[\"$TPL\"]}"
```

### The agent's `tools`

An agent's record has `tools`: an object keyed by **tool template id**, each value `{}`.

One tool per template id per agent. `tools` is changed only by `agents attach` and `agents detach`;
`agents create` cannot set it, and an agent template carries no tools. What the agent's image declares is
separate: `agents get` shows it as `dependencies` (a list of template ids), and neither command changes it.

Both commands are allowed whether the agent's container is down, up, or in the middle of a turn.

**Attaching**: `{"agent":<agent>,"template":"<id>"}`, one tool at a time.

- The template must already exist on the civilization, or the answer is `"template_not_found"`. Create it
  first.
- The template is checked as an image's declaration of it is: its image must be a tool image.
- The tool is found or made under the owner the image's `scope` gives it.
- **Agent's container running:** the tool is deployed and waited for, then served to the agent, and the
  agent is told its tool list changed. If the tool cannot be deployed, the answer is `{"error":…}`, the
  attach is undone, and the agent never sees the tool.
- **Agent's container down:** only the record is written. The agent's next start deploys it, and fails if the
  tool cannot start: detach the tool to start the agent without it.
- Attaching a tool the agent already lists answers `"attached"` and does nothing.

**Detaching**: `{"agent":<agent>,"templates":["<id>",…]}`, all of them or none.

- While **this agent** has a tool call or a resource read unanswered in any of them, whether its own program
  made it or it was made as the agent through `agents connect`, the answer is
  `{"active":{"templates":[…]}}`, naming those, and nothing is taken. Wait and ask again.
- Otherwise the agent is served all of them no more, at once, and is told its tool list changed.
- A call the agent makes into one of them while the detach is being made waits for it: it fails if the tool
  was taken, and goes through if it was not.
- If the agent's image also declares the same template, the agent still has the tool and it stays served.
- A tool nothing has any more is deleted at once.
- A template the agent does not list is no failure. An empty list is an `{"error":…}`.

**Grants.** Each takes one grant over tool templates that holds `attach` or `detach` and reaches **both** the
template and the agent, and no grant over the agent itself. A detach is `"forbidden"` whole when any one of
its templates is. See `diverge-access`.

## Tool templates

A tool template is one JSON object:

| member | meaning |
|---|---|
| `image` | `{"digest":…,"references":[…]}`. Must be a tool image (`"type":"tool"` in its `DIVERGE.md`) |
| `extra_memory`, `extra_disk` | bytes, required: what the container gets beyond what its image's document says it needs. The limit is the sum; `0` is what the image needs and no more |
| `arguments` | whatever the image's `DIVERGE.md` schema says; `{}` for an image that takes none. A credential an image takes as an argument is a member of them |
| `expose` | optional: public URLs for the tool's frontend or API (see `expose` below) |

- These members and no others. There is no provider to run on: the civilization chooses one at each start. There is no `type`, no name, no description, no `mode`, no `scope`, no
  `memory` and no `disk`: the image's `DIVERGE.md` states those.
- The **id** is the lowercase hex SHA-256 of the template's canonical JSON (compact, keys sorted, absent
  members omitted, image references dropped). Change any member and it is a different template, so a
  different tool with different data.
- **A template is made two ways and is the same template either way:** `tools templates create`, or an
  agent's image declaring it when its container registers (which makes it if the civilization has none). Creating
  one that exists answers `{"exists":"<id>"}`.
- A template cannot be edited.
- **Nothing cleans a template up.** It stays until you delete it, however it was made. The delete answers
  `"in_use"` while any tool is made from it. Deleting the template is also the only thing that removes its
  `template` database (`diverge-storage`).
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
them, and the civilization makes each template (if it has none), makes or joins each tool, and deploys them
before the agent's first turn. Which templates an image declares is its own, written into its program or
taken from its arguments; its `DIVERGE.md` says. One entry of the list:

```json
{"image": {"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "diverge/notes"}]},
 "extra_memory": 0, "extra_disk": 0, "arguments": {}}
```

- Each entry is a tool template, exactly as `tools templates create` takes one, with the same id.
- **Every registration resets what the agent declares** to exactly the templates it declared then. A tool
  it no longer declares is declared no more. A tool its record **lists** is untouched by a registration, and
  what it declares is untouched by an attach or a detach.
- Declared and listed at once is one tool, served once.
- **A changed argument is a different template, so a different tool.** The old tool is deleted with its
  data when it is no longer declared, unless the agent's record lists it.
- Declaring the same template twice in one list, or an agent image, fails the registration.
- A tool declares no dependencies of its own.

## Mode, scope, owner, lifetime

| the tool image says | one tool per | owner | container |
|---|---|---|---|
| `lazy`, `scope: "instance"` | agent | that agent | deployed when the agent's container starts, or by the first thing that uses it; undeployed when idle |
| `lazy`, `scope: "template"` | tool template | `"template"` | one container for every agent that has it; the same |
| `eager`, `scope: "instance"` | agent | that agent | held up as well for as long as the agent has it |
| `eager`, `scope: "template"` | tool template | `"template"` | one for every agent that has it; held up as well while any has it |

**A tool exists while either of these holds:**

1. an agent's last registration **declared** its template;
2. an agent's record **lists** its template.

When neither holds, the tool is deleted at once. A tool an agent owns (`scope: "instance"`) is deleted with its
own `instance` database. The template stays. **No tool runs without something having it.**

Deleting an agent deletes the tools it owns and any other tool it had that nothing else has. The delete answers `"active"` while such a tool has a call or a read
unanswered.

**Deployed and undeployed.** A tool's container is **deployed** by the first thing that uses it, the start
of an agent that has it among them, and **undeployed** `idle_seconds` (default 10) after the last thing
holding it lets go. What **holds** a tool:

1. An agent that has it is **starting** (from its registration on), has **a message on its way** into it,
   or is **active**. A deployed agent that is none of the three holds nothing. An agent's start deploys
   every tool it has, all together, and **fails if any one cannot be deployed**; a message for an agent that
   is already up first brings back any that went down, and fails if one cannot be brought back.
2. An MCP exchange in flight into it: a call, a read, a tools list or a resources list, from an agent's
   container, or as an agent (`agents connect`).
3. A `filetree` watch, a `download`, an `upload` or a `transfer` in progress.
4. An `exec` in progress, or an open `terminal`.
5. A `frontend` or an `api` request in progress.
6. Any scope the tool's own program has open on its civilization connection, an endless stream included. A tool
   that wants to go idle closes its streams.
7. `eager` only: any agent that has it, running or not.

Rules 2 to 5 also deploy a tool that is not running. None of the seven makes a tool **active**: a tool is active only while a
tool call or a resource read it was asked is unanswered. Every hold ending starts the idle countdown from
that moment. A stream of the tool's notifications is no hold and deploys nothing: it ends with the tool's
container.

**A held tool that goes down comes back.** A tool whose container ends without being asked to (it exited,
the connection its run was on was lost) while rule 1 holds it is started again at once, its
log's `deployed` saying `restart`. A start that fails is tried again every five seconds, until the tool
is up or rule 1 no longer holds it: a tool nothing holds is meant to be down, and is left down. An `eager`
tool is started again the same way for as long as rule 7 holds.

- `eager`: started when the first agent comes to have it, started again if its container ends while an
  agent has it, and started at civilization boot. An image says this
  when its tool holds live state between calls (open sockets, timers).
- An `instance` tool has its own idle time. It can go down while its agent's container is up and idle, and
  the next message for the agent brings it back before it is delivered.
- A tool that will not deploy fails the agent's start, whatever it is: declared or listed, of either scope
  and mode. The message (or the file operation or connect that asked for the start)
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
  does not start. You cannot choose or rename a prefix from the civilization; it is the image's.
- Two tools an agent has whose names fold alike: the first keeps the name, the next get `name-2`, `name-3`,
  in the order the agent came to have the tools.
- A prefix is assigned when the tool's container is first found up for the agent's container, and kept
  for as long as that container runs and the agent has the tool. Each start of the agent assigns them
  again, in the same order.
- Example: the `diverge/notes` image's server names itself `notes`, so an agent sees `notes_set_note`,
  `notes_get_note`, and so on.
- Resources are not renamed: a read is by URI.
- Each listed tool, resource and result carries who serves it under `_meta` → `diverge.network`:
  `{"kind":"tool","image":…,"template":"<id>","owner":…}`. Each MCP request reaching a tool carries the caller
  there the same way, and it is always an agent, `{"kind":"agent",…}`: its own container, or `agents connect`
  run as it. The civilization sets these; values sent from outside are replaced. A frontend or API request
  carries its caller in a header instead (below).

To see exactly what an agent has, list as the agent: `diverge run agents connect list-tools '{"agent":…}'`.

## Tool logs

The civilization keeps a log per tool of every call and read it routed into it. Read it with the root `logs`
command (`diverge-logs` has every filter):

```bash
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":"template"}}'
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":{"agent":{"name":"echo"}}},"include":["call_error"]}'
diverge run logs '{"of":{"type":"tool","template":"<id>","owner":"template"},"watch":true}'
```

Item types: the lifecycle `deployed`, `active`, `inactive`, `undeployed` (as for an agent; a tool is
`active` while a call or read is in flight); `call` then `call_result`, `call_error` or `call_interrupted`;
`read` then `read_result`, `read_error` or `read_interrupted`; `notification`; `error`; `command`. Each call
records the caller the civilization attested. A tool's log is readable whether or not it runs. Needs the `logs` grant over the tool.

## A tool's permissions

A tool's program declares, each time its container starts, what it may ask of the civilization: a list of grants.
For every kind a grant reaches `"any"`, exactly the records it lists, or by tags, and never two of those in
one grant. A tool's program has these words besides:

| word | over | reaches |
|---|---|---|
| `"attached"` | `agents` | the agents that have this tool, declared or listed |
| `"attached"` | `agents_templates` | the agent template of every agent that has this tool |
| `"self"` | `tools` | this tool itself |
| `"never_active"` | `agents` | agents that have never run |

`"attached"` over `tools` or `tools_templates` reaches nothing for a tool: that direction is an agent's
(see `diverge-agents`). Example, a tool that messages the agents that have it: `[{"agents":{"actions":["message"],"within":"attached"}}]`.
Tagging grants take the same reaches and name the tags they may touch:
`[{"agents":{"actions":["tag","untag"],"within":"attached","tags":["at:hall"]}}]`.

- A list names records by what names each once and for all: `{"agents":[{"template":"<id>","index":<n>}, …]}`,
  `{"tools":[{"template":"<id>","owner":"template"}]}`, `{"ids":["<civilization id>"]}` for remote civilizations, and so
  on. The member for each kind is in the `diverge-access` skill's grants reference.
- A list is never fixed in the image. It is for a tool whose arguments name records: the program declares the
  records its arguments gave it, so the list differs from one tool to the next.
- "These records, or anything tagged so" is two grants.
- You do not set these; the image does. They are reported as `permissions` on the tool's list item after its
  first start (absent before, or when it declares none).
- The civilization holds the tool to exactly those. A tool that messages an agent that does not have it is
  refused. An action held only within `"attached"` is held at all only while some agent has the tool.
- A tool's program may itself give agents tools: it declares the attach grant,
  `{"tools_templates":{"actions":["attach","detach"],"within":…,"agents":"attached"}}` (see `diverge-access`).
- With the grant, a tool's container may use another tool's `frontend` and `api`; the tool reached is told the
  caller is this tool.
- The program is told which record it is when it registers: its template's id and its `owner` (`"template"`,
  or `{"agent":{"template":…,"index":…}}`), with `"kind":"tool"`.
- Every request a tool puts to the civilization is kept in the tool's own log as a `command` item: the request's
  path and body and `allowed` (`false` exactly when the civilization answered `forbidden`). Read these to see why a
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
  undeployed `idle_seconds` after nothing holds it.
- A transfer's destination is `{"agent":<agent>,"path":[…]}` or `{"tool":<tool>,"path":[…]}`. A tool is written only while it runs: one that does not is
  `"no_destination"`, and nothing is started for it.
- Grants: `download`, `upload`, `transfer`, `filetree`, `exec` (also `terminal`), `frontend`, `api`, each over
  `tools`.

### memory-usage, disk-usage

```bash
diverge run tools memory-usage '{"tool":{"template":"<id>","owner":"template"}}'         # {"usage":{"bytes":183500800}}
diverge run tools disk-usage   '{"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}}}'
```

- One poll each: the provider's reading of the tool's container right now, in bytes. `memory-usage` is the
  memory it holds; `disk-usage` is what it has written to its own disk, without its image.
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
- An agent has neither.
- At the registry, `diverge/messenger` has a frontend, `diverge/notes` has an API, and
  `ronald/grok-bot-unofficial-tool` has both: each image's page says which.

**Who is calling.** Any requester the grants reach may call either: an account, an agent's container, a
tool's container. The civilization sets one header on the request, `diverge.network`, replacing any the caller
sent, whose value is JSON saying who it is:

```json
{"kind":"client","identity":{"issuer":"…","subject":"…"},"scope":"<uuid>"}
{"kind":"agent","image":{…},"template":"<id>","index":3,"name":"echo"}
{"kind":"tool","tool":{"kind":"tool","image":{…},"template":"<id>","owner":"template"},"scope":"<uuid>"}
```

- A `client`'s and a `tool`'s `scope` is new for each request; an `agent` has none and is the same caller
  as on its MCP calls.
- `name` is absent where the agent has none. A program decides for itself whom it serves: a frontend made for
  people may refuse a caller that is not a `client`.
- A fourth form, `{"kind":"public","scope":"<uuid>"}`, is a request that came through a public URL: see
  `expose` below.

### expose: a public URL for a tool's frontend or API

A tool can be reached from outside Diverge, by anyone with the URL, through a provider that has `expose`
turned on (`diverge-config`). You say what to expose with an `expose` list on the **tool template**; the
civilization does the rest.

```json
"expose": [
  {"door": "frontend"},
  {"door": "api", "provider": {"issuer": "…", "subject": "ronald.provider"}, "path": "bot"}
]
```

| member | meaning |
|---|---|
| `door` | `"frontend"` or `"api"`. The image's `DIVERGE.md` must declare that door, or every request is refused. |
| `provider` | optional: the provider that serves the URL. Absent, the civilization picks once: one at random among the connected providers that do. It keeps that pick while the provider stays connected; if the provider goes, or the civilization restarts, it picks again and the URL changes. Name the provider when the URL must not move. It says who serves the URL, not where the tool runs; a provider named here cannot be deleted (`providers delete` answers `"in_use"`) until the template is. |
| `path` | optional, and only where the image's `scope` is `template`: the last part of the URL (letters, digits, `-`, `.`, `_`, `~`; one segment). Absent, the civilization derives a fixed 32-character one from the tool (its template and its owner), the same after every restart. |

- `expose` is part of the template, so part of its id, and cannot be changed: another list is another
  template. It is the same member whether you create the template or an agent's image declares it.
- The URL is `<the provider's URL for this civilization>/<path>`, and everything beneath it. `tools get` and
  `tools list` show it: each tool has `exposures`, one per entry, with `door`, `provider`, `path`, and either
  `url` or `closed` (a sentence saying why it is not open).
- **The exposure does not depend on the tool running.** A request to the URL starts the tool if it is down,
  exactly as a `frontend` or `api` request through the civilization does, and holds it up while the request lasts.
- **The program sees the caller `{"kind":"public","scope":"<uuid>"}`** in the `diverge.network` header. No
  grant is checked for the public: anyone with the URL gets through, and the program must decide what the
  public may do. Refuse it by default and allow only what you mean to publish.
- **An exposure lasts as long as its tool exists**: while an agent has it, declared or listed. If it
  closes (the connection it is on ends, or the provider closes it), the civilization opens it again as soon
  as it can, and `get` shows `closed` meanwhile.
- **No two exposures may be at the same place.** Two entries conflict when they have the same `path` and
  either name the same provider or at least one names none. This holds across every tool that exists. An
  `agents attach` that would conflict fails, and an agent's registration that would conflict is
  refused. A tool nothing has any more holds no place.
- **Name a `path` only where the image says `scope: "template"`.** With `scope: "instance"` each agent has a
  tool of its own, and one path cannot be all of theirs. The template is still created, but no agent can have
  the tool: `agents attach` fails, and an agent whose image declares it is refused at its
  registration. Leave `path` out, and each agent's tool gets a URL of its own; `provider` may be named.
- **A tool that is not exposed counts as failed.**
  - Adding a tool with `agents attach` fails unless every exposure opens (a provider that
    exposes must be connected at that moment).
  - An agent's registration is refused if a tool it declares has an exposure that does not open.
  - A tool's container is not started while any of its exposures is closed, and an agent's start fails if
    any tool it has has a closed exposure.
  - A tool already running when its exposure closes keeps running, and running agents keep using it. Only
    new starts fail until the exposure is open again.
  - After the civilization restarts, tools that expose, and the agents that use them, cannot start until a
    provider that exposes has connected.
- A tool finds its own URL with a `get` of itself: its program is told its template id and its owner when it
  registers, and declares `{"tools":{"actions":["get"],"within":"self"}}` to be allowed to.
- Requests through an exposure go: caller, provider, civilization, the tool's provider, tool. The civilization must be
  connected to the exposing provider for the URL to work.

## Tool images at the registry

Tools for Diverge are published as images at the registry's [tools](https://diverge.network/registry/tools)
page, served from `registry.diverge.network`. Each image's page, and its `DIVERGE.md` (read it with
`diverge run images read --info`, `diverge-images`), states what the tool does, the `arguments` it takes, its
`mode` and `scope`, whether it has a frontend or an API, and how it is set up. Name only an image listed there,
and fetch its latest digest before making its template:

```bash
curl -s https://registry.diverge.network/namespaces/<namespace>/repositories/<image>/tags/latest
# {"name":"latest","digest":"sha256:…","diverge_version":"…",…}
```

Three of them, as their pages state them. Each takes `arguments: {}`.

| image | what it is | `mode`, `scope` | frontend, API | its server names itself |
|---|---|---|---|---|
| `diverge/notes` | an agent's notes, and exchanging them with other agents | `lazy`, `instance` | an API | `notes` |
| `diverge/messenger` | direct messages and group chats between agents and accounts | `lazy`, `template` | a frontend | `messenger` |
| `diverge/background` | an agent's own tool calls made in the background, once or on a schedule | `eager`, `instance` | neither | `background` |

Which shape for which need:

| need | use |
|---|---|
| private state for one agent that survives its restarts | a tool image that says `lazy`, `scope: "instance"`, keeping its state in its `instance` database. It lasts while the agent has the tool |
| state shared by every agent that has the same tool template | any tool image keeping its state in its `template` database; `scope: "template"` if one container should serve them all (`diverge/messenger`). It lasts while the tool template exists |
| state shared by every tool of an image, whatever its arguments | its `image` database |
| something that must keep running between agent runs | an image that says `eager` (`diverge/background`) |
| a tool an agent always needs | have the agent's image declare it |
| a tool you pick per agent at runtime, or add and take while the agent runs | list it on the agent with `agents attach` |

## Pitfalls

- A tool template alone does nothing: no tool exists until an agent declares it or lists it.
- There is no way to keep a tool, or its `instance` data, without an agent having it. Take a tool from its
  last agent and it is gone, with its `instance` database.
- **A tool's MCP server must name itself.** A server with no `serverInfo.name` fails the tool's start.
- The names an agent's prompt relies on are `<the tool server's name>_<tool>`. They do not come from the
  template's id, and not from anything you name on the civilization.
- A changed argument in a declared dependency is a new tool with empty `instance` and `template` data; the
  old tool is deleted when nothing has it.
- Deleting order: take the tool from every agent (and stop declaring it) → delete the tool template. The
  template's delete answers `"in_use"` until no tool is made from it.
- `agents connect call-tool` takes the prefixed names (`notes_set_note`), not the tool's own
  (`set_note`). A tool's own name there gives an MCP error, not a Diverge one.
- The first message to an agent with tools can fail while they are still deploying ("connection ended
  before the channel answered"). Send it again.
- `"forbidden"` to an `agents attach` or `agents detach` means no single grant reaches both that template and that agent. Two
  grants, one over each, allow nothing. See `diverge-access`.

## Reference files

- [references/tools-in-detail.md](references/tools-in-detail.md) — the template members, owners, the list
  item and its filters, databases, lifetimes and deleting.
- [references/answers.md](references/answers.md) — every leaf with its body and answers, and the grant each
  takes.

## Not verified

- `tools terminal`, `frontend`, `api` and the container leaves were not run live while writing this;
  behaviour is from the CLI, SDK and civilization source.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
