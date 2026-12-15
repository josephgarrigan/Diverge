# The example images under `diverge-examples/`

Seven small images that show what a tool or an agent container can be. All take `arguments` `{}`
(any member is refused, so a misspelled setting is never silently ignored) and take **no credential**.
Build each from the workspace root: `-f diverge-examples/tools/<name>/Containerfile .` (`diverge-examples/agents/human/Containerfile` for `human`) (see the main file).

Six are **tools** (`"type":"tool"` in their `DIVERGE.md`), one is an **agent**. An agent can come to have
any tool image either way: its own image declares a tool template of it as a dependency, or its record
lists one (`agents edit`, in `diverge-tools`). It is the same kind of tool either way. In the setups below
five are declared: an agent declares them in its own `arguments.dependencies` (`human-desk` is declared by
the `human` agent's own program), and the daemon deploys them. One, `chat`, is listed on an agent by hand.

The mode and scope below are what each tool image's own document states. No template says another, and
they apply however an agent came to have the tool. Each tool's MCP server names itself after the image
(`courier`, `taskboard`, `memory`, `alarm`, `chat`, `human-desk`), and that name is the prefix an agent
sees its MCP tools under: `memory_remember`, `chat_send_message`.

| image | kind | mode / scope | permissions it declares at registration | database |
|---|---|---|---|---|
| `courier` | tool | eager, `template` | `get`, `list`, `message` over agents `attached` and over agents `never_active` | yes |
| `taskboard` | tool | eager, `template` | none | yes |
| `memory` | tool | lazy, `instance` | none | yes |
| `alarm` | tool | eager, `template` | `message` over agents `attached` | yes |
| `chat` | tool, frontend | eager, `instance` | `get`, `list`, `message` over agents `attached`; `get` over agent templates (any); `read` over providers; `relay` over remote daemons | yes |
| `human-desk` | tool, frontend and API | eager, `instance` | none | yes |
| `human` | agent | — | `api` over the tools `attached` to it | — |

Each tool image states `"memory":268435456,"disk":268435456`; `human` states
`"memory":536870912,"disk":1073741824`. Every body below gives `"extra_memory":0,"extra_disk":0`: what
the image needs and no more.

A container's permissions are declared by its own program each time it starts, a tool's and an agent's
alike; neither a template nor a create states them. "Database" means the program keeps its state in Postgres, reached through the proxy,
in one of its three databases (see `postgres` in `diverge-storage`): `courier`, `taskboard` and `alarm`
in `template`, the rest in `instance`.

In every dependency entry below, `<digest>` is that image's digest and the `references` entry names a
registry the provider lists.

## courier — an inbox between agents

Agents open conversations with one another on a topic and reply inside them. Mail is kept in the
courier's database, never put into an agent's conversation. When a message arrives the courier sends
the recipient exactly:

```text
<courier>
You have a new message
</courier>
```

and the daemon starts the recipient if it is not running.

| tool | parameters | does |
|---|---|---|
| `list_agents` | none | the agents the caller can write to: those that use this courier now, then those that have never run |
| `create_conversation` | `to` (`{"name":…}` or `{"template":…,"index":n}`), `topic`, `text` | opens a conversation with its first message |
| `reply` | `conversation`, `text` | adds a message to one of the caller's conversations |
| `list_conversations` | `include_read` (default false) | the caller's conversations with unread messages, newest first |
| `list_messages` | `conversation`, `include_read` (default false) | one conversation's unread messages, oldest first, then marks them read |

Dependency entry (put it in each participating agent's `arguments.dependencies`):

```json
{
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/courier" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

- The image's document says `"mode":"eager","scope":"template"`: one courier container and one database for every agent that declares this exact entry, from any
  agent template. The entry's hash is what the mail is kept under, so a different entry (another
  digest, other extras) is a different mail system.
- `attached` reaches agents that have the courier, declared or listed; `never_active` reaches
  agents that have never run, so they can be written to before their first start. An agent that has
  run and does not have the courier is reachable by neither.
- Every sender is recorded as the daemon attests the caller. Only agents may use it.

## taskboard — a shared board of tasks

Agents post tasks, claim them, complete or release them, and comment on them. Pull only: nothing is
sent to an agent when the board changes.

| tool | parameters | does |
|---|---|---|
| `create_task` | `title`, `detail` | posts an open task; answers its id |
| `list_tasks` | `state` (`open`, `claimed`, `done`; optional), `limit` (default 50) | the board's tasks, oldest first |
| `claim_task` | `task` | claims an open task for the caller (atomic: two claimants never both hold it) |
| `complete_task` | `task`, `result` | completes a task the caller holds |
| `release_task` | `task` | puts a task the caller holds back to open |
| `delete_task` | `task` | deletes a task the caller posted, with its comments |
| `create_comment` | `task`, `text` | comments on a task |
| `list_comments` | `task` | a task's comments, oldest first |

Dependency entry:

```json
{
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/taskboard" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

- The image's document says `"mode":"eager","scope":"template"`: one container for every agent that
  declares this exact entry, from any agent template. The board is kept in the tool's `template`
  database, so a different entry is a different board. An entry cannot say another scope.
- Only the holder completes or releases a task; only the poster deletes one. Only agents may use it.

## memory — a notebook that outlasts the conversation

| tool | parameters | does |
|---|---|---|
| `remember` | `text`, `tags` (default none) | keeps a note; answers its id |
| `recall` | `query` (optional), `tags` (default none), `limit` (default 20) | notes carrying every tag given; with `query`, those whose text matches it as a web search (quoted phrases, `or`, `-` to exclude), best match first; without, newest first |
| `forget` | `id` | deletes a note |

Dependency entry:

```json
{
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/memory" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

- The image's document says `"mode":"lazy","scope":"instance"`: deployed when the agent's container starts, and undeployed once nothing holds it. The notes stay in the
  tool's `instance` database between runs, which is that agent's tool's own.
- The tool tells no caller apart and records no owner: each agent that has it has a notebook of its own.
- The notebook lasts as long as the agent has the tool. An agent that stops declaring it (or declares it
  with different arguments, which is a different tool) loses the notes, unless its record lists the tool.
- The same holds however the agent has it: listed with `agents edit` instead of declared, it is still one
  notebook per agent, because the image's `scope` is `instance`.

## alarm — alarms an agent sets to wake itself

When an alarm is due the tool messages the agent that set it with exactly:

```text
<alarm>
{note}
</alarm>
```

The daemon starts the agent if it is not running, so an alarm wakes an idle agent.

| tool | parameters | does |
|---|---|---|
| `set_alarm` | `note`, and exactly one of `at` (RFC 3339 time), `in_seconds`, `cron` (five fields, UTC) | sets an alarm for the caller; answers its id and when it is first due |
| `list_alarms` | none | the caller's alarms, soonest first |
| `cancel_alarm` | `alarm` | cancels one of the caller's alarms |

Dependency entry:

```json
{
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/alarm" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

- The image's document says `"mode":"eager","scope":"template"`. An eager tool, never lazy: it keeps time while no agent is using it. Every
  alarm wakes only the agent that set it.
- Cron is five fields in UTC; a seconds or year field is refused. An alarm that cannot be sent when
  due is dropped (a recurring one moves on). Alarms that fell due while the tool was down fire once
  when it comes back; missed repeats are skipped. Only agents may use it.

## chat — a person talks to the agent that has it (frontend)

The person writes in the tool's frontend, and the agent is told exactly:

```text
<chat>
You have a new message
</chat>
```

| tool | parameters | does |
|---|---|---|
| `read_messages` | `include_read` (optional, false) | the person's messages to the caller, oldest first; unread ones handed back are marked read |
| `send_message` | `text` | sends the person a message, shown in every open page at once |

Listed on an agent by hand. Its document says `"type":"tool"`, `"mode":"eager"` and `"scope":"instance"`, so
the template states neither, and each agent that has it gets a chat tool of its own. Tool template body for
`diverge run tools templates create`:

```json
{
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/chat" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

Then list the template on each agent that chats
(`diverge run agents edit '{"agent":{"name":"<agent>"},"patch":[{"op":"add","path":"/tools/<tool template id>","value":{}}]}'`),
and open its frontend (`diverge run tools frontend`, naming the tool
`{"template":"<tool template id>","owner":{"agent":{"name":"<agent>"}}}`; see `diverge-tools`). A person's message carries the account the daemon stamped the page's request with;
an agent's, the agent the daemon attested. Every message is kept in the tool's database.

## human and human-desk — an agent with no model: you are the agent (agent, and the tool it declares)

Two images, since an agent has no frontend. `human` is the agent: it has no page, declares one
tool, `human-desk`, and the grant `api` over the tools attached to it. `human-desk`
(`"mode":"eager"`, `"scope":"instance"`, `"frontend":true`, `"api":true`) is the page and the desk
behind it; the agent reaches it over `api`, and the person over `frontend`.

When someone messages the agent, the message waits at the desk until a person answers. The person
writes the agent's replies, calls its tools by hand with JSON arguments, and ends the turn, which
sends everything done back as the agent's turn. Nothing times out.

Agent template body for `diverge run agents templates create`:

```json
{
  "type": "agent",
  "image": { "digest": "<digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/human" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {
    "desk": { "digest": "<human-desk digest>", "references": [{ "registry": "docker.io", "name": "diverge-local/human-desk" }] }
  }
}
```

`arguments.desk` is required: it names the `human-desk` image the agent declares as its desk.

Then `agents create`, give it the tools you want to call as it (`agents edit`, as for `chat` above), and
open the desk's frontend: the `tools frontend` command in `diverge-tools`, naming the desk by its template
id (the agent's `dependencies` entry on `agents get`) and the owner `{"agent":{"name":"<the agent>"}}`, or
its frontend tab in diverge-viewer.
