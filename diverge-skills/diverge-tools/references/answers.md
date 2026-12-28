# `tools`: every leaf, its body, its answers

Every leaf has `request-schema` and `response-schema` beneath it and takes the global `run` options
`--civilization`, `--account`, `--jq`, `--timeout`. Every body may carry `relay`. Every leaf can also answer
`"forbidden"` (no grant reaches what is named; nothing changed) and `{"error":…}`; they are left out of the
tables. Bare answers are JSON strings; answers with a payload are one-member objects.

`<tool>` is `{"template":"<tool template id>","owner":<owner>}` with owner `{"agent":<agent>}` or `"template"`.
`<agent>` is `{"name":…}` or `{"template":…,"index":…}`.

## `diverge run tools templates`

| leaf | body | answers |
|---|---|---|
| `create` | `image`, `extra_memory`, `extra_disk`, `arguments`, optional `expose` (`[{door, provider?, path?}]`) | `{"created":"<id>"}`, `{"exists":"<id>"}` (made before, by a create or by an agent's image declaring it) |
| `get` | `{"id","arguments":<bool>}` (required; `true` needs the `arguments` grant, else `"forbidden"`) | `{"found":{id, created, creator, tags, template}}`, `"not_found"` |
| `list` (`--watch`) | `arguments` (required bool; `true` is `"forbidden"` unless the grant reaches every template shown), `ids`, `creators`, `in_use`, `all_tags`, `any_tags`, `created_from`, `created_to`, `count` | `{"added":…}`…, `"listed"`; with `--watch` also `{"changed":…}`, `{"removed":…}` |
| `delete` | `{"id"}` | `"deleted"`, `"not_found"`, `"in_use"` (a tool is made from it) |
| `tag` | `{"id","tags":[…]}` | `"tagged"`, `"not_found"` |
| `untag` | `{"id","tags":[…]}` | `"untagged"`, `"not_found"` |

## `diverge run tools`

| leaf | flags | body | answers |
|---|---|---|---|
| `get` | | `{"tool":<tool>,"arguments":<bool>}` | `{"found":<item>}`, `"not_found"` |
| `list` | `--watch` | `arguments` (required bool) + filter + `count` | `{"added":<item>}`…, `"listed"`; with `--watch` also `{"changed"}`, `{"removed"}` |
| `tag` | | `{"tool":<tool>,"tags":[…]}` | `"tagged"`, `"not_found"` |
| `untag` | | `{"tool":<tool>,"tags":[…]}` | `"untagged"`, `"not_found"` |
| `filetree` | `--watch` | `{"tool":<tool>}` | `{"filetree":{"type":"snapshot",…}}`, changes with `--watch`; `"not_found"` |
| `download` | `--path <LOCAL>` (required) | `{"tool":<tool>,"path":[…]}` | one line per file written; `"not_found"` |
| `upload` | `--path <LOCAL>` (required) | `{"kind":"file","tool":<tool>,"path":[…]}` or `{"kind":"directory","tool":<tool>,"path":[…],"files":[…]}` | `"uploaded"`, `"not_found"` |
| `transfer` | | `{"tool":<tool>,"path":[…],"to":<destination>}` | `"transferred"`, `"not_found"`, `"no_destination"` |
| `exec` | `--raw` | `{"tool":<tool>,"argv":[…],"cwd":[…]?,"env":{…}?}` | `{"stdout":"<base64>"}`, `{"stderr":"<base64>"}`…, then `{"exited":<code>}` or `{"signaled":<n>}`; `"not_found"` |
| `terminal` | | `{"tool":<tool>,"cols":<n>,"rows":<n>}` | shell output raw on stdout; other answers as a JSON line on stderr |
| `frontend` | | `{"tool":<tool>,"method":…,"path":"/frontend/…","headers":[[name,value]…]}`, body on stdin | head as a JSON line on stderr, body raw on stdout; `"not_found"`, `"forbidden"`, `"no_frontend"`, `{"error":…}` on stderr |
| `api` | | `{"tool":<tool>,"method":…,"path":"/api/…","headers":[[name,value]…]}`, body on stdin | as `frontend`, with `"no_api"` where it has `"no_frontend"` |
| `memory-usage`, `disk-usage` | | `{"tool":<tool>}` | `{"usage":{"bytes":<n>}}`, `"not_deployed"`, `"unsupported"`, `"not_found"` |

There is no `create`, `edit`, `delete`, `attach` or `detach` in this family (`attach` and `detach` are under
`agents`). An agent comes to have a tool
by its image declaring the tool's template or by its record listing it, and a tool is deleted when nothing
has it. A tool's MCP tools are reached as an agent that has it, with `agents connect`.

A tool's list item: `id` (its template's), `owner`, `mode`, `scope`, `created`, `creator`, `tags`,
`template`, `agents` (each `{"agent":{template,index,name},"declared":"<time>"?,"listed":<bool>}`), `active`,
`last_active`, `deployed`, `last_deployed`, `run` (`{provider, id}` while its container is up),
`permissions`, `exposures`.

List filter: `tools`, `ids`, `owners`, `creators`, `modes`, `scopes`, `declared` (bool), `listed` (bool),
`agents` (agent names; had by every one), `in_use` (bool), `all_tags`, `any_tags`, `created_from`,
`created_to`; plus `count`.

Transfer `<destination>`: `{"agent":<agent>,"path":[…]}`, `{"tool":<tool>,"path":[…]}`. The path has at least one component. A
file source lands at the path; a directory source lands as the path, and files already there that the
source lacks stay. A tool is a destination only while it runs (`"no_destination"` otherwise).

## Giving and taking: `diverge run agents attach` and `agents detach`

| leaf | body | answers |
|---|---|---|
| `agents attach` | `{"agent":<agent>,"template":"<tool template id>"}` | `"attached"`, `"not_found"` (no such agent), `"template_not_found"`, `"forbidden"`, `{"error":…}` (the tool could not be made, exposed or deployed; nothing was kept) |
| `agents detach` | `{"agent":<agent>,"templates":["<tool template id>",…]}` | `"detached"`, `"not_found"` (no such agent), `{"active":{"templates":[…]}}` (this agent has a call or a read unanswered in these), `"forbidden"`, `{"error":…}` |

A detach takes every tool named or none: every answer but `"detached"` means nothing was taken. Both answer
success again when repeated.

## What starts or holds a tool's container

| trigger | what it does to the tool's container |
|---|---|
| `tools templates create` | nothing |
| an agent comes to have it (declared, or listed by `agents attach`) | `lazy`: nothing, unless the agent's container is running, when it is deployed before the agent is served it. `eager`: deployed, and held while any agent has it |
| an agent that has it starts | deployed, with every other tool that agent has; held while the agent is starting. A tool that cannot be deployed fails that agent's start |
| a message is on its way into an agent that has it | brought back if it had gone down (failing the message if it cannot be); held until the agent is active |
| an agent that has it is active | held |
| an MCP exchange into it, an `agents connect` command among them | deployed; held while in flight |
| a stream of the tool's notifications | nothing: it deploys nothing and holds nothing |
| `exec`, `terminal`, `frontend`, `api` | deployed; held while it runs |
| `memory-usage`, `disk-usage` | nothing: one not running answers `"not_deployed"` |
| `filetree`, `download`, `upload`, `transfer` | deployed; held while in progress |
| a scope the tool itself has open on the civilization | held while open |
| nothing holding it for `idle_seconds` | undeployed |
| nothing **has** it any more (no agent declares or lists it) | the tool is deleted, its container stopped |

None of these
makes a tool `active`: only an unanswered call or read does.

## Grants by leaf

| leaf | grant |
|---|---|
| `tools templates create` | `create` over `tools_templates` |
| `tools templates get` / `list` / `delete` / `tag` / `untag` | the same action over `tools_templates`; a `get` or `list` with `"arguments": true` also needs `arguments` |
| `tools get`, `list`, `tag`, `untag`, `download`, `upload`, `transfer`, `filetree`, `frontend`, `api` | the same action over `tools`; a `get` or `list` with `"arguments": true` also needs `arguments` |
| `tools exec`, `terminal` | `exec` over `tools` |
| `tools memory-usage`, `disk-usage` | `usage` over `tools` |
| `agents attach` | one grant `{"tools_templates":{"actions":["attach"],"within":…,"agents":…}}` reaching both the template and the agent |
| `agents detach` | the same with `detach`, for every template named |
| reading a tool's log | `logs` over the tool |
| a transfer's destination | `upload` over the agent or tool it lands in |

There is no making action over `tools`: nothing makes a tool but an agent having it. Grant shapes, `within`,
tags and diagnosing `"forbidden"` are in `diverge-access`.
