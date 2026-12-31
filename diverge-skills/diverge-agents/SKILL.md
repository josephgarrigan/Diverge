---
name: diverge-agents
description: Diverge agents through the `diverge run agents` commands — agent templates (`agents templates create|get|list|delete|tag|untag`; the template body with image, extra_memory, extra_disk, arguments, authorizer and the `tools` every agent of it has; the required `arguments` choice on `get` and `list`; the template id as a hash), agents (`agents create|get|list|rename|attach|detach|delete|tag|untag`, the tools its template lists and the `tools` attached to it, giving an agent a tool with `agents attach`, taking tools with `agents detach` and renaming an agent, all while it runs or not), lazy and eager agents (the image's `mode`: an eager agent is always running), asking an agent something with `agents message` (`type` `chat`: content blocks, delivery order, idle stop and restart; `type` `structured_decisions`: a prompt and typed questions — noul, choice, score — answered with numbers in the log; `watch` to get back the agent's log for that request), MCP as an agent (`agents connect list-tools|call-tool|list-resources|read-resource`), files in an agent's container (`agents filetree|download|upload|transfer`), `agents exec`, `agents terminal`, agent references (`{"name":…}` vs `{"template":…,"index":…}`), and the agent lifecycle its log shows (deployed and its cause, active, inactive, undeployed). Load it when asked to make, run, message, inspect, change, debug or delete a Diverge agent or agent template.
---

# Diverge agents

An **agent** is one container the civilization runs on a provider: an agent-loop program (a model harness, a
script, or a person answering through a tool) that takes messages and answers them, calling the MCP tools the civilization
serves it. An agent is made from an **agent template** (image, limits, arguments, tools), which is
held by its hash, plus what is the agent's own: a name, its tags and the tools attached to it. The civilization keeps the agent's record and its whole conversation (its log); the container itself only runs
while there is work for it.

Everything here is one request per command: `diverge run agents <leaf> '<JSON body>'`. Every answer is one
compact JSON line. Run `<leaf> request-schema` or `<leaf> response-schema` for exact shapes; neither dials a
civilization. Every body may also carry `justification`, a string that says why you are running the command, for
your authorizer to read (see `diverge-access`), and `relay` (see `diverge-civilizations`). An agent you message is not
shown the `justification`.

```bash
diverge run agents --help
diverge run agents create request-schema
```

## Order of operations

1. You know the image's digest: for an image at the registry, its latest
   (`curl -s https://registry.diverge.network/namespaces/<namespace>/repositories/<image>/tags/latest`), or
   for one in the provider's Store, the digest `images list` prints (`diverge-images`).
2. Read the image's `DIVERGE.md` (`diverge run images read --info`). It says what `arguments` it takes and which
   tools it needs. For each tool every agent of the template is to have, make its tool template first
   (`tools templates create`, `diverge-tools`) and keep the id.
3. `agents templates create` → the template id. Any credential the image takes as an argument goes in its
   `arguments`; the ids of step 2 go in its `tools`.
4. `agents create` → the agent's template and index (nothing runs yet, unless its image is eager: then its container starts now
   and stays up; see "Lazy and eager agents").
5. Give this one agent further tools if wanted: `agents attach` (below, and `diverge-tools`).
6. `agents message` → the container starts (an eager agent's is already up), the agent works, and a lazy
   agent's container is stopped when idle.
7. Read what it said with `diverge run logs list` (`diverge-logs`).

## Naming an agent: two references

Every request that acts on an agent takes `"agent": <reference>`, and you choose the form each time:

- `{"name":"echo"}` — the name its create gave it. Names are optional, unique among the caller's agents, and
  free again after a delete. An agent made without a name cannot be reached this way.
- `{"template":"<template id>","index":3}` — the template it was made from and its number among all agents
  ever made from that template (first is `1`, never reused, deleted ones included). This names the agent once
  and for all and always works. `agents list` reports both members on every item.

An object with members of both forms is malformed. A template is always named by its `id` alone.

## Agent templates

A template is everything every agent made from it shares. It names nothing that is one civilization's, so it can be
shared between civilizations and hashes the same anywhere.

```bash
diverge run agents templates create '{
  "type": "agent",
  "image": {"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "diverge/python-agent"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {"python": "…script source…"},
  "authorizer": "admin",
  "tools": ["<tool template id>", "<another>"]
}'
```

| member | meaning |
|---|---|
| `type` | `"agent"`. Required. A tool template is a different namespace, has no `type`, and hashes apart. |
| `image` | `{"digest":"<algorithm>:<hex>","references":[{"registry":…,"name":…}]}`. The digest is the image. References only say where the bytes may be fetched and are not in the hash. The civilization refuses to start a run unless a reference names a registry the provider lists, or a provider's Store holds the image, so include one. The image must be an agent image: its `DIVERGE.md` says `"type":"agent"`. |
| `extra_memory` | Bytes, required: the memory the container gets beyond what its image's `DIVERGE.md` says it needs. The container's limit is the sum of the image's `memory` and this. `0` is what the image needs and no more. The limit is a hard ceiling: a process over it is killed. |
| `extra_disk` | Bytes, required: what the container may write over its image beyond what the image's `DIVERGE.md` says it needs. The limit is the sum of the image's `disk` and this. `0` is what the image needs and no more. |
| `arguments` | Any JSON value, handed to the image's program verbatim. Its shape is the image's own: read the image's `DIVERGE.md` (`diverge run images read --info`, see `diverge-images`). A credential the image needs is a member of them (the `openrouter` image's `api_key`), so anyone who may see the template's arguments sees it. |
| `authorizer` | Required: what decides which requests the agent's program may put to the civilization. `"admin"` allows it everything; `"none"` allows it nothing, and is the one for an agent that asks the civilization for nothing; a tool answers yes or no to each. See `diverge-access`, and choose `"admin"` only for an image you trust with the whole civilization. |
| `tools` | Optional: the ids of the tool templates of the tools every agent made from this template has, for as long as the agent exists. Leave it out for none. See "The template's tools" below. |

**No member names a provider.** The civilization chooses one at each start: a connected provider that can run the
image, and of those the one with the most room.

A template has no `description`, no `memory` and no `disk`: the image's
own `DIVERGE.md` states its description and the memory and disk it needs.

Answers: `{"created":"<id>"}`, `{"exists":"<id>"}` (the same template was made before; not a failure),
`"authorizer_not_found"` (the `authorizer` names no tool there is),
`{"tool_template_not_found":{"templates":[…]}}` (these ids in `tools` are no tool template: make them first), `"unauthorized"`, `{"error":…}`. The image is not checked here, though the authorizer's is; `agents create` checks it, and refuses a template whose image is not an agent image. The **id** is the lowercase hex SHA-256 of the template's canonical JSON
(64 characters). Capture it:

```bash
TPL="$(diverge run agents templates create --jq '.created // .exists' "$(cat template.json)" | tr -d '"')"
```

A template cannot be edited: a changed body is a new template with a new id.

### The template's tools

```bash
NOTES="$(diverge run tools templates create --jq '.created // .exists' "$(cat notes.json)" | tr -d '"')"
# then, in the agent template: "tools": ["<that id>"]
```

- **Every id must be a tool template there is**, or nothing is made. The same id twice is an `{"error":…}`. Nothing
  else about the tools is checked here: `agents create` checks the rest.
- **Every agent of the template has them, from its create to its delete.** `agents detach` never takes one, and
  `agents attach` of one is refused.
- **They are part of the template's id, order included**: `[A, B]` and `[B, A]` are two templates. The agent is served
  them in that order, before the tools attached to it.
- **To change them, make a new template and new agents.** A newer version of a tool's image is a new tool template, so
  it too means a new agent template. A tool you expect to change or take away is better attached.
- **The image does not choose its tools.** Its `DIVERGE.md` says which it needs and with what arguments; whoever makes
  the template lists them. Nothing compares the two: an agent whose template leaves one out is made and runs without
  it.
- A tool template that an agent template lists cannot be deleted (`tools templates delete` answers `"in_use"`). Find
  the agent templates that list one with the filter `tool_templates`.

Other template leaves:

| command | body | answers |
|---|---|---|
| `agents templates get` | `{"id":"<id>","arguments":false}` | `{"found":{id, created, creator, tags, template}}`, `"not_found"`, `"unauthorized"` |
| `agents templates list` | `{"arguments":false}`, plus any of the filter: `ids`, `creators`, `in_use`, `tool_templates` (lists any of these tool template ids), `all_tags`, `any_tags`, `created_from`, `created_to`, `count` | one `{"added":…}` per template, then `"listed"`; `"unauthorized"` |
| `agents templates delete` | `{"id":"<id>"}` | `"deleted"`, `"not_found"`, `"in_use"` (an agent was made from it: delete those agents first) |
| `agents templates tag` | `{"id":"<id>","tags":["crew"]}` | `"tagged"`, `"not_found"` |
| `agents templates untag` | `{"id":"<id>","tags":["crew"]}` | `"untagged"`, `"not_found"` |

**`arguments` is required on `get` and `list`**, `true` or `false`: a body without it, a bare `list`
included, is refused. Arguments carry credentials, so say `false` unless you need them.

```bash
diverge run agents templates list '{"arguments":false}'
diverge run agents templates get '{"id":"<id>","arguments":true}'
```

- `false`: the answer's `template` has no `arguments` member.
- `true`: the `template` carries its `arguments`.

A listed template shows its `tools` either way; the member is absent when it lists none. Tags are the caller's, not
in the hash.

## Creating an agent

```bash
diverge run agents create "{\"template\":\"$TPL\",\"name\":\"echo\"}"
```

- `template` (required): an agent template id of the caller's. A tool template's id is an error.
- `name` (optional): unique among the caller's agents; taken → `"in_use"`.

**It makes the agent's tools with it**: each tool of the template is found or made, all of them and the agent, or
nothing. When one cannot be made, the answer is an `{"error":…}` that names its tool template: its image is not a
tool's or has no `DIVERGE.md` to be found, or an exposure of it is not admitted (`diverge-tools`). The first create
from a new tool image can take as long as a provider needs to pull it. A tool that can be made but cannot start now
does not refuse the create: it fails the agent's start.

There is no provider to name, and no environment, entrypoint or port to set: the template's arguments are the
only provisioning.

Answers: `{"created":{"name":"echo","template":"<id>","index":3}}`, `"in_use"`, `"unauthorized"`,
`{"error":…}`. `created` names the agent made: its `template` and `index`, which reach it for as long as it
exists (`{"template":…,"index":…}`), and its `name`, absent when the create gave none. Without a name, the
`template` and `index` it answers are the only way to the agent. **A create starts nothing that is lazy.** An
eager agent's container is started with it (its log's `deployed` says `"cause":"create"`), and so is each eager tool
of its template, whether the agent itself is lazy or not. The public URLs of its tools open with it too. The agent has no
account. Its program may still put requests to the civilization over its own civilization connection, as a tool's may,
each put to its template's authorizer first: see "What an agent may ask".

## Lazy and eager agents

How an agent's container is kept running is its image's choice: the `mode` its `DIVERGE.md` states,
`"lazy"` or `"eager"` (read it with `diverge run images read --info`, see `diverge-images`). No template
and no create says another.

- **Lazy**: the container runs while something holds it — a message on its way or a run in progress, an
  `agents connect` scope, a file operation, an `exec` or `terminal`, a scope its own program has open on its civilization connection, a run its own program asked for —
  and is stopped once the civilization's `idle_seconds` pass with nothing holding it. The next use starts it
  again.
- **Eager**: the container is always running, for as long as the agent exists. It is started when the
  agent is created, started again whenever its container ends, and
  started at every start of the civilization. The idle time never stops it. Deleting the agent stops it.
- **Up is not active.** An eager agent is `active` only while a run is in progress, exactly as a lazy
  one: it sits deployed and inactive until a message arrives, or until its own program asks for a run of
  its own (an agent program does so by `POST /autonomous` inside its container: see `diverge-images`).
  So an eager agent can work with nobody messaging it, when its image is built to.
- **The log tells them apart.** An eager agent's `deployed` says `"cause":"create"` for its first start
  and `"cause":"restart"` for every start after its container ended or the civilization started; a lazy
  agent's says what used it.

## Getting and listing

```bash
diverge run agents get '{"agent":{"name":"echo"}}'            # {"found":{…}} or "not_found"
diverge run agents list                                        # every agent, then "listed"
diverge run agents list '{"active":true,"all_tags":["crew"]}'
diverge run agents list --watch '{"templates":["<id>"]}'       # stays open: added / changed / removed
```

A list prints `{"added":{…}}` per agent, oldest first, then `"listed"`, and ends there unless `--watch`.
Each item is the agent itself, as `get`'s `{"found":{…}}` is. It carries `name`, `template`, `index`, `creator`, `created`, `active`, `last_active`, `deployed`,
`last_deployed`, `provider`, `logs_index` (the index of its latest log entry), `tools` (the tools **attached** to it: an
object keyed by tool template id, each value `{}`; absent when empty) and `tags`. The tools its template lists are not
in `tools`: read them with `agents templates get`. All of them, however it has them, are in `diverge run tools list '{"arguments":false,"agents":["<name>"]}'`.

Filter members (all optional; lists match any one of, except `all_tags`): `names`, `templates`, `creators`,
`active` (`true`, `false`, `"ever"`, `"never"`), `deployed`, `tool_templates` (has a tool of any of these
tool template ids, by its template or attached), `all_tags`,
`any_tags`, `created_from`, `created_to`, and `count` (keep to the first N that match).

`active` means a loop is running, or an MCP exchange the agent's own container asked for is in flight.
Nothing else makes an agent active, and from outside only a message does: not a file operation, not
`agents connect`. From inside, the agent's own program may start a run of its own. `deployed` means the
container is up. An agent can be deployed and inactive (held by a use, idling before it is stopped, or
eager and waiting).

## Renaming

```bash
diverge run agents rename '{"agent":{"name":"echo"},"name":"echo-2"}'
diverge run agents rename '{"agent":{"name":"echo-2"},"name":null}'     # no name from now on
```

Answers: `"renamed"`, `"not_found"`, `"in_use"` (the name is another agent's), `"unauthorized"`, `{"error":…}`.

- Allowed whatever the agent is doing: container down, up, or mid-turn. Nothing it is doing is interrupted.
- From the answer on, everything the agent sends and every call it makes carries the new name. Log entries
  and messages from before keep the name they were made with.
- The old name is free at once. A request that still uses it answers `"not_found"`, or reaches whichever
  agent was given it since.
- `name` left out is the same as `null`: the agent is left with none, and is reached by its template and
  index alone. Note them first (`agents get`).
- The agent's program is not told. Neither is the program of an `instance` tool, which learns its owner's
  name when its container starts.

Nothing the template says ever changes: image, limits, arguments, tools. For different ones, make a new template
and a new agent.

## Giving and taking tools

```bash
diverge run agents attach '{"agent":{"name":"echo"},"template":"<tool template id>"}'
diverge run agents detach '{"agent":{"name":"echo"},"templates":["<tool template id>","<another>"]}'
```

These are the tools attached to this one agent, beside those of its template. Both commands are allowed whatever the
agent is doing: container down, up, or mid-turn.

- **`attach` takes one tool.** The template must exist (`tools templates create`). On a running agent the
  tool is deployed and waited for, then served, and the agent is told its tool list changed; a tool that
  cannot be deployed is not attached, and the agent never sees it. On a stopped agent only the record is
  written and the next start deploys it. Answers: `"attached"` (also when it was already), `"in_template"` (the
  agent's template lists it, so the agent has it already and for good; nothing was done), `"not_found"` (no
  such agent), `"template_not_found"`, `"unauthorized"`, `{"error":…}`.
- **`detach` takes a list, and is all or nothing.** While this agent has a tool call or a resource read
  unanswered in any of them, the answer is `{"active":{"templates":[…]}}`, naming those, and none is taken:
  wait and ask again. Where the agent's template lists any of them, the answer is
  `{"in_template":{"templates":[…]}}`, naming those, and none is taken either: ask again without them. A tool nothing has any more is
  kept, with its data: attach it again and it is the same tool. Answers: `"detached"` (also for tools it did not have), `"not_found"`, `{"active":…}`, `{"in_template":…}`,
  `"unauthorized"`, `{"error":…}`.

The full rules, owners and what happens to a tool's data are in `diverge-tools`.

## Deleting, tagging

```bash
diverge run agents delete '{"agent":{"name":"echo"}}'   # "deleted" | "not_found" | "active" | {"in_use":{…}}
diverge run agents tag    '{"agent":{"name":"echo"},"tags":["crew","blue"]}'   # "tagged"
diverge run agents untag  '{"agent":{"name":"echo"},"tags":["blue"]}'          # "untagged"
```

- Delete is irreversible: the container is stopped, the record goes, the name is free. Its
  `{"template","index"}` is never given to another agent. An agent that is active answers `"active"`
  and is left alone; so does one with a tool that would be deleted with it
  and that has a call or a read unanswered. Wait and retry.
- An agent that owns a tool an account or a template names as its `authorizer` is not deleted: `in_use` names them
  (`accounts`, `agent_templates`, `tool_templates`). The exception is a tool template that only this agent uses: it is
  deleted with the agent, and its tools with it. See `diverge-access`.
- **Its tools go with it.** Every tool the agent owns (an image whose `scope` is `instance`) is deleted with
  it, with that tool's `instance` database. A tool it shared is kept, whether
  anything else has it or not, unless its template is deleted as above.
- Tags are plain strings. Tagging an existing tag, or untagging an absent one, is not a failure. Tags are
  what list filters select by, and an authorizer may go by them.

## Messaging

One command, `agents message`, asks an agent one of two things, by the body's `type`:

- `"type":"chat"`: a message that joins the agent's conversation. Everything below, up to
  [Structured decisions](#structured-decisions), is about chat.
- `"type":"structured_decisions"`: a prompt and typed questions, answered with numbers.

Add `"watch":true` to either to get the agent's log for that request back in place of the one-line fate:
see [Watching](#watching).

```bash
diverge run agents message '{"agent":{"name":"echo"},"type":"chat","content":[{"type":"text","text":"hello"}]}'
# "delivered"
```

`content` is an ordered list of MCP content blocks, relayed to the agent's program verbatim:

| block | shape |
|---|---|
| text | `{"type":"text","text":"…"}` |
| image | `{"type":"image","data":"<base64>","mimeType":"image/png"}` |
| audio | `{"type":"audio","data":"<base64>","mimeType":"audio/wav"}` |
| resource | `{"type":"resource","resource":{"uri":"file:///a.txt","mimeType":"text/plain","text":"…"}}` (or `"blob":"<base64>"` in place of `text`) |
| resource link | `{"type":"resource_link","uri":"https://…","name":"…"}` |

Rules:

- **One request, one answer** (unwatched): `"delivered"`, `"unauthorized"`, `"no_chat"`,
  `{"unsupported_modalities":{"prompt":[…],"instruction":[],"choice":[]}}` or `{"error":…}`. `delivered` means the agent's
  program accepted the message (the loop it started took it, or it went onto the program's own queue). It
  does not mean the agent has answered. The answer is in the log.
- **Nothing takes a message back.** There is no cancel and no dequeue.
- **The first message starts the container, and every tool the agent has**: the tools its template
  lists and the tools attached to it (either scope, lazy or eager). They
  are started together, and all are waited for. **If any one cannot be deployed, the agent's start fails**, naming that tool, and the message answers
  that `{"error":…}`. The same start, with the same rule, is what a file operation, `exec`, `terminal`
  or `agents connect` runs on an agent that is down.
- **A message for an agent that is already up** first brings back any tool it has that has gone down
  since. One that cannot be brought back fails the message, and nothing is delivered.
- **The agent holds its tools** while it is starting, while a message is on its way
  into it, and while it is active. A start for anything but a message lets them go when it finishes, and
  each then idles out by itself.
- The request waits for all of that, however long it takes; use `--timeout` if you need a bound. An
  abandoned request does not recall the message.
- **Order**: messages from the same sender to the same agent are delivered in order, whether the agent is on
  this civilization or on another one reached with the same `relay`.
  - **Each CLI command is its own connection**, so commands run at the same time may arrive in any order. When
    order matters, run them one after another, each only after the one before has answered.
- **Joining**: messages that are waiting while the agent starts are joined, in order, into its first turn as
  one user message. Text parts stay separate blocks.
- **Idle stop**: once a lazy agent is inactive and unused for the civilization's `idle_seconds` (default 10), its
  container is stopped. An eager agent's never is: see "Lazy and eager agents". A scope the agent's own program has open on its civilization connection counts as use:
  it holds the container up without making the agent active, an endless stream included. The record, the conversation and what it kept in Postgres persist; the next
  message starts it again. Files written only to the container's own disk are gone with the container.
- **What the agent takes**: the civilization holds the message to the `chat` of the agent's image's `DIVERGE.md`
  before sending anything. `"no_chat"`: the image does not chat, and no message is taken.
  `{"unsupported_modalities":{"prompt":["audio"],"instruction":[],"choice":[]}}`: the message carries an image, audio or a file (a resource with
  `blob` that is neither `image/*` nor `audio/*`) that the image's `prompt_modalities` says `false` to; the
  whole message is refused. Either way nothing was started and the agent's log has no line of it. Text, a
  text resource and a resource link are always taken.
- **Errors**: no such agent is an `{"error":…}` here (not `"not_found"`); so is an image that refuses a block
  kind it cannot take (the whole message is refused), and a run that could not start (arguments the image refuses,
  a tool of its that did not deploy, no capable provider). The same failure is kept in the agent's log.
- **A message is at most 64 MiB**, everything in it included, images and files as the base64 they are sent in. A
  larger one is an `{"error":…}` and is not sent. For anything large, `agents upload` the file and name its path in the
  message.
- **One piece of an agent's output is at most 64 MiB** too. A larger one is lost: the agent's log has an `error` that
  says so in its place, and the agent goes on.
- A first message that fails with "connection ended before the channel answered" usually means its
  tools were still deploying. Send it again.

### Structured decisions

```bash
diverge run agents message '{
  "agent": {"name": "judge"},
  "type": "structured_decisions",
  "content": [{"type":"text","text":"Review this pull request."}],
  "questions": [
    {"id":"risk","type":"noul","instructions":[{"type":"text","text":"How risky is merging it, from 0 to 1?"}]},
    {"id":"verdict","type":"choice","instructions":[{"type":"text","text":"What should happen?"}],
     "options":[{"value":"merge"},{"value":"revise","description":[{"type":"text","text":"Send it back with comments."}]}]},
    {"id":"quality","type":"score","instructions":[{"type":"text","text":"Rate the code."}],
     "levels":[[{"type":"text","text":"Poor"}],[{"type":"text","text":"Fine"}],[{"type":"text","text":"Excellent"}]]}
  ]
}'
# "delivered"
```

`content` is the prompt, the same blocks as chat. Each question has an `id` (the key its answer comes back
under), a `type`, and `instructions` (content blocks):

| `type` | adds | answered with |
|---|---|---|
| `noul` | nothing | `{"noul": 0.25}` |
| `choice` | `options`: each `{"value": "<text>", "description"?: [blocks]}` | `{"choice": "<value>", "probabilities": {"<value>": 0.7, …}}` |
| `score` | `levels`: each a list of blocks | `{"score": 1.7, "probabilities": [0.1, 0.2, …]}` |

`choice` and `score` are **computed by the civilization** from the probabilities when it writes the answer to the
agent's log; the agent's program states only probabilities:

- `choice` is the option with the highest probability. On a tie, the one that sorts first alphabetically
  (byte order). With no probabilities, `""`.
- `score` is the sum of each level's probability times its position, **the first level counting 0**. Three
  levels with probabilities `[0.1, 0.2, 0.7]` score `0.2×1 + 0.7×2 = 1.6`.
- Nothing is checked against the question: probabilities that do not sum to 1, a key that is no option, or
  a wrong number of levels are computed as given.

Rules:

- **Unwatched, the answer is the decision's fate, not the agent's answers**: `"delivered"`, `"unauthorized"`,
  `"no_structured_decisions"`, `{"unsupported_modalities":{"prompt":[…],"instruction":[…],"choice":[…]}}` or `{"error":…}`.
  The agent's answers are in its log (see `diverge-logs`); `"watch":true` streams them to you.
- **The image must declare them.** `"no_structured_decisions"` when the image's `DIVERGE.md` says
  `structured_decisions: false` (every image in this repository does, so nothing here answers one yet).
- **The questions are validated before anything is sent**; a fault is
  `{"error":{"kind":"questions","question":"<id>","error":"…"}}`:
  - at least one question; ids non-empty and distinct;
  - `instructions` non-empty;
  - a choice has at least two options, each `value` non-empty and distinct within the question, each
    `description` absent or non-empty;
  - a score has at least two levels, each non-empty.
  - "Non-empty" means at least one block that is not an empty text block. Whitespace counts and nothing
    is trimmed; any image, audio, resource or link counts.
- **Modalities**: `content` is held to the image's `structured_decisions.prompt_modalities`; every
  question's `instructions` to its `instruction_modalities`; every option `description` and every score
  level to its `choice_modalities`. The answer lists what was carried and not taken, by where.
- **Order**: chat messages and decisions to one agent are taken in one order, the order the civilization
  received them in, whichever each is (see **Order** under [Messaging](#messaging)). Chat and decisions
  never share a run. A decision starts a run of its own, or joins one a decision started, where the agent
  answers several at once if its image can (an image that cannot takes them one at a time). It waits for
  a chat run to end, and a chat sent after a decision waits for the decisions' run to end. So
  `"delivered"` for either can come long after it was sent.
- **Answers carry their decision's key**, so answers said in any order still land on the right decision:
  the log gives each the `id` of the decision it answers.
- Nothing takes a decision back.

### Watching

`"watch":true` ties what you sent to what the agent did with it. The command then prints the part of the
agent's log that belongs to your request, one line per entry, in the same `{"item":{"agent":{…}}}` shape
`diverge run logs list` prints, and exits by itself:

```bash
diverge run agents message '{"agent":{"name":"echo"},"type":"chat","watch":true,
  "content":[{"type":"text","text":"hello"}]}' \
  --jq '.item.agent | select(.type=="assistant_text_content") | .text'
```

- **The first line is your request, echoed**: for chat, its first `user_*` entry; for a decision, its
  `user_structured_decisions` entry (its `id` is the one the answer carries). No `"delivered"` is printed.
- **Then every entry the log takes after it**, yours or not (the agent's text, tool calls, errors, another
  sender's message that joined the same run), through the last:
  - chat: the first `inactive` after the echo, which is the end of the run your message landed in;
  - decision: the `structured_decisions_response` with the echoed decision's `id`. If the agent never
    answers, the first `inactive`. The last line's `type` tells you which.
- **Nothing is printed before the echo.** A message waiting for the container to start, or behind a
  decision, prints nothing until it is taken up; entries from runs before its own are not yours and are
  not printed. A chat that joins a run already going gets that run from its echo on, not from its start.
- **A request that never reaches an echo prints one line**: the refusal or `{"error":…}` it would have had
  unwatched (a run that could not start is an `{"error":…}` with the start's own reason), or `"dropped"`.
- **`"dropped"`**: the agent's program accepted the request and its run ended (or went idle twice) without
  ever echoing it. It will not show up later: a request belongs to the one run it was delivered into.
  Treat it as not handled and send it again.
- Stopping the command (or `--timeout`) ends the watch only. The request still goes to the agent.
- If the entries are deleted (`logs agents delete`) before they were printed, they are not printed; where the
  `inactive` was one of them, the command ends without it.

Read the reply:

```bash
diverge run logs list '{"of":{"type":"agent","name":"echo"}}'
diverge run logs list '{"of":{"type":"agent","name":"echo"},"watch":true,"include":["assistant_text_content"]}'
```

## The lifecycle, as the log shows it

Only the civilization writes these four items, in this order, per run of the container:

```
deployed            container is up on a provider (names the provider)
  active            a loop began, or an exchange the agent's own container asked for is in flight
    user_text_content / assistant_* / tool_response …
  inactive          the work ceased; the idle clock runs from here
  active … inactive (again, for each further stretch of work)
undeployed          container is down: {"interrupted":false} and no "reason" when it was asked to stop
```

- `undeployed` with a `reason` is an unexpected end: `provider_lost` (the connection the run was on ended, whatever other connections the civilization has to that provider), `provider_disabled`,
  `provider_edited`, `civilization_stopped`, `civilization_died` (the civilization was killed; the entry was written at its next start, so its time is the restart's), `exited` (the container exited by itself) or `failed` (an `error`
  item just before says how). `interrupted: true` means it was working when it went down.
- `deployed` carries `cause`, what found the container down and started it: `message`, `connect` (an `agents connect` scope opening), `create` (an eager agent was created, and its container started with it), `restart` (an eager agent was started again: after its container ended, or at the civilization's start), or one of `download`, `upload`, `transfer`, `filetree`, `exec`, `terminal`.
- A run that never came up keeps an `error` item and no `deployed`. An eager agent that keeps failing to
  start keeps one `error` whose `count` rises with each try (see `diverge-logs`).
- A `command` item (`path`, `request`, `authorizer`, `authorized`, `authorizer_error` when there was no answer, and `authorizer_message` when a refusal came with one) is one request the agent's own container put to the
  civilization. It makes the agent neither active nor inactive.
- Each user part carries `sender` (who sent the message) and `key` (which message it belongs to). One the
  agent's program emitted for no message enqueued on that run carries neither.

`diverge-logs` covers the log read in full (spans, `types`, `last`, `count`, `watch`), and deleting its oldest entries
with `logs agents delete`, also while the agent runs.

## MCP as an agent: `agents connect`

Runs one MCP exchange exactly as the agent's own container would: the same merged tool list, the same names,
logged in each tool's log as the agent's call. Use it to see what an agent can call, or to drive a tool by
hand as that agent. Body is `{"agent":<reference>}`; the exchange is the subcommand. Each CLI command opens
one connect scope, runs its one exchange and closes it.

```bash
diverge run agents connect list-tools '{"agent":{"name":"echo"}}'
diverge run agents connect call-tool --name memory_remember --arguments '{"text":"hi"}' '{"agent":{"name":"echo"}}'
diverge run agents connect list-resources '{"agent":{"name":"echo"}}'
diverge run agents connect read-resource --uri 'memo://1' '{"agent":{"name":"echo"}}'
```

- Output is the MCP result's own JSON. `list-tools` and `list-resources` print one page; pass the result's
  `nextCursor` as `--cursor` for the next.
- Tool names are `<prefix>_<tool name>`, the prefix being the name the serving tool's own MCP server gives itself (see
  `diverge-tools`). Each listed tool also says who serves it under `_meta` → `diverge.network`.
- **Opening the scope deploys the agent** if its container is down (the ordinary start, with every tool it
  is served) and **holds the container up for as long as the scope is open**, with or without an exchange in
  flight. The idle countdown starts when the scope closes.
- **Nothing on it makes the agent active** or keeps it active, and nothing of it is written to the agent's
  log. An agent held only by a connect can be renamed, or deleted, which ends the scope.
- An exchange holds the tool it reaches while it is in flight, and deploys that tool if it is down.
- The scope ends when the client disconnects, when its connection ends, or when the agent's container ends.
  A container that ended is not started again under an open scope.
- The connect itself answers `"not_found"`, `"unauthorized"` or `{"error":…}` when it cannot be opened; a
  container that will not start, a tool it is served that cannot be deployed among the reasons, is that
  `{"error":…}`.
- The wire has a fifth exchange, the notifications stream. The CLI does not carry it.

## Files in the container

All paths in bodies are arrays of components from the container's root (`["workspace","out.txt"]`), never
strings with `/`. No component may be empty, `.` or `..`.

```bash
# the whole tree, once (add --watch to keep getting changes)
diverge run agents filetree '{"agent":{"name":"echo"}}'

# download a file, or a directory (path [] is the whole root)
diverge run agents download --path ./out.txt '{"agent":{"name":"echo"},"path":["workspace","out.txt"]}'
diverge run agents download --path ./ws      '{"agent":{"name":"echo"},"path":["workspace"]}'

# upload one file; --path is the local file
diverge run agents upload --path ./in.txt '{"kind":"file","agent":{"name":"echo"},"path":["workspace","in.txt"]}'

# upload a directory; --path is the local directory, "files" names each file beneath it
diverge run agents upload --path ./src '{"kind":"directory","agent":{"name":"echo"},"path":["workspace","src"],"files":["main.py","lib/util.py"]}'

# copy container → agent | tool, without the bytes reaching you
diverge run agents transfer '{"agent":{"name":"echo"},"path":["workspace"],"to":{"agent":{"name":"keeper"},"path":["backup"]}}'
```

- A container that is not running is **started for the operation and stopped after it**, so these read the
  image, not the previous run's own disk. That start deploys every tool the agent has
  and fails, with the operation, if any one cannot be deployed.
- `filetree` shows the whole container; one snapshot line, then changes under `--watch`.
- `download` prints one line per file written. `"not_found"` is no such agent or nothing at the path. A
  directory with no files prints nothing.
- `upload` replaces each file whole and makes parents. A directory's `files` are `/`-separated paths from the
  directory's root; at least one, none twice. Answers `"uploaded"`, `"not_found"`.
- `transfer` destinations: `{"agent":<ref>,"path":[…]}`,
  `{"tool":{"template":…,"owner":…},"path":[…]}`.
  Answers `"transferred"`, `"not_found"`, `"no_destination"`. Existing files at the destination that the source lacks stay.

## exec, terminal

```bash
# one command, no shell in between; JSON lines by default
diverge run agents exec '{"agent":{"name":"echo"},"argv":["ls","-la"],"cwd":["workspace"],"env":{"LANG":"C"}}'
# {"stdout":"<base64>"} … {"exited":0}

# the command's own output and exit code
diverge run agents exec --raw '{"agent":{"name":"echo"},"argv":["sh","-c","cat /etc/os-release | head -3"]}'

# an interactive shell: stdin goes to it, its output to stdout, exit code is the shell's
diverge run agents terminal '{"agent":{"name":"echo"},"cols":120,"rows":40}'
printf 'ls /\nexit\n' | diverge run agents terminal '{"agent":{"name":"echo"},"cols":120,"rows":40}'

```

- `exec`: `argv` is required and run as is (use `["sh","-c","…"]` for pipes). `cwd` and `env` are optional.
  Without `--raw`, stdout and stderr arrive base64-encoded, ending with `{"exited":<code>}` or
  `{"signaled":<signal>}`. Ending the command kills the one in the container.
- `terminal`: `cols` and `rows` are required. When stdin ends the shell receives Ctrl-D. Piped use is
  possible but output is a terminal's (escape codes). Prefer `exec` for scripted work.
- Both start a stopped container and hold it up while they run.
- An agent has no `frontend` and no `api`: those are a tool's alone (`diverge-tools`), and an agent image's
  `DIVERGE.md` may state neither. An agent whose program needs a page or an HTTP interface needs a
  tool that has one, listed on its template, and reaches it with `tools api`.

## What an agent may ask

An agent's program may put requests to the civilization over its own civilization connection, as a tool's may. Each
one is put to the `authorizer` of the agent's template first, and served or refused as that says (`diverge-access`).

- The image has no say in it, and declares nothing of what it will ask. Its `DIVERGE.md` should say what it needs.
- It may ask anything an account may, when it is authorized: attach a tool to itself (`agents attach`), use a tool's
  `frontend` and `api` (the tool is told the caller is this agent, see `diverge-tools`), message another agent.
- **Its tools have authorizers of their own**, each stated by its tool template. A tool whose authorizer is `"admin"` may
  do everything, whatever the agent's own authorizer is.
- The program is told which record it is when it registers: its template's id and its own `index`. It is not told
  its tools' template ids: an image that needs one takes it as an argument, or asks for its own template
  (`agents templates get`), which its authorizer must allow. With one, it can name the tool it owns, each `{"template":"<tool template id>","owner":{"agent":{"template":"<its template>","index":<its index>}}}`.
- A scope the program has open on its civilization connection holds the container up, without making the agent
  active. A program that wants its container to go idle closes its streams.
- Every request the agent's container puts to the civilization is kept in the agent's own log as a `command`
  item, with the authorizer asked and whether it was authorized.
- An agent can also be asked: a request's `to` may name agents, and an agent's program lists the
  requests addressed to it. See `diverge-access`.

## memory-usage, disk-usage

```bash
diverge run agents memory-usage '{"agent":{"name":"echo"}}'   # {"usage":{"bytes":183500800}}
diverge run agents disk-usage   '{"agent":{"name":"echo"}}'   # {"usage":{"bytes":52428800}}
```

- Each is one poll: the provider's reading of the agent's container right now, in bytes.
- `memory-usage` is the memory the container holds. `disk-usage` is what it has written to its own disk:
  not its image.
- **Neither starts the agent.** An agent with no container running answers `"not_deployed"`, and a poll
  does not keep a container up or reset its idle clock.
- `"unsupported"` means the provider it runs on does not measure that number.
- Nothing is stored and there is no history, peak or average. A tool that wants those polls and keeps them.
- A reading takes the provider a second or more, the disk one longer the more the agent has written. Do not
  poll every few seconds.

## Reference files

- [references/answers.md](references/answers.md) — every leaf with its body and every answer it can print.

## Not verified

- The exact JSON of the line `download` prints per file written (it carries the file's path and byte count;
  run `agents download response-schema`).
- That a stopped container's own disk is discarded (so only the agent's and the tools' databases and the log carry
  state between runs). This follows from the template and create documentation ("its state is its
  conversation … and nothing on any provider's disk") but was not tested.
- `agents terminal` was not run live while writing this; behaviour is from the CLI and
  SDK source.
- The installed binary's `agents message response-schema` may still describe a cancel; the source has none,
  and the rules above follow the source.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
