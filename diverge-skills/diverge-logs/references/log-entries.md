# Every log entry type

Every line of `diverge run logs list` that carries an entry is

```json
{"item":{"<subject kind>":{"logs_index":177,"created":"2026-11-10T06:33:05.628392800Z","type":"<type>", …}}}
```

`<subject kind>` is the request's `of.type` (`agent`, `tool`, `account`, `admin`). `logs_index` counts up from 1 within that one log and never
repeats, whatever was deleted. `created` is when the civilization kept the entry. The entry's own members lie flat beside those two.
The request's `types` filter (`{"include":[…]}` or `{"exclude":[…]}`) takes any name below; a name the log being read does not have has no effect.

For exact shapes: `diverge run logs list response-schema --jq '."$defs" | keys'`.

## The run's life (agent logs and tool logs alike)

Only the civilization writes these. A log reads `deployed`, zero or more `active … inactive` stretches,
`undeployed`, and again for the next run.

| `type` | When | Members |
|---|---|---|
| `deployed` | The container is up on a provider. Before anything the run does. | `identity`: the provider, `{"issuer":…,"subject":…}`; `cause`: what deployed it (below) |
| `active` | The run began working. Agent: a loop runs in it, or an MCP exchange its own container asked for is in flight. An exchange run as it through `agents connect` is neither. Tool: an ask came in while none was in flight. Kept only on a change. | none |
| `inactive` | The run ceased working. Never kept after `undeployed`. The idle clock (`idle_seconds`) runs from here, unless something else still holds the container. An eager agent has no idle clock: its container stays up. | none |
| `undeployed` | The container is down, however it went down. | `identity` (the provider), `interrupted` (true if it was working; an `inactive` then precedes this), `reason` (only when unexpected) |

`deployed.cause`, always present: the one thing that found the container down and started it. What
uses the container afterwards is not recorded.

| `cause` | Whose | Meaning |
|---|---|---|
| `message` | agent | A message for the agent, which starts a loop. |
| `connect` | agent, tool | On an agent, an `agents connect` scope opening. On a tool an agent has, an exchange run as that agent on an `agents connect` scope that found the tool down. |
| `agent_deployed` | tool | An agent that has the tool was deployed: every tool an agent has is deployed with it. |
| `agent_active` | tool | The tool had gone down while an agent that has it stayed up, and was brought back for that agent: before a message was delivered to it, or by an exchange of its own container that found the tool down. |
| `attachment` | tool | An agent came to have it: an eager tool, by the agent's create (its template lists the tool) or by `agents attach`; or any tool attached to an agent while that agent's container runs. |
| `restart` | eager agent, tool | An eager agent, or an eager tool still held, was started again: after its container ended, or at the civilization's start. A lazy tool whose container ended without being asked to while something held it (an agent that has it starting, with a message on its way or active) was started again. |
| `create` | eager agent | The agent was created, and its container started with it. |
| `download`, `upload`, `transfer`, `filetree`, `exec`, `terminal` | agent, tool | That request into the container. A transfer's destination says `transfer`. |
| `frontend`, `api` | tool | That request into the tool's program. |
| `authorizer` | tool | A request was put to the tool as the authorizer of whoever made it. The question itself is not an entry. An eager tool that comes to be named as an authorizer says `attachment`. |

`undeployed.reason`, present only for an end nobody asked for:

| `reason` | Meaning |
|---|---|
| `provider_lost` | The connection the run was on ended: one of those the civilization keeps to the run's provider, which may have others open still. |
| `provider_disabled` | The provider was disabled (`providers disable`). |
| `provider_edited` | The provider's record was edited so that its `ips` no longer admit the source address of the connection the run was on, which closes that connection. No other edit closes one. |
| `civilization_stopped` | The civilization stopped. |
| `civilization_died` | The civilization ended without stopping (killed, or its host went down), so the run's end was never written. The civilization wrote it at its next start, before dialling any provider: any open call or read answered interrupted, `inactive` if it was working, then this `undeployed`. **Its `created` is the restart's time, not when the run really ended.** |
| `exited` | The container exited on its own. |
| `failed` | The run's stream failed; the `error` entry kept just before says how. |

No `reason` means the run was taken down on purpose: gone idle with nothing holding it, or its record
deleted. A run that never came up keeps an `error` and no `deployed`. Work cut short because a
connection under it went is not an `inactive`: the run stays `active` until proven alive or until its
`undeployed` says `interrupted`.

## Agent log

### User parts (a message that landed)

One entry per content block of the message, in order. Each carries `key`, the message's id (a UUID): the
parts of one message share it. Each carries `sender`, and nothing else in the log does.

A user part has `key` and `sender` together, or neither. The civilization finds the sender by the key, so a
part the agent's program emitted with no key, or under a key of no message enqueued on that run, is kept
with no `sender` and no `key`.

| `type` | Members |
|---|---|
| `user_text_content` | `text`, `key`, `sender` |
| `user_image_content` | `data` (base64), `mimeType`, `key`, `sender` |
| `user_audio_content` | `data` (base64), `mimeType`, `key`, `sender` |
| `user_resource` | `resource` (an embedded MCP resource), `key`, `sender` |
| `user_resource_link` | `uri`, `name`, optional `title`, `description`, `mimeType`, `size`, `icons`, `key`, `sender` |

`sender` is who sent the message (the message request names no sender; the civilization knows from the
connection):

- `{"type":"client","identity":{"issuer":…,"subject":…}}`: an account or administrator, with `agents message`.
- `{"type":"agent","template":…,"index":…,"name":…}`: another agent, through the civilization.
- `{"type":"tool","template":…,"owner":…}`: a tool, through the civilization.

### What the agent said and did

| `type` | Meaning | Members |
|---|---|---|
| `assistant_text_content` | Text from the model. | `text`, optional `logprobs`, `annotations` |
| `assistant_reasoning` | The model's reasoning. | `text` |
| `assistant_image_content` | An image from the model. | `data`, `mimeType` |
| `assistant_audio_content` | Audio from the model. | `data`, `mimeType` |
| `assistant_tool_call` | The model calling a tool. | `id`, `name` (as the agent sees it, prefixed), `arguments` |
| `assistant_refusal` | The model declining. | `text` |
| `tool_response` | A tool call's result. | `id` (the call's `id`), `content`, `structuredContent`, `isError` |
| `notification` | Something about the run itself. | `message`, `is_fatal` |
| `error` | The run that would not start, or the message the agent refused, in the words the civilization received; or one piece of the agent's output that was over 64 MiB, which is not kept. The same error again with nothing between is counted on this entry rather than kept as a new one. | `error`: an arbitrary JSON value; `count`: how many times in a row, `1` for once; `latest`: when the last of them happened (`created` is the first) |
| `command` | A request the agent's own container put to the civilization. Makes the agent neither active nor inactive. | `path`, `request`, `authorizer`, `authorized`, `authorizer_error`, `authorizer_message`, as in the [command log](#command-log-account-admin) |

- The six assistant types and `tool_response` may carry `parent_tool_call_id`: absent, the main thread;
  present, the `id` of the tool call whose sub-agent produced the entry.
- Every chunk carries `_meta`, where `_meta["diverge.network"]` is the civilization's attestation of the
  speaking agent: `{"kind":"agent","image":{…},"template":…,"index":…,"name":…}`.
- A `tool_response` pairs with the latest `assistant_tool_call` of the same `id` before it, with no `inactive` or
  `undeployed` between them. Any other `tool_response` answers no call the log has.
- Text entries are whole strings as the agent's program streamed them; a program may stream one reply as
  several entries.

## Tool log

The civilization's own record of every exchange it routed into the tool; never the tool's word.

| `type` | Meaning | Members |
|---|---|---|
| `deployed`, `active`, `inactive`, `undeployed` | The run's life, as above. | as above |
| `call` | A `tools/call` routed into the tool. Kept before the tool is asked. | `caller`, `name` (the tool's own name for it, not the prefixed one the agent saw), `arguments` |
| `call_result` | The tool's answer, whole (an answer the tool marked an error included). | `call` (the call's `logs_index`), `result` (`content`, `structuredContent`, `isError`) |
| `call_error` | The tool did not answer: it could not be started, the exchange failed, or its answer was over 64 MiB, none of which is kept. | `call`, `error` |
| `call_interrupted` | The call was still open when the run went down; the caller got an error. | `call` |
| `read` | A `resources/read` routed into the tool. | `caller`, `uri` |
| `read_result` | The tool's answer. | `read` (the read's `logs_index`), `result` (`contents`) |
| `read_error` | The tool did not answer, answered with an error, or answered with more than 64 MiB. An agent's read is asked of each served tool in turn; each one asked keeps its own `read`, and each that did not hold the resource its own `read_error`. | `read`, `error` |
| `read_interrupted` | The read was still open when the run went down. | `read` |
| `notification` | One notification the tool sent, as MCP JSON. | `to` (the caller whose session it was sent on), `notification` (`method`, `params`) |
| `error` | An error of the civilization's own, met keeping the tool. Never an ask's answer. Counted as an agent's `error` is. | `error`, `count`, `latest` |
| `command` | A request the tool's own container put to the civilization. | `path`, `request`, `authorizer`, `authorized`, `authorizer_error`, `authorizer_message`, as in the [command log](#command-log-account-admin) |

- Every `call` and `read` is answered exactly once in the log, by the entry whose `call` / `read` equals
  its `logs_index`.
- `caller` is always an agent, `{"kind":"agent","image":…,"template":…,"index":…,"name":…}`: the agent
  whose container made the call or read, or as which an `agents connect` ran it.
- `tools/list` and `resources/list` are neither logged nor counted as activity.

## Command log (`account`, `admin`)

| `type` | Members |
|---|---|
| `command` | `path`: the request as the civilization names it (`agents/message`, `accounts/create`, `logs/list`); `request`: the body as sent, `relay` and `justification` (why the command was run, as the requester said) and all, with what may hold a credential replaced by `"[redacted]"` (the `arguments` of an `agents/templates/create` or `tools/templates/create`, every value of an `exec`'s `env`, every header's value of a tool's `frontend` or `api` request, a login's password); `authorizer`: the one asked, `"admin"` for an administrator; `authorized`: whether the request was served; `authorizer_error`: why the authorizer gave no answer, absent when it gave one; `authorizer_message`: what the authorizer said with a refusal, absent when it said nothing more |

- One entry per request. Channels opened inside a request (a cancel, a disconnect, an `agents connect`'s
  MCP exchanges) are not commands.
- A request that was served and then came to `not_found` or an error is `authorized: true`; the outcome
  is not kept.
- A request the civilization could not read is not kept.
- An entry is written once the authorizer has answered: a request still waiting for it is not in the log.
- If the requester leaves before the authorizer answers, the request is not served. Its entry has `authorized: false`
  and an `authorizer_error` that says so. A request that was authorized before the requester left is `authorized: true`
  and has no error, whether or not its answer could be delivered.
- A container's own requests are in its own log as `command` entries, not here: a tool's in the tool log,
  an agent's in the agent log.

## Type names accepted by the `types` filter

`user_text_content`, `user_image_content`, `user_audio_content`, `user_resource`, `user_resource_link`,
`assistant_reasoning`, `assistant_text_content`, `assistant_image_content`, `assistant_audio_content`,
`assistant_tool_call`, `assistant_refusal`, `tool_response`, `notification`, `error`, `deployed`,
`active`, `inactive`, `undeployed`, `call`, `call_result`, `call_error`, `call_interrupted`, `read`,
`read_result`, `read_error`, `read_interrupted`, `command`.
