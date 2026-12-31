---
name: diverge-tools
description: Diverge tools (MCP-server containers served to agents) through `diverge run tools` — tool templates (`tools templates create|get|list|delete|tag|untag`, `extra_memory`, `extra_disk`, `authorizer`, `expose`, the required `arguments` choice on `get` and `list`), how an agent comes to have a tool (its agent template lists the tool template, or it is attached — `diverge run agents attach` and `agents detach`), adding and taking tools while the agent runs, a detach that is all or nothing (`active`), a tool's owner and the image's `mode` (lazy or eager) and `scope` (instance or template), how a tool is kept, with its data, until it is deleted, `tools get|list|tag|untag|delete`, how an agent sees a tool's MCP tools (the prefix is the tool server's own name), tool logs, what a tool may ask of the civilization, and tool files/exec/terminal/frontend/api/usage (`filetree|download|upload|transfer|exec|terminal|frontend|api|memory-usage|disk-usage`; `frontend` is a website for people, `api` is plain HTTP for a caller that knows the protocol; both are a tool's alone). Load it when asked to give an agent a tool, take one away, make a tool template, inspect or debug a tool, or find a tool image to use (the registry's tools, https://diverge.network/registry/tools).
---

# Diverge tools

A **tool** is a container running an MCP server. The civilization runs it and serves its MCP tools and resources
to agents: an agent's program sees one merged tool list, and the civilization routes each call to the container
that serves it. A tool never calls an agent's tools; it may ask the civilization for things (for example to message
an agent), as its template's authorizer allows.

There is **one family of tools**, `diverge run tools …`. Three things to keep straight:

| thing | what it is | made by |
|---|---|---|
| **tool template** | what a tool is made from: an image, its arguments, extra limits, its authorizer, exposures. Named by its id, a hash | you (`tools templates create`) |
| **tool** | one tool template under one **owner**. No name, no index | nothing you run. The first agent to **have** it makes it, or the first account or template to name it as its authorizer |
| **having a tool** | an agent has a tool when its **agent template lists** the tool template, or the tool is **attached** to it | whoever makes the agent template, or you with `agents attach` |

**No command creates or edits a tool.** A tool comes to exist when the first agent has it, and is kept, with its
data, until it is deleted (`tools delete`). To give an agent a tool you name the tool's template on the agent's template,
or attach it to the agent.

Every command is `diverge run <family> <leaf> '<JSON body>'`, one compact JSON line per answer. Run
`<leaf> request-schema` / `<leaf> response-schema` for exact shapes. Every body may carry
`justification`, why you are running the command (`diverge-access`), and `relay` (`diverge-civilizations`). Agents and agent templates are in `diverge-agents`; images and each image's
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

## Two ways to have a tool

| | on the agent template | attached |
|---|---|---|
| given by | `"tools":["<tool template id>",…]` in `agents templates create` | `agents attach`, to one agent |
| to | every agent made from the template | that agent |
| from, until | the agent's create, its delete | the attach, a detach or the agent's delete |
| taken away | never | `agents detach` |
| changed | by a new agent template and a new agent | by a detach and an attach, while the agent runs |
| shown in | the template's `tools` | the agent's `tools` |

- An agent has a tool one way or the other, never both: attaching one its template lists answers `"in_template"`.
- The tool is the same kind of tool either way, with the same owner, mode, scope, data and log.
- An agent's image never gives it a tool. Its `DIVERGE.md` says which it needs (`diverge-images`).
- The template's way in full is in `diverge-agents`, "The template's tools".

## Attaching a tool to an agent: the whole path

```bash
# 0. the image's latest digest at the registry: {"name":"latest","digest":"sha256:…",…}
curl -s https://registry.diverge.network/namespaces/diverge/repositories/notes/tags/latest

# 1. a tool template; answers {"created":"<id>"} or {"exists":"<id>"}
TPL="$(diverge run tools templates create --jq '.created // .exists' '{
  "image": {"digest": "<that digest>", "references": [{"registry": "registry.diverge.network", "name": "diverge/notes"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {},
  "authorizer": "admin"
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

An agent has `tools`: the tools **attached** to it, an object keyed by **tool template id**, each value `{}`.

One tool per template id per agent. `tools` is changed only by `agents attach` and `agents detach`;
`agents create` cannot set it. The tools of the agent's template are not in it: `agents templates get` shows those,
and neither command changes them.

Both commands are allowed whether the agent's container is down, up, or in the middle of a turn.

**Attaching**: `{"agent":<agent>,"template":"<id>"}`, one tool at a time.

- The template must already exist on the civilization, or the answer is `"template_not_found"`. Create it
  first.
- A template that the agent's own template lists answers `"in_template"`: the agent has that tool already, and
  nothing is done.
- The template's image must be a tool image.
- The tool is found or made under the owner the image's `scope` gives it.
- **Agent's container running:** the tool is deployed and waited for, then served to the agent, and the
  agent is told its tool list changed. If the tool cannot be deployed, the answer is `{"error":…}`, the
  attach is undone, and the agent never sees the tool.
- **Agent's container down:** only the record is written. The agent's next start deploys it, and fails if the
  tool cannot start: detach the tool to start the agent without it.
- Attaching a tool already attached answers `"attached"` and does nothing.

**Detaching**: `{"agent":<agent>,"templates":["<id>",…]}`, all of them or none.

- Where the agent's template lists any of them, the answer is `{"in_template":{"templates":[…]}}`, naming those, and
  nothing is taken. Ask again without them.
- While **this agent** has a tool call or a resource read unanswered in any of them, whether its own program
  made it or it was made as the agent through `agents connect`, the answer is
  `{"active":{"templates":[…]}}`, naming those, and nothing is taken. Wait and ask again.
- Otherwise the agent is served all of them no more, at once, and is told its tool list changed.
- A call the agent makes into one of them while the detach is being made waits for it: it fails if the tool
  was taken, and goes through if it was not.
- Nothing is deleted. A tool nothing has any more is kept: attach it again and it is the same tool, with the
  same data and the same log.
- An `attach` that fails leaves nothing behind: a tool it made for this is removed, and one that was there
  before is kept.
- A template the agent has no tool of is no failure. An empty list is an `{"error":…}`.

## Tool templates

A tool template is one JSON object:

| member | meaning |
|---|---|
| `image` | `{"digest":…,"references":[…]}`. Must be a tool image (`"type":"tool"` in its `DIVERGE.md`) |
| `extra_memory`, `extra_disk` | bytes, required: what the container gets beyond what its image's document says it needs. The limit is the sum; `0` is what the image needs and no more |
| `arguments` | whatever the image's `DIVERGE.md` schema says; `{}` for an image that takes none. A credential an image takes as an argument is a member of them |
| `authorizer` | required: what decides which requests the tool's program may put to the civilization. `"admin"` allows everything; `"none"` allows nothing; a tool answers yes or no to each. See `diverge-access`. Choose `"none"` for a tool that asks the civilization for nothing |
| `expose` | optional: public URLs for the tool's frontend or API (see `expose` below) |

- These members and no others. There is no provider to run on: the civilization chooses one at each start. There is no `type`, no name, no description, no `mode`, no `scope`, no
  `memory` and no `disk`: the image's `DIVERGE.md` states those.
- The **id** is the lowercase hex SHA-256 of the template's canonical JSON (compact, keys sorted, absent
  members omitted, image references dropped). Change any member and it is a different template, so a
  different tool with different data.
- **Only `tools templates create` makes one.** Creating one that exists answers `{"exists":"<id>"}`.
- A template cannot be edited.
- **A template stays until you delete it**, with one exception: deleting an agent deletes a
  template that only that agent uses, that no agent template lists, and whose authorizer is a tool the agent owns. The
  delete answers `"in_use"` while any tool is made from it, and while any agent template lists it
  (`agents templates list '{"arguments":false,"tool_templates":["<id>"]}'` finds which). The template going is also the only thing that removes its
  `template` database (`diverge-storage`).
- Agent templates and tool templates are two namespaces; an id of one is not found by the other family.

| command | body | answers |
|---|---|---|
| `tools templates create` | the template | `{"created":"<id>"}`, `{"exists":"<id>"}`, `"authorizer_not_found"` |
| `tools templates get` | `{"id":"<id>","arguments":false}` | `{"found":{id, created, creator, tags, template}}`, `"not_found"`, `"unauthorized"` |
| `tools templates list` | `{"arguments":false}`, plus any of `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`, `count` | `{"added":…}` each, then `"listed"` (`--watch` keeps it open) |
| `tools templates delete` | `{"id":"<id>"}` | `"deleted"`, `"not_found"`, `"in_use"` (a tool is made from it, or an agent template lists it) |
| `tools templates tag` / `untag` | `{"id":"<id>","tags":[…]}` | `"tagged"` / `"untagged"`, `"not_found"` |

**`arguments` is required on `get` and `list`**, `true` or `false`; a body without it, a bare `list`
included, is refused. `false`: the `template` in the answer has no `arguments`. `true`: it carries them.
Arguments carry
credentials: say `false` unless you need them. The same holds for `tools get` and `tools list`.

## What can stop a tool being made

A tool is made when an agent first has it (`agents create`, `agents attach`) or something first names it as its
authorizer, and is checked then, once. It is not made, and the command answers `{"error":…}` with nothing changed, when:

1. the template's image has no `DIVERGE.md` the civilization can find, or is an agent's image;
2. the image's `memory` or `disk` and what the template adds make a number past the largest there is;
3. it exposes a door the image does not have, or names a `path` though the image's `scope` is `instance`;
4. it exposes a path that another tool there is already has (see `expose` below).

`tools templates create` checks none of these. Nor does `agents templates create`, which only asks that the tool
templates it lists exist. A tool that is already there is not checked again.

## Mode, scope, owner, lifetime

| the tool image says | one tool per | owner | container |
|---|---|---|---|
| `lazy`, `scope: "instance"` | agent | that agent | deployed when the agent's container starts, or by the first thing that uses it; undeployed when idle |
| `lazy`, `scope: "template"` | tool template | `"template"` | one container for every agent that has it; the same |
| `eager`, `scope: "instance"` | agent | that agent | held up as well for as long as the agent has it |
| `eager`, `scope: "template"` | tool template | `"template"` | one for every agent that has it; held up as well while any has it |

**An agent has a tool while either of these holds:**

1. the agent's **template lists** its template: from the agent's create to its delete;
2. it is **attached** to the agent: from the attach to a detach.

**A tool is kept until it is deleted.** One an account or a template names as its authorizer is held as if an agent had
it (`diverge-access`). So a tool of an agent's template
is there from the agent's create, before the agent has ever run: it can be listed, tagged and named as an authorizer,
its public URLs are open, and an eager one runs. When no agent has it any more it stays on record with its data, its log
and its tags. Unless it is so named, it is not kept running, `eager` or not, and it exposes nothing; a command into its container
(`exec`, `frontend`, …) still deploys it. When its agent has it again, it is that same tool.

**Deleting one**: `tools delete`, refused with `{"in_use":{"agents":[…]}}` while any agent has it, and with the `accounts`,
`agent_templates` and `tool_templates` that name it as their authorizer while any does. A tool an agent
owns (`scope: "instance"`) goes with its own `instance` database. The template stays.

Deleting an agent deletes the tools it owns. Where a tool template names one of those as its authorizer and only this
agent uses that template, the template and its tools are deleted too; anything else that names one makes the delete
answer `in_use` (`diverge-access`, "A named tool is held"). It answers `"active"` while a tool that would go has a call
or a read unanswered.

**Deployed and undeployed.** A tool's container is **deployed** by the first thing that uses it, the start
of an agent that has it among them, and **undeployed** `idle_seconds` (default 10) after the last thing
holding it lets go. What **holds** a tool:

1. An agent that has it is **starting**, has **a message on its way** into it,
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
7. `eager` only: any agent that has it, running or not, and any account or template that names it as its authorizer.
8. A question put to it as an authorizer, until it is answered.

Rules 2 to 5, and 8, also deploy a tool that is not running. None of the eight makes a tool **active**: a tool is active only while a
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
- A tool that will not deploy fails the agent's start, whatever it is: its template's or attached, of either scope
  and mode. The message (or the file operation or connect that asked for the start)
  answers `{"error":…}` and the agent's log keeps an `error` naming the tool.

`scope` decides how far the **container** is shared, not the data. Every tool reaches three databases
(`instance`, `template`, `image`, one loopback port each; see `postgres` in `diverge-storage`): `template`
is shared by every tool of the same tool template, and `image` by every tool of the same image. A tool whose
owner is `"template"` has no `instance` database.

## Get, list, tag, delete

```bash
diverge run tools list '{"arguments":false}'                                         # {"added":…}… "listed"
diverge run tools list '{"arguments":false,"modes":["eager"],"attached":true}'
diverge run tools list '{"arguments":false,"owners":[{"agent":{"name":"echo"}}]}'
diverge run tools get '{"tool":{"template":"<id>","owner":"template"},"arguments":false}'
diverge run tools tag '{"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}},"tags":["keep"]}'   # "tagged"
diverge run tools untag '{"tool":{"template":"<id>","owner":"template"},"tags":["keep"]}'                # "untagged"
diverge run tools list '{"arguments":false,"attached":false}'                          # the tools no agent has
diverge run tools delete '{"tool":{"template":"<id>","owner":{"agent":{"name":"echo"}}}}'  # "deleted"
```

A delete cannot be undone. There is no `tools create` or `tools edit`. A list item carries `id` (the template's),
`owner`, `mode`, `scope`, `created`, `creator`, `tags`, `template`, `agents` (each agent that has it,
by either way, as `{template,index,name}`), `active`, `last_active`, `deployed`, `last_deployed`, `run`, `exposures`. Fields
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

The civilization keeps a log per tool of every call and read it routed into it. Read it with the `logs list`
command (`diverge-logs` has every filter):

```bash
diverge run logs list '{"of":{"type":"tool","template":"<id>","owner":"template"}}'
diverge run logs list '{"of":{"type":"tool","template":"<id>","owner":{"agent":{"name":"echo"}}},"include":["call_error"]}'
diverge run logs list '{"of":{"type":"tool","template":"<id>","owner":"template"},"watch":true}'
```

Item types: the lifecycle `deployed`, `active`, `inactive`, `undeployed` (as for an agent; a tool is
`active` while a call or read is in flight); `call` then `call_result`, `call_error` or `call_interrupted`;
`read` then `read_result`, `read_error` or `read_interrupted`; `notification`; `error`; `command`. Each call
records the caller the civilization attested. A tool's log is readable whether or not it runs. Its oldest entries
can be deleted with `logs tools delete`, also while it runs (`diverge-logs`).

**A call's arguments and a tool's answer are at most 64 MiB each**, as JSON. An answer over it never reaches the
caller, which gets an MCP error that says so, and the log keeps it as `call_error` or `read_error`. Arguments over it never
reach the tool, and are not logged. A list of tools or of resources over it is an MCP error too. A tool with more to give
should write a file, or serve it from its `api`, whose bodies have no such limit.

## What a tool may ask

A tool's program may put requests to the civilization over its own civilization connection: message the agents that have
it, read a log, attach a tool to an agent. Each one is put to the `authorizer` of the tool's template first, and served
or refused as that says (`diverge-access`).

- The image declares nothing of what it will ask. Its `DIVERGE.md` should say what it needs, so that whoever makes the
  template can choose an authorizer that allows it.
- With `"authorizer":"admin"` it may do everything. Under a tool, exactly what that tool answers yes to.
- A tool may use another tool's `frontend` and `api`; the tool reached is told the caller is this tool.
- The program is told which record it is when it registers: its template's id and its `owner` (`"template"`,
  or `{"agent":{"template":…,"index":…}}`), with `"kind":"tool"`.
- Every request a tool puts to the civilization is kept in the tool's own log as a `command` item: the request's
  path and body, the authorizer asked and whether it was `authorized`. Read these to see why a tool could not reach
  an agent.
- **A tool can be an authorizer itself**, for accounts and templates, when its image's `DIVERGE.md` says
  `"authorizer": true`. Those questions are not in its log.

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
- Nothing is stored. A tool that wants history polls and keeps it, when its template's authorizer allows it to.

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
- A refusal is one JSON line on stderr and exit `1`: `"not_found"`, `"unauthorized"`, `"no_frontend"` or
  `"no_api"`, `{"error":…}`.
- Each deploys a tool that is down and holds it up while the request is in progress. Neither makes the
  tool active.
- An agent has neither.
- At the registry, `diverge/messenger` has a frontend, `diverge/notes` has an API, and
  `ronald/grok-bot-unofficial-tool` has both: each image's page says which.

**Who is calling.** Any requester whose authorizer allows it may call either: an account, an agent's container, a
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
| `door` | `"frontend"` or `"api"`. The image's `DIVERGE.md` must declare that door, or no agent can have the tool. |
| `provider` | optional: the provider that serves the URL. Absent, the civilization picks once: one at random among the connected providers that do. It keeps that pick while the provider stays connected; if the provider goes, or the civilization restarts, it picks again and the URL changes. Name the provider when the URL must not move. It says who serves the URL, not where the tool runs; a provider named here cannot be deleted (`providers delete` answers `"in_use"`) until the template is. |
| `path` | optional, and only where the image's `scope` is `template`: the last part of the URL (letters, digits, `-`, `.`, `_`, `~`; one segment). Absent, the civilization derives a fixed 32-character one from the tool (its template and its owner), the same after every restart. |

- `expose` is part of the template, so part of its id, and cannot be changed: another list is another
  template.
- The URL is `<the provider's URL for this civilization>/<path>`, and everything beneath it. `tools get` and
  `tools list` show it: each tool has `exposures`, one per entry, with `door`, `provider`, `path`, and either
  `url` or `closed` (a sentence saying why it is not open).
- **The exposure does not depend on the tool running.** A request to the URL starts the tool if it is down,
  exactly as a `frontend` or `api` request through the civilization does, and holds it up while the request lasts.
- **The program sees the caller `{"kind":"public","scope":"<uuid>"}`** in the `diverge.network` header. No
  authorizer is asked about the public: anyone with the URL gets through, and the program must decide what the
  public may do. Refuse it by default and allow only what you mean to publish.
- **An exposure lasts as long as an agent has its tool**, its template's or attached, or something names the tool as its
  authorizer. If it
  closes (the connection it is on ends, or the provider closes it), the civilization opens it again as soon
  as it can, and `get` shows `closed` meanwhile.
- **No two exposures may be at the same place.** Two entries conflict when they have the same `path` and
  either name the same provider or at least one names none. This holds across every tool there is, whether
  anything has it or not. A tool that would conflict is not made: the `agents create` or `agents attach` fails,
  or the authorizer is not accepted. A tool keeps its path until it is deleted, so
  detaching it does not free the path; `tools delete` does.
- **Expose only a door the image has.** `diverge run images read` shows whether its `DIVERGE.md` says
  `frontend: true` or `api: true`. The template is still created without it, but no agent can have
  the tool: `agents attach` fails, and so does the `agents create` of a template that lists it.
- **Name a `path` only where the image says `scope: "template"`.** With `scope: "instance"` each agent has a
  tool of its own, and one path cannot be all of theirs. The template is still created, but no agent can have
  the tool: `agents attach` fails, and so does the `agents create` of a template that lists it. Leave `path` out, and each agent's tool gets a URL of its own; `provider` may be named.
- **A tool that is not exposed counts as failed.**
  - Adding a tool with `agents attach` fails unless every exposure opens (a provider that
    exposes must be connected at that moment).
  - An `agents create` does not wait for its template's tools to be exposed, and is not refused if one is not.
  - A tool's container is not started while any of its exposures is closed, and an agent's start fails if
    any tool it has has a closed exposure.
  - A tool already running when its exposure closes keeps running, and running agents keep using it. Only
    new starts fail until the exposure is open again.
  - After the civilization restarts, tools that expose, and the agents that use them, cannot start until a
    provider that exposes has connected.
- A tool finds its own URL with a `tools get` of itself, when its template's authorizer allows that: its program is
  told its template id and its owner when it registers.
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
| private state for one agent that survives its restarts | a tool image that says `lazy`, `scope: "instance"`, keeping its state in its `instance` database. It lasts until the tool or the agent is deleted |
| state shared by every agent that has the same tool template | any tool image keeping its state in its `template` database; `scope: "template"` if one container should serve them all (`diverge/messenger`). It lasts while the tool template exists |
| state shared by every tool of an image, whatever its arguments | its `image` database |
| something that must keep running between agent runs | an image that says `eager` (`diverge/background`) |
| a tool every agent of a kind always needs | list it in the agent template's `tools` |
| a tool you pick per agent at runtime, or add, take or replace while the agent lives | attach it with `agents attach` |

## Pitfalls

- A tool template alone does nothing: no tool exists until an agent has it or something names it
  as its authorizer.
- Taking a tool from its last agent frees nothing: the tool and its `instance` database stay until
  `tools delete`.
- **A tool's MCP server must name itself.** A server with no `serverInfo.name` fails the tool's start.
- The names an agent's prompt relies on are `<the tool server's name>_<tool>`. They do not come from the
  template's id, and not from anything you name on the civilization.
- A changed argument, limit or image digest is a new tool template, so a new tool with empty `instance` and
  `template` data. The old tool stays until it is deleted. For a tool on an agent template it means a new agent
  template and a new agent as well.
- An agent's own (`instance`) tool from its template cannot be taken, deleted or emptied while the agent exists. If its
  image can no longer start, the agent cannot start either.
- Deleting order: detach the tool from every agent, and delete the agents whose template lists it → delete those agent
  templates → delete the tool → delete the tool template. The tool template's delete answers `"in_use"` until no tool
  is made from it and no agent template lists it.
- `agents connect call-tool` takes the prefixed names (`notes_set_note`), not the tool's own
  (`set_note`). A tool's own name there gives an MCP error, not a Diverge one.
- The first message to an agent with tools can fail while they are still deploying ("connection ended
  before the channel answered"). Send it again.

## Reference files

- [references/tools-in-detail.md](references/tools-in-detail.md) — the template members, owners, the list
  item and its filters, databases, lifetimes and deleting.
- [references/answers.md](references/answers.md) — every leaf with its body and answers.

## Not verified

- `tools terminal`, `frontend`, `api` and the container leaves were not run live while writing this;
  behaviour is from the CLI, SDK and civilization source.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
