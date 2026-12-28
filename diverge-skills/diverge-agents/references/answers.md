# `diverge run agents`: every leaf, its body, its answers

Every leaf also has `request-schema` and `response-schema` beneath it (they print JSON Schema and dial
nothing), and takes the global `run` options `--civilization`, `--account`, `--jq`, `--timeout`. Every body may
carry `relay`. `<ref>` is an agent reference: `{"name":…}` or `{"template":…,"index":…}`.

## How to read an answer

- A bare answer is a JSON string: `"deleted"`, `"not_found"`, `"forbidden"`.
- An answer with a payload is an object with one member: `{"found":{…}}`, `{"error":…}`.
- `"forbidden"` exists on every leaf: no grant reaches what the request names; nothing changed.
- `{"error":…}` exists on every leaf: the civilization (or the container) could not do it, in its own words.
- Answers such as `"not_found"`, `"in_use"`, `"active"` are definite: the civilization looked, nothing changed,
  and retrying the same request unchanged gives the same answer until the stated condition changes.
- A command that prints nothing and exits cleanly got a finish with no answer: an empty directory download,
  or a request the civilization did not serve.

## Templates

| leaf | body | answers |
|---|---|---|
| `agents templates create` | the template: `type:"agent"`, `image`, `extra_memory`, `extra_disk`, `arguments` | `{"created":"<id>"}`, `{"exists":"<id>"}` |
| `agents templates get` | `{"id","arguments":<bool>}` | `{"found":<listed>}`, `"not_found"` |
| `agents templates list` (`--watch`) | `{"arguments":<bool>}` + filter + `count` | `{"added":<listed>}`…, `"listed"`, then with `--watch` `{"added"}`, `{"changed"}`, `{"removed"}` |
| `agents templates delete` | `{"id"}` | `"deleted"`, `"not_found"`, `"in_use"` |
| `agents templates tag` | `{"id","tags":[…]}` | `"tagged"`, `"not_found"` |
| `agents templates untag` | `{"id","tags":[…]}` | `"untagged"`, `"not_found"` |

A listed template: `id`, `created`, `creator`, `tags`, `template`
(the body as handed in; its `arguments` only when the request said `"arguments": true`, which needs the
`arguments` grant: a `get` is `"forbidden"` without it, a `list` unless it reaches every template shown).
`arguments` is required on both requests. A template made again after a delete keeps its first `created` and `creator`.

Template list filter: `ids`, `creators`, `in_use` (bool: some agent was made from it), `all_tags`,
`any_tags`, `created_from`, `created_to`; plus `count`.

## Agents

| leaf | body | answers |
|---|---|---|
| `agents create` | `template`, optional `name` | `{"created":{"name"?,"template","index"}}`, `"in_use"`; `{"error":{"kind":"image",…}}` when the template's image has no valid `DIVERGE.md` the civilization can find, or its `DIVERGE.md` says a `type` other than `"agent"` |
| `agents get` | `{"agent":<ref>}` | `{"found":<agent>}`, `"not_found"` |
| `agents list` (`--watch`) | filter + `count` | `{"added":<agent>}`…, `"listed"`, then with `--watch` `{"added"}`, `{"changed"}`, `{"removed"}` |
| `agents rename` | `{"agent":<ref>,"name":"<name>"}`; `null` or absent leaves it with no name | `"renamed"`, `"not_found"`, `"in_use"` |
| `agents attach` | `{"agent":<ref>,"template":"<tool template id>"}` | `"attached"`, `"not_found"` (the agent), `"template_not_found"`; `{"error":…}` when the tool cannot be made, exposed or deployed |
| `agents detach` | `{"agent":<ref>,"templates":["<tool template id>",…]}`, at least one | `"detached"`, `"not_found"`, `{"active":{"templates":[…]}}` (a call or a read is unanswered in these; nothing was taken) |
| `agents delete` | `{"agent":<ref>}` | `"deleted"`, `"not_found"`, `"active"` |
| `agents tag` | `{"agent":<ref>,"tags":[…]}` | `"tagged"`, `"not_found"` |
| `agents untag` | `{"agent":<ref>,"tags":[…]}` | `"untagged"`, `"not_found"` |
| `agents message` | `{"agent":<ref>,"type":"chat","content":[<block>…],"watch"?:true}` or `{"agent":<ref>,"type":"structured_decisions","content":[<block>…],"questions":[<question>…],"watch"?:true}` | `"delivered"`, `"no_chat"`, `"no_structured_decisions"`, `{"unsupported_modalities":{"prompt":[…],"instruction":[…],"choice":[…]}}`; invalid questions are `{"error":{"kind":"questions",…}}`; watching: `{"item":{"agent":{…}}}` lines, or `"dropped"` (no `"not_found"`: an unknown agent is `{"error":…}`). `agent` names an agent of this civilization |

A listed agent:

| member | meaning |
|---|---|
| `name` | absent for an unnamed agent |
| `template`, `index` | the once-and-for-all reference |
| `creator` | `{"type":"client","identity":{…}}`, `{"type":"agent",…}` or `{"type":"tool",…}`: the direct maker |
| `created` | RFC 3339 UTC |
| `active`, `last_active` | working now; when that last changed (absent if it never ran a loop) |
| `deployed`, `last_deployed` | container up now; when that last changed |
| `provider` | where it is or was last deployed: `{"identity":{"issuer","subject"}}` |
| `logs_index` | index of its latest log item as of its last change of state; `0` for an empty log |
| `tools` | the tools its record lists: an object keyed by tool template id, each value `{}`; absent when empty. Changed only by `agents attach` and `agents detach` |
| `dependencies` | the tool template ids its last registration declared; absent when none or never run. A registration replaces them whole |
| `permissions` | the grants its program declared at its last start; absent when none or never started |
| `tags` | sorted; absent when empty |

The item is the agent itself, the same in `{"added":…}`, `{"changed":…}`, `{"removed":…}` and `get`'s `{"found":…}`.

Agent list filter: `names`, `templates`, `creators`, `active` (`true` | `false` | `"ever"` | `"never"`),
`deployed`, `tool_templates` (has a tool of any of these tool template ids, declared or listed), `all_tags`, `any_tags`, `created_from`, `created_to`; plus `count`.
Members that list candidates match any one of them; `all_tags` needs every tag; an empty list is absent.
The list is oldest created first. `logs_index` on a list item does not move with every log line: watch the
log itself (`diverge-logs`) to follow a conversation.

## MCP as the agent

Body for all four: `{"agent":<ref>}`. The connect answers `"not_found"`, `"forbidden"` or `{"error":…}` if it
cannot be opened; otherwise the line printed is the MCP result.

| leaf | flags | prints |
|---|---|---|
| `agents connect list-tools` | `--cursor <CURSOR>` | one page of the agent's merged MCP tools |
| `agents connect call-tool` | `--name <NAME>` (required), `--arguments <JSON object>` | the MCP call result |
| `agents connect list-resources` | `--cursor <CURSOR>` | one page of the agent's MCP resources |
| `agents connect read-resource` | `--uri <URI>` (required) | the resource's contents |

## Files

| leaf | flags | body | answers |
|---|---|---|---|
| `agents filetree` | `--watch` | `{"agent":<ref>}` | `{"filetree":{"type":"snapshot",…}}`, then changes with `--watch`; `"not_found"` |
| `agents download` | `--path <LOCAL>` (required) | `{"agent":<ref>,"path":[…]}` | one line per file written; `"not_found"` |
| `agents upload` | `--path <LOCAL>` (required) | `{"kind":"file","agent":<ref>,"path":[…]}` or `{"kind":"directory","agent":<ref>,"path":[…],"files":["a","b/c"]}` | `"uploaded"`, `"not_found"` |
| `agents transfer` | | `{"agent":<ref>,"path":[…],"to":<destination>}` | `"transferred"`, `"not_found"`, `"no_destination"` |

On a failure part-way, files that already landed stay; each file is whole or as it was, never half.

## Running things inside

| leaf | flags | body | answers |
|---|---|---|---|
| `agents exec` | `--raw` | `{"agent":<ref>,"argv":[…],"cwd":[…]?,"env":{…}?}` | `{"stdout":"<base64>"}`, `{"stderr":"<base64>"}` any number, then `{"exited":<code>}` or `{"signaled":<n>}`; or `"not_found"` |
| `agents terminal` | | `{"agent":<ref>,"cols":<n>,"rows":<n>}` | the shell's output raw on stdout; `"not_found"`, `"forbidden"`, `{"error":…}` as a JSON line on stderr; exit code is the shell's |

## Usage

| leaf | body | answers |
|---|---|---|
| `agents memory-usage`, `agents disk-usage` | `{"agent":<ref>}` | `{"usage":{"bytes":<n>}}`, `"not_deployed"`, `"unsupported"`, `"not_found"`, `"forbidden"`, `{"error":…}` |

## What starts or holds the container

| operation | container not running |
|---|---|
| `message`, `connect` exchanges | started, with every tool it has (declared or listed); stopped by the idle clock after `idle_seconds` unused |
| `exec`, `terminal` | started for it, held up while it runs |
| `memory-usage`, `disk-usage` | **not started**: answered `"not_deployed"`; a running one is neither held nor counted as used |
| `filetree`, `download`, `upload`, `transfer` | started for the operation and held up until it ends, when its idle time begins |
| `create`, `get`, `list`, `rename`, `detach`, `tag`, `untag` | nothing is started |
| `attach` | the agent is not started; the tool is, where the agent's container is running or the tool is eager |
