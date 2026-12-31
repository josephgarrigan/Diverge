---
name: diverge-logs
description: Observing a running Diverge civilization. Covers `diverge run logs list` (the one log read for an agent, a tool or an account's command log; index and time ranges, `types` to include or exclude, `last`, `count`, `watch`; what every log entry type means), `diverge run logs accounts delete`, `diverge run logs agents delete` and `diverge run logs tools delete` (deleting accounts', agents' and tools' logs, oldest entries first), `diverge run logs size` (how much disk logs take up), `diverge run events list` (the graph of who sent to whom, parties and counts), `--watch` on list commands and the added / changed / removed / listed frames, `diverge run info`, and `--jq` recipes for common questions. Load it when asked what an agent said or did, whether an agent or tool is deployed or active, why a container stopped, who messaged whom, which tool calls were made, which requests an account made or was refused, to follow a log or a list live, to delete old entries of an account's, an agent's or a tool's log, to see how much disk logs take up, to wait for an agent's reply, or to check that a civilization is up and which version it is.
---

# Diverge logs, events, watching

The civilization keeps three kinds of record of what happened:

- **Logs**, one per agent, per tool and per requester. An agent's log is its whole conversation plus its
  container's life. A tool's log is every call and read routed into it. An account's
  **command log** is every request it put to the civilization and whether it was let through; a container's own
  requests are `command` items in its own log, a tool's in the tool log and an agent's in the agent log.
- **Events**, one graph: an edge per (sender, receiver) pair with a count. It says that exchanges happened
  and how often, never what they carried or when.
- **Lists**, which every family has, and which can be kept open (`--watch`) to see records change.

Commands are `diverge run … '<JSON body>'`; each answer is one compact JSON line on stdout. Global options
go right after `run`: `--civilization`, `--account`, `--jq`, `--timeout`.

## How answers print (read this once)

- An answer with a payload is an object with one member named for the variant: `{"found":{…}}`,
  `{"added":{…}}`, `{"item":{…}}`, `{"error":…}`. An answer without one is a **bare string**: `"listed"`,
  `"watch"`, `"unauthorized"`, `"not_found"`.
- `--jq '<filter>'` runs over every line. Each value the filter yields is printed as JSON on its own line; a
  line the filter yields nothing (or only `null`) for is not printed. Output is always JSON, so strings keep
  their quotes; strip them with `| tr -d '"'` or a local `jq -r .`.
- **Because some frames are bare strings, use `?`**: `--jq '.added? | .name'` (a bare `.added` errors on
  `"listed"`). Equivalent: `--jq 'objects | .added | …'`.
- A civilization-side failure is an answer, `{"error":{"kind":"civilization","error":"the agent named is none the civilization has"}}`,
  and the command still exits 0. Check the line, not the exit code. A connection, body or timeout problem
  is the CLI's own error on stderr with a non-zero exit.
- Every body may carry `"justification":"…"`, why you are running the command, for your authorizer to read.
- Every body may carry `"relay":["<civilization id>"]` to read another civilization's logs, events or lists
  (`diverge-civilizations`).

## 1. `diverge run logs list`

One request for every log. `of` names the subject; everything else narrows.

```bash
diverge run logs list '{"of":{"type":"agent","name":"echo"}}'                       # the whole log, oldest first
diverge run logs list '{"of":{"type":"agent","name":"echo"},"logs_index_from":120}'  # from entry 120 on
diverge run logs list '{"of":{"type":"agent","name":"echo"},"include":["assistant_text_content"],"count":5}'
diverge run logs list '{"of":{"type":"agent","name":"echo"},"last":20}'              # the newest 20 entries, oldest first
diverge run logs list '{"of":{"type":"agent","name":"echo"},"last":20,"exclude":["active","inactive"]}'
diverge run logs list '{"of":{"type":"agent","name":"echo"},"created_from":"2026-11-10T06:00:00Z","created_to":"2026-11-10T07:00:00Z"}'
diverge run logs list '{"of":{"type":"agent","name":"echo"},"logs_index_from":178,"watch":true}'   # then follow live
```

Answers: `{"item":{"<subject kind>":{"logs_index":…,"created":…,"type":…, …}}}` per entry;
`"watch"` once, between history and live entries, only when watching; `"unauthorized"`; `{"error":…}` (a
subject that does not exist is an error, not `not_found`).

### Subjects (`of`)

`of` is `type` plus the members of that family's reference, flat:

| `of.type` | Rest of `of` | Log |
|---|---|---|
| `agent` | `"name":…` or `"template":…,"index":…` | agent log |
| `tool` | `"template":"<tool template id>","owner":…` where owner is `{"agent":{"name":…}}` (or `{"agent":{"template":…,"index":…}}`) or `"template"` | tool log |
| `account` | `"issuer":…,"subject":…` | command log |

The `{"template","index"}` form names an agent once and for all; a name is reusable after a delete. A tool
has no name and no index: its template and its owner are all that names it. Logs are removed with their
subject, and can also be deleted by request (section 2). A tool no agent has any more keeps its log until the tool is deleted.

### Filters

| Member | Meaning |
|---|---|
| `logs_index_from`, `logs_index_to` | Inclusive span of entry indexes. Indexes count up from 1 per log and never repeat, even after entries are deleted, so a log may begin above 1, and an agent's or a tool's may skip from the start of a run to a later entry (section 2). |
| `created_from`, `created_to` | Inclusive span of time, RFC 3339 UTC (`2026-11-10T06:00:00Z`). |
| `include` | Only entries of these types, by name (table below): `"include":["<type>",…]`. An empty list sends nothing. A name the log read does not have has no effect. |
| `exclude` | Every entry but these types: `"exclude":["<type>",…]`. An empty list sends everything. Never with `include`: a request holding both is refused. Neither given, every type. |
| `last` | Begin at the last this-many entries that pass the filter, counted from the newest. They are still sent oldest first. With `logs_index_to`, the last this-many at or before that index: the way to page backwards. Fewer coming back than asked means the start of the log was reached. `0` sends no history. |
| `count` | At most this many entries sent, counted after filtering, oldest first. |
| `watch` | `true`: send what matches now, then `"watch"`, then each new matching entry as it lands. |

All are optional and combine (every one given must hold). Entries are always sent oldest first; there is
no reverse order. To read the tail, use `last`. With `watch`, `last` sends that tail, then `"watch"`, then
each new matching entry.

A watch ends on its own when `count` is met, when the log reaches `logs_index_to`, or when the clock
passes `created_to`. With none of those it runs until the command is ended (or the subject is deleted).
**Always give a watch an end**: a `count`, a `logs_index_to`, a `created_to`, or `--timeout <seconds>` on
the command (a timeout ends it with an error on stderr; what was printed stays printed).

### What an agent log holds

Every entry has `logs_index`, `created` and `type`. The common ones:

| `type` | Meaning | Members worth reading |
|---|---|---|
| `deployed` | The agent's container came up on a provider. First entry of every run. | `identity` (the provider), `cause` (what deployed it: `message`, `connect`, a request's name, `create` or `restart` for an eager agent, …) |
| `active` / `inactive` | The agent began / ceased working (a loop running or an MCP exchange in flight). Alternate inside a run. The idle clock runs from `inactive`; an eager agent has none. | |
| `undeployed` | The container went down. Last entry of a run. | `identity`, `interrupted` (was it working), `reason` only when unexpected |
| `user_text_content` | One text part of a message that landed. | `text`, `key` (the message's id), `sender` |
| `assistant_text_content` | Text the agent said. | `text` |
| `assistant_reasoning` | The model's reasoning. | `text` |
| `assistant_tool_call` | The agent called a tool. | `id`, `name`, `arguments` |
| `tool_response` | That call's result. | `id` (the call's), `content`, `isError` |
| `assistant_refusal` | The model declined. | `text` |
| `user_structured_decisions` | A structured decision that landed, whole. | `id` (the log's number for it), `key`, `content`, `questions`, `sender` |
| `structured_decisions_response` | The agent's answers to one. | `id`, `key` (the decision's it answers, as the agent said it), `decisions`: question id → `{"noul":n}`, `{"choice":value,"probabilities":{value:n}}` or `{"score":n,"probabilities":[n…]}`. `choice` (highest probability, alphabetically first on a tie) and `score` (sum of probability × level position, first level 0) are the civilization's, computed as the item is written |
| `notification` | Something about the run itself. | `message`, `is_fatal` |
| `error` | A run that would not start, a message the agent refused, or one piece of its output over 64 MiB. The same error several times in a row is one entry. | `error` (free-form), `count`, `latest` |

Also `user_image_content`, `user_audio_content`, `user_resource`, `user_resource_link`,
`assistant_image_content`, `assistant_audio_content`. The complete tables for all three logs, with every
member and every `undeployed` reason, are in [references/log-entries.md](references/log-entries.md).

Reading rules:

- A run reads `deployed`, then `active … inactive` stretches, then `undeployed`. An `undeployed` with no
  `reason` was expected (idle timeout after `idle_seconds`, or a delete); the agent starts again on its
  next message. A run that never came up leaves an `error` and no `deployed`.
- **Repeated errors are one entry.** An error the same as the entry right before it (also an error, the
  same `error` member for member) is not a new entry: that entry's `count` goes up by one and its `latest`
  becomes the time of this one. Its `created` stays the first time, and that is what `created_from` and
  `created_to` filter on. Anything else in between starts a new entry with `count` 1. An eager agent that
  cannot start retries every 5 seconds, so expect one `error` with a large `count`, not thousands of
  entries.
- **A watch can send an entry again.** While you watch a log (`"watch":true`, or `agents message` with
  `watch`), that repeated `error` is sent again, whole, with the same `logs_index`, each time its `count`
  rises. Keep the later one in the earlier one's place. It does not count toward `count`.
- Only `user_*` entries carry `sender`: `{"type":"client","identity":{…}}` for an account or
  administrator, `{"type":"agent",…}` or `{"type":"tool",…}` for a message sent through the civilization.
- A `user_*` entry has `key` and `sender` together, or neither: one the program emitted with no key, or
  under a key of no message enqueued on that run, is kept with neither.
- A message is the run of `user_*` parts sharing one `key`. Messages that were waiting while the agent
  started are joined into its first turn, so several keys can precede one reply.
- A reply may come as several `assistant_text_content` entries; join the texts between an `active` and the
  next `inactive`. Entries with `parent_tool_call_id` belong to a sub-agent spawned by that tool call.
- **Matching a decision to its answers**: both carry a numeric `id` the civilization assigns as it writes. A
  decision takes the next id (one more than the highest before it, deleted since or not, `0` first). A response whose `key` is
  that of a decision not yet answered takes that decision's id, as long as no `inactive` or `undeployed` came
  between the two: once the agent has ceased, its open decisions are never answered. Any other response (no
  `key`, or a key no open decision has) takes the next id. An agent may answer several decisions at once and in any
  order, so `decision a, decision b, response b, response a, response` (the last with no key) reads
  `0, 1, 1, 0, 2`: a response answers the decision with the same `id`, and a response whose id no
  decision has was unprompted. `"include":["structured_decisions_response"]` in the `logs list` request narrows
  to the answers.
- `_meta["diverge.network"]` on a chunk is the civilization's attestation of which agent spoke.

### What a tool log holds

`deployed`, `active`, `inactive`, `undeployed` (same meaning; `active` = an ask in flight); `call`
(`caller`, `name`, `arguments`) answered exactly once by `call_result` (`call` = the call's `logs_index`,
`result`), `call_error` (`call`, `error`) or `call_interrupted` (`call`); `read` (`caller`, `uri`) answered
by `read_result`, `read_error` or `read_interrupted` (each with `read`); `notification` (`to`,
`notification`); `error` (the civilization's own; `count` and `latest` as an agent's); `command` (a request the tool's container put to the civilization:
`path`, `request`, `authorizer`, `authorized`, `authorizer_error`, `authorizer_message`, as in a command log). `caller` is always an agent,
`{"kind":"agent","template":…,"index":…,"name":…,"image":…}`: the agent whose container made the call or
read, or as which an `agents connect` ran it. `tools/list` and `resources/list` are not logged.

### What a command log holds

One entry type, `command`: `path` (`agents/message`, `accounts/create`, `logs/list`), `request` (the body as
sent, `relay` and `justification` included, with the `arguments` of an `agents templates create` or `tools
templates create`, and every header's value of a tool's `frontend` or `api` request, replaced by `"[redacted]"`), `authorizer` (the one asked, `"admin"` for an administrator), `authorized` (whether the request was served; a
request that was served and then failed is still `true`), `authorizer_message` (what the authorizer said with a refusal, where it said anything) and `authorizer_error` (why the authorizer gave no answer, the requester leaving first included; there only
then, with `authorized` `false`). One entry per request; what the request
came to is not kept. `request.justification` is why the requester said it ran the command. It is never redacted, so put
no secret in one. Requests the civilization could not parse are not kept.

## 2. `diverge run logs accounts|agents|tools delete`

Deletes accounts' command logs, agents' logs or tools' logs, always from the oldest entry on. The accounts, the
agents and the tools themselves stay.

```bash
# Everything up to a time, of two accounts
diverge run logs accounts delete '{"accounts":[{"issuer":"…","subject":"ronald.alice"},{"issuer":"…","subject":"ronald.bob"}],"created_to":"2026-11-01T00:00:00Z"}'
# Up to an entry, of one account
diverge run logs accounts delete '{"accounts":[{"issuer":"…","subject":"ronald.alice"}],"logs_index_to":500}'
# The whole log
diverge run logs accounts delete '{"accounts":[{"issuer":"…","subject":"ronald.alice"}]}'
# An agent's, everything up to a time
diverge run logs agents delete '{"agents":[{"name":"echo"}],"created_to":"2026-11-01T00:00:00Z"}'
# A tool's, everything up to a time
diverge run logs tools delete '{"tools":[{"template":"<tool template id>","owner":"template"}],"created_to":"2026-11-01T00:00:00Z"}'
```

| Member | Meaning |
|---|---|
| `accounts` | For `accounts delete`. Required, at least one. By identity only: to delete by tag, list the accounts first (`accounts list` with `all_tags`) and name them. |
| `agents` | For `agents delete`. Required, at least one, each by its `name`, or by its `template` and `index`. To delete by tag, list the agents first (`agents list` with `all_tags`) and name them. |
| `tools` | For `tools delete`. Required, at least one, each by its `template` and `owner`. To delete by tag, list the tools first (`tools list` with `all_tags`) and name them. |
| `logs_index_to` | The last entry to delete, inclusive, in each log on its own. |
| `created_to` | The latest time to delete, inclusive. An error that was repeated is judged by its `latest`, not its `created`. |

- **With neither limit, the whole log goes.** With both, the earlier one decides.
- **There is no "from".** A log is always deleted from its oldest entry on. Any other member is refused.
- **Deletion is final**, and it is all of the logs named or none. Confirm with the user first.
- The delete's own entry stays, in the log of the account (or agent, or tool) that asked, even where that log is wiped.
- Indexes go on from where they were: after a wipe of a log that reached 500, the next entry is 501.
- **An agent's or a tool's log keeps what is not finished**, as below. Either may be running and working meanwhile;
  that never fails a delete.

**What a tool's log keeps.** It is deleted:

- Up to the first `call` or `read` whose result, error or interruption is missing or past the limit.
  A call and what finished it go together or stay together, so with overlapping calls it may stop well before the
  limit.

**What an agent's log keeps.** What reads as one thing is never cut. It is deleted up to the first of these that does
not end within the limit:

- a tool call, with every piece of it and its `tool_response`, if that came before the next `inactive`;
- a structured decision and its answers, in the same way;
- a run of `assistant_text_content`, of `assistant_reasoning` or of `assistant_refusal`;
- all the `user_*` parts one sender sent, one after another, whether of one message or several.

These overlap, so it may stop well before the limit. While the agent is still at work, it also stops before a call or
a decision with no answer yet, and before a text or a message that is the last thing in the log. Once the agent has
gone `inactive`, those go like anything else. An answer that comes only after that `inactive` is an entry of its own.

**In both:**

- Before that point everything goes, except the `deployed` and the `active` of a run that has not ended by then: at
  most one of each. They are the only entries ever left with a gap after them, and a later delete that reaches
  their `undeployed` and `inactive` takes them.
- What was within the limits and stayed is counted as `skipped`. To clear more, delete again once the work is done,
  or the agent or tool has stopped. Wiping the log of one that is up and idle answers `skipped: 1`, its `deployed`.

Answers: `{"deleted":{"count":1234,"skipped":3}}` (all the logs together; `skipped` is always `0` for accounts);
`{"not_found":{"accounts":[…]}}` (or `agents`, or `tools`), the ones that do not exist, with nothing deleted from any;
`"unauthorized"`; `{"error":…}`.

## 3. `diverge run logs size`

How much disk logs take up in the civilization's database, in bytes.

```bash
diverge run logs size                                                   # every log
# {"bytes":108494848}
diverge run logs size '{"of":[{"type":"agent","name":"echo"}]}'         # one agent's
diverge run logs size '{"of":[{"type":"agent","name":"echo"},{"type":"tool","template":"<tool template id>","owner":"template"},{"type":"account","issuer":"…","subject":"ronald.alice"}]}'   # those three together
```

- `of` is a list of subjects, each as `logs list` names one. Kinds may be mixed, and one named twice counts once.
- **The two forms measure different things.** Without `of`, it is all the disk the logs' table takes, its indexes and
  its free space included. With `of`, it is the entries of those logs alone, compressed as they are stored, so the
  sizes of every log added up come to less than the whole.
- **A delete may not lower the whole.** The database keeps the space for later entries and fills it again. The size of
  the logs deleted from does go down at once.
- A log of a million entries takes a few seconds to measure. The whole is immediate.

Answers: `{"bytes":…}`; `{"not_found":{"of":[…]}}`, those that do not exist, with no size given for the others;
`"unauthorized"`; `{"error":…}`.

## 4. `diverge run events list`

```bash
diverge run events list
# {"added":{"id":65,"sender":{"kind":"account","issuer":"https://identity.diverge.network","subject":"ronald.admin"},
#           "receiver":{"kind":"agent","template":"b6dd4f61…","index":1},"count":85}}
# "listed"
diverge run events list '{"count":20}'                       # the LATEST 20 edges by id
diverge run events list '{"parties":[{"kind":"agent","template":"b6dd4f61…","index":1}]}'   # everything touching one agent
diverge run events list '{"senders":[{"kind":"account","issuer":"https://identity.diverge.network","subject":"ronald.alice"}]}'
diverge run events list --watch                              # then {"changed":{…}} each time a count rises
```

- **An event is one edge**: `id`, `sender`, `receiver`, `count`. The first occurrence adds the edge with
  `count` 1; each later one raises `count`. A thousand messages between one pair is one event.
- **What creates an occurrence**: a message enqueued to an agent (receiver is an agent), an MCP tool call
  into a tool, and an MCP resource read into a tool (receiver is a tool). The event does not say which; the receiver's kind implies it. Nothing else is recorded: no body, no arguments, no
  result, no time.
- **Parties** are named by what never changes, never by name:
  `{"kind":"account","issuer":…,"subject":…}`,
  `{"kind":"agent","template":…,"index":…}`, `{"kind":"tool","template":…,"owner":…}` (owner
  `"template"` or `{"agent":{"template":…,"index":…}}`). To turn an agent party into a name, match `template` and
  `index` against `agents list`; a tool party is already how `tools get` names the tool.
- **Filter**: `parties` (either side), `senders`, `receivers`; every member given must hold. `count`
  bounds only the initial listing, to the latest that many by id; what arrives after `"listed"` is uncapped.
- An edge is removed when either party is deleted (`{"removed":{…}}` when watching).

For "when" and "what", go to the logs: the agent's log has the `user_*` entries with `sender` and time, a
tool's log has each `call` with its `caller`.

## 5. `--watch` on lists

Without `--watch`, a list prints each record as `{"added":{…}}`, then `"listed"`, and the command ends.
With `--watch` the command stays open after `"listed"` and prints every change until it is ended:

| Frame | Meaning |
|---|---|
| `{"added":{…}}` | A record that matches, listed now (initially, or newly matching). |
| `{"changed":{…}}` | A record already listed, whole, as it is now. |
| `{"removed":{…}}` | A record already listed that no longer matches or was deleted, as last sent. |
| `"listed"` | The initial listing is complete. Sent once. |
| `"unauthorized"` or `{"unauthorized_with_message":…}` / `{"unauthorized_with_error":…}` / `{"error":…}` | Your authorizer refused the list / gave no answer / a failure; the list ends. |

Leaves with `--watch`:

- Lists: `accounts list`, `agents list`, `agents templates list`, `tools list`,
  `tools templates list`,
  `providers list`, `civilizations list`, `postgres list`, `postgres compartments list`,
  `events list`, `requests list`. The three lists that return templates (`agents templates list`,
  `tools templates list`, `tools list`) need a body stating `arguments`, for example
  `'{"arguments":false}'`.
- Filetrees: `agents filetree`, `tools filetree` (they end at the
  first snapshot without `--watch`; see `diverge-agents` and `diverge-tools`).

Not watchable this way: `identities list` (one snapshot answer), `logs list` (use `"watch":true` in the body).

What counts as a change depends on the record: an agent's `active`, `deployed`, `last_active`,
`logs_index`; an account's `connected`; a provider's `status` and `capacity`; an event's `count`. The
list's own filter and `count` apply throughout: with `count`, the list is kept to the first that many
matches, so one leaving the window is `removed` as another is `added` (events differ: see above).

A watch never ends by itself. Run it for a program that reads the stream and ends the command, or bound it:

```bash
# Print until the agent becomes inactive, then stop (at most 120 s).
diverge run --timeout 120 agents list --watch '{"names":["echo"]}' \
  --jq '(.added?, .changed?) | select(. != null) | {active, deployed, logs_index}'
```

## 6. `diverge run info`

```bash
diverge run info                              # {"info":{"version":"1.1.3"}}
diverge run --civilization b info
diverge run info '{"relay":["<civilization id>"]}'  # the remote's version: also tests the relay
```

One answer: the civilization's version, which is also the protocol revision (civilization, provider and SDK are
versioned together). `info` is the check for
"is the civilization up, and am I admitted": `"unauthorized"` too means both. An authorizer is asked about it as about any request. If it fails to connect, the civilization is down or the CLI's address
for it is wrong (`diverge cli civilizations <INDEX> address get`); if the connection is closed with no answer, the identity is not admitted
(`diverge-access`). A provider whose `status.type` is `different_version` in `providers list` is not at
this version (`diverge-civilizations`).

## 7. `--jq` recipes

```bash
# Is this agent deployed / active right now?
diverge run agents get '{"agent":{"name":"echo"}}' --jq '.found | {active, deployed, last_active, last_deployed, logs_index}'

# All agents at a glance
diverge run agents list --jq '.added? | {name, active, deployed, last_active}'

# What did it last say?  (its last text entry)
diverge run logs list '{"of":{"type":"agent","name":"echo"},"last":1,"include":["assistant_text_content"]}' \
  --jq '.item.agent.text'

# The last stretch of the conversation, compact
diverge run logs list '{"of":{"type":"agent","name":"echo"},"last":30}' \
  --jq '.item.agent | [.logs_index, .type, (.text // .name // .reason // "")] | join(" ")'

# Send a message and print the reply: "watch" streams the log entries of that message's run, from the
# message itself to the run's `inactive`, and exits (see `diverge-agents`, Watching)
diverge run --timeout 300 agents message '{"agent":{"name":"echo"},"type":"chat","watch":true,"content":[{"type":"text","text":"hello"}]}' \
  --jq '.item.agent | select(.type=="assistant_text_content") | .text'

# Who messaged this agent, when, and what
diverge run logs list '{"of":{"type":"agent","name":"echo"},"include":["user_text_content"]}' \
  --jq '.item.agent | {created, from: (.sender.identity.subject // .sender.name // .sender.type), text}'

# Who messaged whom (the graph)
diverge run events list --jq '.added? | "\(.sender.kind):\(.sender.subject // .sender.index) -> \(.receiver.kind):\(.receiver.index) x\(.count)"'

# Which tools did the agent call, with arguments and results
diverge run logs list '{"of":{"type":"agent","name":"echo"}}' \
  --jq '.item.agent | select(.type=="assistant_tool_call" or .type=="tool_response") | {logs_index, type, id, name, arguments, isError}'

# Every call into a tool, and who made it
diverge run logs list '{"of":{"type":"tool","template":"<tool template id>","owner":"template"},"include":["call"]}' \
  --jq '.item.tool | {logs_index, created, tool: .name, by: (.caller.name // .caller.identity.subject), arguments}'

# Calls that failed or were cut off
diverge run logs list '{"of":{"type":"tool","template":"<tool template id>","owner":"template"}}' \
  --jq '.item.tool | select(.type=="call_error" or .type=="call_interrupted")'

# Why did the container stop?  (no reason = expected: idle or deleted)
diverge run logs list '{"of":{"type":"agent","name":"echo"},"include":["undeployed"]}' --jq '.item.agent | {created, reason, interrupted}'

# Errors in a log
diverge run logs list '{"of":{"type":"agent","name":"echo"},"include":["error"]}' --jq '.item.agent | {created, error}'

# What an account did, and what it was refused
diverge run logs list '{"of":{"type":"account","issuer":"https://identity.diverge.network","subject":"ronald.alice"}}' \
  --jq '.item.account | {created, path, authorized}'
diverge run logs list '{"of":{"type":"account","issuer":"https://identity.diverge.network","subject":"ronald.alice"}}' \
  --jq '.item.account | select(.authorized == false) | {created, path, request, authorizer, authorizer_error, authorizer_message}'

# My own requests as an administrator in the last hour
diverge run logs list '{"of":{"type":"account","issuer":"https://identity.diverge.network","subject":"ronald.admin"},"created_from":"2026-11-10T06:00:00Z"}' \
  --jq '.item.account | select(.path=="agents/message") | {created, to: .request.agent, authorized}'

# Is the provider connected?
diverge run providers list --jq '.added? | {subject: .identity.subject, status: .status.type}'
```

Notes on the recipes: in `--jq`, `.item.<kind>` uses the same word as `of.type`. `tail -1` and `sort | uniq -c`
are the shell's, applied after the CLI has printed. Shell arithmetic such as `$((L-20))` needs `L` to be a
bare number, which `.found.logs_index` prints.

## Pitfalls

- A subject that does not exist answers `{"error":…}`, exit code 0.
- A relayed read is asked about on the remote too, of the authorizer of the account the record names.
- Reading a log does not start a container, and a watch on a stopped agent simply waits.
- `events` has no times and no content; do not try to reconstruct a conversation from it.
- Command logs include the `logs list` requests themselves, so reading a busy administrator's own log grows it.

## Not verified

- Run live while writing this (read-only, as an administrator): `info`; `logs list` on an agent with
  `logs_index_from`, `logs_index_to`, `type`, `count`, `created_from` and `watch`; an administrator's
  command log; `events list` with and without `receivers`; `agents list|get`; the `.added?` jq form. Entry
  shapes shown for agents, command logs and events are real output.
- **`count: 0`**: the SDK says it sends nothing; the installed civilization answered one entry for
  `{"count":0}` on `logs list`. Do not rely on `0`; use `count >= 1`.
- Tool-log entries (`call`, `read`, `notification`, tool `command`), `account`-typed command logs,
  the `tool` subject, and `removed` frames were not observed live;
  their shapes are from the SDK types and the CLI's `response-schema`.
- Whether an assistant reply is split into several `assistant_text_content` entries depends on the agent
  image; the one observed (the python loop) wrote one entry per reply.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
