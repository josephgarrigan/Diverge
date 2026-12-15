# `tools`: every leaf, its body, its answers

Every leaf has `request-schema` and `response-schema` beneath it and takes the global `run` options
`--daemon`, `--account`, `--jq`, `--timeout`. Every body may carry `relay`. Every leaf can also answer
`"forbidden"` (no grant reaches what is named; nothing changed) and `{"error":…}`; they are left out of the
tables. Bare answers are JSON strings; answers with a payload are one-member objects.

`<tool>` is `{"template":"<tool template id>","owner":<owner>}` with owner `{"agent":<agent>}`, `"template"`,
or `{"daemon":{"daemon":"<daemon record id>","route":[…]?,"agent":<agent>?}}` for another daemon's tool.
`<agent>` is `{"name":…}` or `{"template":…,"index":…}`.

## `diverge run tools templates`

| leaf | body | answers |
|---|---|---|
| `create` | `image`, `extra_memory`, `extra_disk`, `arguments`, optional `provider` (`{identity, volume_mounts}`), `fuse_file_mounts`, `fuse_directory_mounts`, `agent_fuse_file_mounts`, `agent_fuse_directory_mounts`, `expose` (`[{door, provider?, path?}]`) | `{"created":"<id>"}`, `{"exists":"<id>"}` (made before, by a create or by an agent's image declaring it) |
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
| `connect list-tools` | `--cursor` | `{"tool":<tool>}` | the MCP result; or `"not_found"` |
| `connect call-tool` | `--name` (required), `--arguments <JSON object>` | `{"tool":<tool>}` | the MCP result; or `"not_found"` |
| `connect list-resources` | `--cursor` | `{"tool":<tool>}` | the MCP result; or `"not_found"` |
| `connect read-resource` | `--uri` (required) | `{"tool":<tool>}` | the MCP result; or `"not_found"` |
| `filetree` | `--watch` | `{"tool":<tool>}` | `{"filetree":{"type":"snapshot",…}}`, changes with `--watch`; `"not_found"` |
| `download` | `--path <LOCAL>` (required) | `{"tool":<tool>,"path":[…]}` | one line per file written; `"not_found"` |
| `upload` | `--path <LOCAL>` (required) | `{"kind":"file","tool":<tool>,"path":[…]}` or `{"kind":"directory","tool":<tool>,"path":[…],"files":[…]}` | `"uploaded"`, `"not_found"` |
| `transfer` | | `{"tool":<tool>,"path":[…],"to":<destination>}` | `"transferred"`, `"not_found"`, `"no_destination"`, `"held"` |
| `exec` | `--raw` | `{"tool":<tool>,"argv":[…],"cwd":[…]?,"env":{…}?}` | `{"stdout":"<base64>"}`, `{"stderr":"<base64>"}`…, then `{"exited":<code>}` or `{"signaled":<n>}`; `"not_found"` |
| `terminal` | | `{"tool":<tool>,"cols":<n>,"rows":<n>}` | shell output raw on stdout; other answers as a JSON line on stderr |
| `frontend` | | `{"tool":<tool>,"method":…,"path":"/frontend/…","headers":[[name,value]…]}`, body on stdin | head as a JSON line on stderr, body raw on stdout; `"not_found"`, `"forbidden"`, `"no_frontend"`, `{"error":…}` on stderr |
| `api` | | `{"tool":<tool>,"method":…,"path":"/api/…","headers":[[name,value]…]}`, body on stdin | as `frontend`, with `"no_api"` where it has `"no_frontend"` |
| `memory-usage`, `disk-usage` | | `{"tool":<tool>}` | `{"usage":{"bytes":<n>}}`, `"not_deployed"`, `"unsupported"`, `"not_found"` |

There is no `create`, `edit`, `delete`, `attach` or `detach` in this family. An agent comes to have a tool
by its image declaring the tool's template or by its record listing it, and a tool is deleted when nothing
has it. `connect` answers `"not_found"` for a template no agent has under the owner named, and for another
daemon's tool.

A tool's list item: `id` (its template's), `owner`, `mode`, `scope`, `created`, `creator`, `tags`,
`template`, `agents` (each `{"agent":{template,index,name},"declared":"<time>"?,"listed":<bool>}`), `active`,
`last_active`, `deployed`, `last_deployed`, `run` (`{provider, id}` while its container is up),
`permissions`, `exposures`. Another daemon's tool has no `mode`, `template`, `run`, `permissions`,
`exposures` or `tags`; its `scope` is `"instance"` where the agent's entry names the owning agent there, else
`"template"`.

List filter: `tools`, `ids`, `owners`, `creators`, `modes`, `scopes`, `declared` (bool), `listed` (bool),
`agents` (agent names; had by every one), `in_use` (bool), `all_tags`, `any_tags`, `created_from`,
`created_to`; plus `count`.

Transfer `<destination>`: `{"agent":<agent>,"path":[…]}`, `{"tool":<tool>,"path":[…]}`,
`{"volume":{"provider":{"issuer","subject"},"name":…},"path":[…]}`. The path has at least one component. A
file source lands at the path; a directory source lands as the path, and files already there that the
source lacks stay. A tool is a destination only while it runs (`"no_destination"` otherwise), and another
daemon's tool is never one.

## Giving and taking: `diverge run agents edit`

| change | body | answers |
|---|---|---|
| list a tool of this daemon | `{"agent":<agent>,"patch":[{"op":"add","path":"/tools/<tool template id>","value":{}}]}` | `"edited"`, `{"partly_edited":{"failed":[…]}}`, `"not_found"` (no such agent) |
| list another daemon's tool | the same, with `"value":{"daemon":"<daemon record id>","route":[…]?,"agent":<agent there>?}` | the same |
| take a tool | `{"agent":<agent>,"patch":[{"op":"remove","path":"/tools/<tool template id>"}]}` | the same |

Each entry of `failed` is `{"template":"<id>","reason":<reason>}`:

| `reason` | when |
|---|---|
| `"active"` | taking: this agent has a call or a read into that tool unanswered |
| `"forbidden"` | no one grant reaches both the template and the agent (or, for another daemon's tool, no `relay` over the daemon's record) |
| `"not_found"` | adding: no tool template has that id; or the daemon named is no record here |
| `{"error":…}` | the tool could not be made or deployed; nothing of that entry was kept |

`"partly_edited"` says the rest of the request was made. A patch that also changes the agent's name,
provider or mounts has that part judged first: if it is refused (`"forbidden"`, `"active"`, `"in_use"`,
`{"error":…}`), nothing of the request is made, its tools included.

## What starts or holds a tool's container

| trigger | what it does to the tool's container |
|---|---|
| `tools templates create` | nothing |
| an agent comes to have it (declared, or listed by `agents edit`) | `lazy`: nothing, unless the agent's container is running, when it is deployed before the agent is served it. `eager`: deployed, and held while any agent has it |
| an agent that has it starts | deployed, with every other tool that agent has; held while the agent is starting. A tool that cannot be deployed fails that agent's start |
| a message is on its way into an agent that has it | brought back if it had gone down (failing the message if it cannot be); held until the agent is active |
| an agent that has it is active | held |
| an MCP exchange into it | deployed; held while in flight |
| `tools connect` | deployed; held while the scope is open |
| `exec`, `terminal`, `frontend`, `api` | deployed; held while it runs |
| `memory-usage`, `disk-usage` | nothing: one not running answers `"not_deployed"` |
| `filetree`, `download`, `upload`, `transfer` | deployed; held while in progress |
| a scope the tool itself has open on the daemon | held while open |
| nothing holding it for `idle_seconds` | undeployed |
| nothing **has** it any more (no agent declares or lists it, no connect is open) | the tool is deleted, its container stopped |

A tool that mounts its agent's files brings its agent's container up with it and holds it up. None of these
makes a tool `active`: only an unanswered call or read does.

## Grants by leaf

| leaf | grant |
|---|---|
| `tools templates create` | `create` over `tools_templates`; plus `mount` over each volume named |
| `tools templates get` / `list` / `delete` / `tag` / `untag` | the same action over `tools_templates`; a `get` or `list` with `"arguments": true` also needs `arguments` |
| `tools get`, `list`, `tag`, `untag`, `download`, `upload`, `transfer`, `filetree`, `frontend`, `api`, `connect` | the same action over `tools`; a `get` or `list` with `"arguments": true` also needs `arguments` |
| `tools exec`, `terminal` | `exec` over `tools` |
| `tools memory-usage`, `disk-usage` | `usage` over `tools` |
| `agents edit` adding to `/tools` | one grant `{"tools_templates":{"actions":["attach"],"within":…,"agents":…}}` reaching both the template and the agent; for another daemon's tool, also `relay` over the daemon's record |
| `agents edit` removing from `/tools` | the same with `detach` |
| `agents edit` changing anything else | `edit` over the agent, for that part |
| reading a tool's log | `logs` over the tool |
| a transfer's destination | `upload` over the agent, tool or volume it lands in |

There is no making action over `tools`: nothing makes a tool but an agent having it. Grant shapes, `within`,
tags and diagnosing `"forbidden"` are in `diverge-access`.
