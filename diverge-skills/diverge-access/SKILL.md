---
name: diverge-access
description: Who may do what on a Diverge civilization. Covers accounts (an (issuer, subject) identity the civilization admits), the civilization's administrators, roles and grants (every grant kind, every action, the make / over / tagging shapes, the attach grant that gives agents tools, `within`, `{"self":true}` and tags), creators, requests (a question put to accounts and tools, and the one answer it gets), the civilization's own identities, and how to diagnose a `forbidden` answer or a connection the civilization closes. Load it before running any `diverge run accounts …`, `diverge run roles …`, `diverge run requests …` or `diverge run identities …` command, when creating an account or a role for a person, an agent host or another civilization, when writing or narrowing a grant, when tagging records so grants can reach them, when disconnecting an account, when asking an account or a tool a question and waiting for its answer, when listing and answering the questions asked of this account, or whenever a Diverge request answers `forbidden`.
---

# Diverge access: accounts, roles, grants

A Diverge civilization serves every request for exactly one requester, and decides it by that requester's grants.
A requester is an **account** (an identity the civilization admits, holding roles), an **administrator** (an
identity among the civilization's `admins`, holding every grant), or a tool's container (holding the grants its program
declared). A **role** is a named list of **grants**; an account may do what any grant of any role it holds
allows. Nothing denies: the union is the whole rule.

All commands here are `diverge run <family> <request> '<JSON body>'`. Each prints one compact JSON line per
answer. Run `<command> request-schema` or `<command> response-schema` for exact shapes (they dial nothing).
Every body may also carry `relay` (see the `diverge-civilizations` skill).

## The model in six rules

1. **An identity is `(issuer, subject)`**, written `{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}`.
   It is what a client's access token establishes in the handshake, once the client has proven it holds
   the key that token is bound to. The civilization keeps no list of
   trusted issuers: an identity from any issuer connects once a record (account, provider) names it.
2. **An account is one identity the civilization admits**, with a description, roles and tags. One account per
   identity; the identity is the account's name and never changes. An identity that is no account
   and no provider is refused in the handshake: the connection closes with no frame.
3. **An administrator is an account that holds every grant.** Which accounts are administrators is the
   civilization's `admins` setting (`diverge civilization admins get`), read once at its start (see `diverge-config`
   to change it): every identity named there is one, and is made an account if it is none. So a fresh
   civilization's first accounts are its administrators, and they make the others.
   - Its roles are kept and say nothing while it is an administrator. They may be edited all the same.
   - It cannot be deleted (`"administrator"`), and `accounts create` of its identity answers `"exists"`.
   - **Taken out of `admins`, it stays an account** after the next start, with the roles, tags and log it has.
     With no roles it may do nothing. To keep it from connecting at all, delete it then.
4. **Admin status is local to one civilization.** Being an administrator of civilization A gives nothing on civilization B.
   A request relayed to B is served as whatever account the presented identity is **on B**. B knows nothing of who it was relayed for, and judges that account
   alone.
5. **A role holds grants; an account holds roles.** A role holds no roles. An account with no role may do
   nothing (it can still connect, and `info` needs no grant). A role's edit takes effect at each holder's
   next request.
6. **Every request is judged fresh**: the account's roles are read inside the request, so a role edited or
   an account's roles changed applies at once. Editing or deleting an account also closes its connections.
   A request that stays open is judged once, as it opens.

## Grants: the four shapes

A grant is one JSON object with one member, named for the kind: `{"agents": …}`. The value takes one of
these shapes, told apart by form. A value that is none of them does not decode (the request fails to
parse; it is not `forbidden`).

| Shape | Form | Meaning |
|---|---|---|
| **Make** | `{"agents":["create"]}` | A bare array of the kind's making actions. Holding it is the whole test. |
| **Over** | `{"agents":{"actions":["get","message"],"within":"any"}}` | Actions on things that exist, and how far they reach. |
| **Tagging** | `{"agents":{"actions":["tag","untag"],"within":"any","tags":["crew"]}}` | `tag`/`untag`, how far, and which tags (`"any"` or a list). |
| **Attach** | `{"tools_templates":{"actions":["attach","detach"],"within":"any","agents":"any"}}` | For `tools_templates` only: giving agents tools and taking them. Two reaches, the templates (`within`) and the agents (`agents`), and one grant must reach both. |
| **The one thing** | `{"events":["list"]}` | For `postgres` and `events`: a bare array; nothing to narrow. |
| **Through a provider** | `{"images":{"actions":["push","list"],"within":{"identities":[…]}}}` | For `providers` and `images`: `within` is `"any"` or a provider reach, by identity, by the provider record's tags, or both. `images` has no bare-array form. |

Mixing shapes is malformed: `tag` among `actions` without `tags`, or `create` inside an Over object, does
not decode. Write a making grant and an over grant as two separate grants.

### `within`

**One grant reaches all, exactly the records it names, or by tags. Never two of them.**

| Reach | `within` | Reaches |
|---|---|---|
| All | `"any"` | every record of the kind |
| Specific records | the kind's naming member, e.g. `{"ids":[…]}`, `{"names":[…]}` | exactly those records |
| Tags | `{"all_tags":[…]}`, `{"any_tags":[…]}` or both | records carrying every one of `all_tags` and any one of `any_tags` |

- **Naming records and tags in one grant is refused**, and so is naming records by two different members. The
  role create or edit, or the tool's registration, fails to decode.
- **"These records, or anything tagged so" is two grants.** Grants only add: a request is allowed when any one
  grant allows it, and no grant takes away what another gives.
- **`{"self":true}` over accounts** names one record: the account that holds the grant. It is what a role
  gives every account over itself, for any accounts action (`get`, `list`, `edit`, `delete`, `logs`,
  `disconnect`, `request`, `tag`, `untag`), so one role serves every account that holds it:
  `{"accounts":{"actions":["get","list","logs","disconnect"],"within":{"self":true}}}` lets each holder read
  its own record and its own command log, and close its own connections.
  It counts as naming records, so it never stands beside tags or `identities`.
- **In a role's grant, the other filter members narrow.** `creators`, `templates`, `active`, `deployed`, dates
  and the rest may stand beside either form, or alone, and all of them must hold. "Tagged `crew` and made from
  template X" is one grant: `{"all_tags":["crew"],"templates":["<id>"]}`.

```json
{"agents":{"actions":["get","list","message","logs"],"within":{"all_tags":["crew"]}}}
{"agents":{"actions":["message"],"within":{"agents":[{"template":"<agent template id>","index":3}]}}}
{"agents":{"actions":["delete"],"within":{"creators":[{"type":"client","identity":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}}]}}}
{"roles":{"actions":["get","grant"],"within":{"names":["operator"]}}}
```

Which member names records differs per kind; the table and the narrowing members per kind are in
[references/grants.md](references/grants.md). For `providers` and `images`, `within` is
`"any"`, `{"identities":[…]}`, or tags, and nothing narrows.

### The kinds

`agents`, `agents_templates`, `tools`, `tools_templates`, `providers`, `civilizations`,
`accounts`, `roles`,
`postgres`, `postgres_compartments`, `events`, `images`, `identities`. There is no separate `logs`, `frontend`, `api`, `exec` or `terminal`
kind: those are *actions* inside the kinds that have them (`logs` over agents, tools and accounts;
`exec` over agents and tools; `frontend` and `api` over tools only; a terminal is judged as `exec`; `usage`
over agents and tools, for `memory-usage` and `disk-usage`).

There is one kind for tools, `tools`, and one for tool templates, `tools_templates`. Nothing makes, edits
or deletes a tool by a request, so `tools` has no `create`, `edit` or `delete`. A role that lists a kind or
an action that does not exist does not decode.

### The attach grant: giving agents tools

Changing which tools an agent's record lists (`agents attach`, `agents detach`) is judged by one
grant of its own shape, over `tools_templates`:

```json
{"tools_templates":{"actions":["attach","detach"],"within":<which tool templates>,"agents":<which agents>}}
```

- `attach` allows `agents attach`, `detach` allows `agents detach`.
- **One grant must reach both the template and the agent.** A grant reaching the template and another
  reaching the agent allow nothing together.
- It is the whole permission: no grant over the agent itself is needed.
- `agents detach` takes a list: every template in it must be reached, or the whole request is `forbidden`.

```json
{"tools_templates":{"actions":["attach","detach"],"within":{"ids":["<tool template id>"]},"agents":"any"}}
{"tools_templates":{"actions":["attach","detach"],"within":"any","agents":{"names":["echo"]}}}
{"tools_templates":{"actions":["attach","detach"],"within":{"all_tags":["approved"]},"agents":{"all_tags":["crew"]}}}
```

The first is one template on any agent; the second any template on one agent; the third tag to tag.
More in [references/grants.md](references/grants.md).

**Every action of every kind, and which command needs it, is in
[references/grants.md](references/grants.md).** Read it before writing a role.

### Requests that need more than one grant

A request naming several things is allowed only when every one is:

- `accounts create` / `accounts edit` naming roles: `create` (or `edit`) over accounts **and** `grant` over
  each role named. An edit that changes the roles needs `grant` over every role in the resulting list, the
  ones kept included; an edit that leaves the roles as they were needs none.
- Seeing a template's arguments (`"arguments": true` on `agents templates get|list`,
  `tools templates get|list`, `tools get|list`): the `get` or `list` grant **and**
  `arguments` over the same template or tool. Arguments carry credentials, so give `arguments` narrowly.
- A transfer: `transfer` over the source **and** `upload` over where it lands.
- Any request with `relay`: `relay` over the civilizations record that is the first ID, on this civilization; the
  request itself is then judged on the remote civilization, as the account the record names.

### Lists

A `list` is judged record by record: it sends what the account's `list` grants reach (then narrowed by the
request's own filter) and nothing else. It is `forbidden` only when no grant holds `list` over the kind at
all. A caller whose grants reach nothing gets `"listed"` with no items, not `forbidden`.

One exception: a list whose body says `"arguments": true` is `forbidden` unless `arguments` grants reach
**every** template the list would show. Kept open with `--watch`, it does not show a later template outside
that reach. With `"arguments": false` the list is judged as any other and no item carries `arguments`.

## Tags, and what a creator is

- **Tags** are plain strings on a record, put on with the family's `tag` request and taken off with `untag`.
  They exist so grants (and list filters) can reach groups of records without naming them. Agents, both
  kinds of template, tools, providers, remote civilization records, accounts,
  roles and the civilization's identities all carry tags.
- A tagging grant limits *which* tags: `{"roles":{"actions":["tag"],"within":"any","tags":["team-a"]}}`
  lets the holder put only `team-a` on roles. Putting several tags in one request needs one grant that
  covers all of them.
- Being able to tag is being able to move a record into another grant's reach. Hand out tagging grants
  with a narrow `tags` list.
- **A creator** is who made a record, carried on every list item as `creator`:
  `{"type":"client","identity":{…}}` for an account (or administrator) over an endpoint,
  `{"type":"agent","template":…,"index":…,"name":…}` for an agent, or
  `{"type":"tool","template":…,"owner":…}` for a tool that made it through the civilization. Only the direct maker is carried. Records are not owned: an account sees and
  acts on exactly what its grants reach, whoever made it. To give an account "its own things only", use
  `within: {"creators":[{"type":"client","identity":<that account>}]}`.

## Roles

```bash
# Create. `grants` may be empty (a role that allows nothing).
diverge run roles create '{"name":"operator","description":"runs the crew agents","grants":[
  {"agents":["create"]},
  {"agents":{"actions":["get","list","message","logs","rename","delete"],"within":{"all_tags":["crew"]}}},
  {"agents":{"actions":["tag","untag"],"within":"any","tags":["crew"]}},
  {"agents_templates":{"actions":["get","list"],"within":"any"}},
  {"events":["list"]},
  {"providers":{"actions":["read"],"within":"any"}}]}'
# -> "created" | "exists" | "forbidden" | {"error":…}

diverge run roles get  '{"name":"operator"}'          # -> {"found":{name, description, grants, accounts, tags, created, creator}}
diverge run roles list                                 # -> {"added":{…}} per role, then "listed"
diverge run roles list '{"accounts":[{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}]}'   # roles alice holds
diverge run roles tag   '{"name":"operator","tags":["team-a"]}'    # -> "tagged"
diverge run roles untag '{"name":"operator","tags":["team-a"]}'    # -> "untagged"
diverge run roles delete '{"name":"operator"}'         # -> "deleted" | "not_found" | "in_use" | "forbidden"
```

`roles edit` takes a JSON Patch (RFC 6902) applied to the document `{"description":…,"grants":[…]}`, whole
or not at all. The name is not editable (a new name is a new role).

```bash
# Append one grant
diverge run roles edit '{"name":"operator","patch":[
  {"op":"add","path":"/grants/-","value":{"tools":{"actions":["get","list"],"within":"any"}}}]}'
# Replace all grants
diverge run roles edit '{"name":"operator","patch":[{"op":"replace","path":"/grants","value":[{"events":["list"]}]}]}'
# Remove the third grant, only if it is what you think it is
diverge run roles edit '{"name":"operator","patch":[
  {"op":"test","path":"/grants/2","value":{"agents":{"actions":["tag","untag"],"within":"any","tags":["crew"]}}},
  {"op":"remove","path":"/grants/2"}]}'
# -> "edited" | "not_found" | "forbidden" | {"error":…} (a patch that does not apply, or a result that is not a role)
```

Rules: `roles delete` answers `in_use` while any account holds the role (take it off the accounts first).
The civilization stores grants exactly as given and checks nothing beyond decoding them, so a grant naming a tag
or a name nothing has is accepted and simply reaches nothing. List filter members for roles: `names`,
`accounts`, `creators`, `all_tags`, `any_tags`, `created_from`, `created_to`, plus `count`. `roles list`
takes `--watch`.

## Accounts

```bash
# Create: the identity is admitted from now on. `roles` may be empty.
diverge run accounts create '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"},
  "description":"crew operator","roles":["operator"]}'
# -> "created" | "exists" | "no_role" | "forbidden" | {"error":…}

diverge run accounts get '{"account":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}}'
# -> {"found":{"identity":{…},"description":…,"roles":[…],"connected":false,"last_connected":…,"tags":[…],
#              "created":…,"creator":{…}}}   (an administrator also carries "admin":true)
#    `creator` is absent for an account the civilization made itself, from `admins`

diverge run accounts list                                  # every account the grants reach, oldest first
diverge run accounts list '{"roles":["operator"],"connected":true}'

# Edit: a JSON Patch over {"description":…,"roles":[…]}. The identity is not editable.
diverge run accounts edit '{"account":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"},
  "patch":[{"op":"add","path":"/roles/-","value":"auditor"}]}'
# -> "edited" | "not_found" | "no_role" | "forbidden" | {"error":…}

diverge run accounts tag   '{"account":{"issuer":"…","subject":"ronald.alice"},"tags":["team-a"]}'   # -> "tagged"
diverge run accounts untag '{"account":{"issuer":"…","subject":"ronald.alice"},"tags":["team-a"]}'   # -> "untagged"

diverge run accounts disconnect '{"account":{"issuer":"…","subject":"ronald.alice"}}'   # -> {"disconnected":2}
diverge run accounts delete     '{"account":{"issuer":"…","subject":"ronald.alice"}}'   # -> "deleted" | "administrator" | "not_found" | "forbidden"
```

What to know:

- **Creating an account does not create the identity.** The subject must exist at its issuer and sign in
  there to get a token (`diverge-config`: `diverge identities login`).
  The issuer string must match the token's `iss` exactly. The civilization needs no entry for that
  issuer of the civilization's own identity, and need not be signed in there: the account record alone admits the identity.
- To use the new account from the CLI, add it to that civilization's accounts
  (`diverge cli civilizations <INDEX> accounts add …`, skill `diverge-config`) and pass `--account <name>`.
- `no_role` (a role the civilization does not have) is answered before `forbidden` (no `grant` over a role named).
- **`accounts edit` closes every connection the account holds**, so it reconnects as it now stands;
  `accounts delete` closes them too. What a deleted account created stays, keeping its creator.
- **`accounts disconnect`** closes every connection made as the account (a client's, and every one
  another civilization dialled as it), answers the count (`0` if none) without waiting, and
  changes nothing else: the account may reconnect at once. An account may disconnect itself. Use it to force a reconnect or to cut a session off; to keep
  someone out, delete the account or take its roles away.
- **Administrators** are listed among the rest, with `"admin":true`, and every request here works on one as on
  any account, but `accounts delete`, which answers `"administrator"`. A grant's `within` reaches one as it
  reaches any account.
- List filter members for accounts: `identities`, `self`, `roles`, `connected`, `creators`, `all_tags`,
  `any_tags`, `created_from`, `created_to`, plus `count`. `accounts list` takes `--watch` (an account's
  `connected` flipping arrives as `changed`).

## Requests (`diverge run requests …`)

A request is a question one party puts to others, and the one answer it gets. The question and the answer
are content blocks, exactly as a chat message's `content` is (`[{"type":"text","text":…}]`): conversation,
not data. The civilization reads neither.

```bash
# Ask. Prints `created`, then `responded` when somebody answers, and ends.
diverge run requests create '{"request":[{"type":"text","text":"Deploy to production?"}],"respondable":true,"to":"all"}'
#   {"created":{"id":"7c0e…"}}
#   {"responded":{"response":[{"type":"text","text":"yes"}],"from":{"type":"client","identity":{"issuer":"…","subject":"ronald.alice"}}}}

# Ask only some. Every member is optional.
diverge run requests create '{"request":[{"type":"text","text":"ready?"}],"respondable":true,"to":{"only":{
  "accounts":[{"issuer":"…","subject":"ronald.alice"}],
  "account_tags":["oncall"],
  "agents":[{"name":"helper"}],
  "agent_tags":[],
  "tools":[{"template":"<tool template id>","owner":"template"}],
  "tool_tags":[]}}}'

# List the requests pending that are made of this account, and end. --watch keeps the list open.
diverge run requests list
#   {"added":{"id":"7c0e…","request":[{"type":"text","text":"Deploy to production?"}],"respondable":true,
#             "from":{"type":"client","identity":{"issuer":"…","subject":"ronald.bob"}},"created":"…"}}
#   "listed"

# Answer one, by its id, from any command.
diverge run requests respond '{"id":"7c0e…","response":[{"type":"text","text":"yes"}]}'
#   "responded"
```

- **`list` is a list like every other.** `added` for each request pending that is made of you, then
  `"listed"`; with `--watch`, then `added` as one comes to be made of you and `removed` as one is answered,
  taken back, or made of you no more. Without `--watch` the command ends at `"listed"`.
- **`respond` is one command, one answer.** `"responded"`: your answer was taken. `"not_found"`: no
  request pending made of you has that id (somebody answered first, its creator took it back, it never
  existed, or it is made of others). `"not_respondable"`: it takes no answer. You need not have listed
  it, and you may answer from a different command or connection than the one that listed it.
- **One answer.** The first answer the civilization takes has answered the request; the creator's `responded`
  names who gave it, and it is removed from every list. Every later answer is `"not_found"`.
- **`respondable` is required on every `create`**: whether the request takes an answer. With `false`, the
  request is a notice: it is listed as any other with `"respondable":false`, `respond` to it is
  `"not_respondable"`, no `responded` is ever printed, and it ends only when its `create` command is ended.
- **A request lives exactly as long as the `create` command.** Ending the command (or its connection
  dropping) takes the request back: it is removed from every list. The civilization keeps no request past that,
  and none across a restart, and sets no time limit: `create` waits until somebody answers. Use
  `--timeout` to bound the wait.
- **Judged as you list.** Whether a request is made of you is judged each time the list is read, with
  the creator's grants as they were at the create: gaining a tag it addresses adds it to your list, and
  losing one removes it.
- **Who may be asked.** Listing and answering need no grant. Creating needs the `request` action, which exists in
  three kinds, each with its own `within` and its own tags: `accounts`, `agents`, `tools`. The members of
  `to.only` are `accounts`, `account_tags`, `agents`, `agent_tags`, `tools` (each
  `{"template":…,"owner":…}`) and `tool_tags`. A tag in `account_tags` names accounts only; an agent or a tool carrying the same
  tag is not addressed by it.
  - A request goes to **everything it names that you may ask**, and silently skips the rest: an account,
    agent or tool the grant for its kind does not reach, the unreached members of a tag, a name that names
    nothing. `"to":"all"` is the same with nothing narrowed.
  - It is refused only when it would go to nobody: `"no_recipient"` when no existing account, agent or tool is
    both named and reachable (also `{"only":{}}`, and `"all"` with nothing reachable).
  - Recipients that exist but are not listing do not refuse it: the request is created and waits.
  - No `request` grant of any of the three kinds: `"forbidden"`.
- **Containers.** An agent and a tool can each list, answer and create, as itself, with the grants its image
  declares.
- An administrator is addressed like any account: by its identity in `accounts`, or by a tag it carries.
- `from` and `to` name a party as a creator is named: `{"type":"client","identity":{…}}` for an account,
  `{"type":"agent","template":…,"index":…,"name":…}` for an agent,
  `{"type":"tool","template":…,"owner":…}` for a tool.

## The civilization's identities (`diverge run identities …`)

These are the OIDC identities the civilization itself is **signed in with**, as
opposed to accounts, which are identities the civilization *admits*. The civilization presents exactly one of them
(its `identity` setting) on every connection it accepts and to every provider it dials, and uses others as "our account" on remote civilizations (`diverge-civilizations`). No
request ever answers a token.

Each has a `source`, which says where it is kept:

| `source` | Kept | Signed in with | Deleted with |
|---|---|---|---|
| `"postgres"` | in the civilization's database | `diverge run identities login` | `diverge run identities delete` |
| `"missing"` | in neither: the civilization only knows of it, by its tags or by a remote civilization record that names it as our account there | signed in again with either | `diverge run identities delete` |
| `"filesystem"` | on the civilization's host, shared with the other Diverge programs there | `diverge identities login`, run on that host | `diverge identities remove`, run on that host |

An identity in both is listed once, as `"postgres"`, and the one on the host is not used. The civilization uses the
ones on its host only while its `filesystem_identities` setting is `true`, the default (`diverge-config`).

```bash
diverge run identities list                         # -> {"listed":[{"issuer":…,"subject":…,"tags":[…],"source":"postgres"}, …]}
diverge run identities list '{"issuers":["https://identity.diverge.network"],"any_tags":["peer"]}'
diverge run identities get   '{"identity":{"issuer":"…","subject":"ronald.civilization-a"}}'                  # {"found":{…}} | "not_found"
diverge run identities tag   '{"identity":{"issuer":"…","subject":"ronald.civilization-a"},"tags":["peer"]}'   # "tagged" | "not_found"
diverge run identities untag '{"identity":{"issuer":"…","subject":"ronald.civilization-a"},"tags":["peer"]}'   # "untagged"
diverge run identities delete '{"identity":{"issuer":"…","subject":"ronald.old"}}'   # "deleted" | "in_use" | "filesystem" | "own" | "not_found"

# Sign an identity in, kept in the civilization's database. At Diverge's own issuer the command approves the code
# itself and waits; the account whose username is ronald must be signed in under the CLI's root first.
diverge run identities login --issuer https://identity.diverge.network --subject ronald.civilization-a --client-id diverge
# -> {"signed_in":{"issuer":…,"subject":…}}
# -> or, refused: "held" | "forbidden" | {"error":…}, or an error naming the account to sign in

# At any other issuer the command prints the code and ends; the wait goes on in the background.
diverge run identities login --issuer https://auth.example.com --subject alice --client-id my-client
# -> {"pending":{"user_code":…,"verification_uri":…,"expires_in":…}}   then the command ends
# Approve the code at the issuer, then check that it worked:
diverge run identities list
```

- `identities list` is a snapshot: one `listed` answer holding the array, then the end (no `--watch`).
- `login` flags stand in for body members (`--issuer`, `--subject`, `--client-id`, `--scope`, `--resource`);
  a JSON body with the same members works too. The device code is the only login there is: no password,
  and no browser is opened.
- **At `https://identity.diverge.network`, exactly**, the login needs no person. The subject is
  `<username>.<name>`, and the account with that username (a GitHub or Google sign-in) must already be signed
  in under the CLI's own root with `diverge identity.diverge.network accounts login <issuer>`. The command
  approves the code as that account, waits, and prints `signed_in`. See `diverge-config`.
- **At any other issuer** the command ends once `pending` is printed. A background process of the CLI keeps
  the connection the login lives on until the code is approved, denied or expires, and prints nothing. The
  outcome is read from `identities list`: the identity is there, with `source` `"postgres"`, once the login was
  approved as the subject named.
- A login replaces the identity if the civilization's database has it already. `held` means another login of the
  identity is under way; nothing was asked of the issuer.
- An identity signed in this way is the civilization's alone: the CLI, the provider and the viewer on its host do
  not have it.
- `delete` answers `"filesystem"` for an identity that is only on the civilization's host, and `"own"` for the one
  the civilization is, which is never deleted. `"in_use"` means a remote civilization record names it as our
  account there, whether the identity is there or missing: delete that record first (`diverge-civilizations`).
  A delete takes the identity's tags with it, unless the identity is on the civilization's host too: that one is
  used from then on, with the tags.
- A `"missing"` identity cannot be presented until it is signed in again. With `filesystem_identities` set to
  `false`, one that is only on the host is `"missing"` as well, if it has tags or a record names it.
- Signing an identity in does not make the civilization present it: which identity the civilization presents
  stays the civilization's `identity` setting.
- Grants: `{"identities":["login"]}` for an identity the civilization does not have yet;
  `{"identities":{"actions":["get","list","login","delete"],"within":…}}` for those it has (filter members `issuers`,
  `subjects`, `all_tags`, `any_tags`); the tagging shape for `tag`/`untag`.
- This is not `diverge identities login` (no `run`), which signs in on the host the CLI runs on and for the programs there. See
  `diverge-config`.

## Worked example: a narrow account for one team

```bash
ISS=https://identity.diverge.network
# 1. As an administrator: a role that reaches only what carries the tag "team-a".
diverge run roles create '{"name":"team-a","grants":[
  {"agents":["create"]},
  {"agents":{"actions":["get","list","message","logs","filetree"],"within":{"all_tags":["team-a"]}}},
  {"agents":{"actions":["get","list","rename","delete"],"within":{"creators":[{"type":"client","identity":{"issuer":"'$ISS'","subject":"ronald.alice"}}]}}},
  {"agents":{"actions":["tag"],"within":{"creators":[{"type":"client","identity":{"issuer":"'$ISS'","subject":"ronald.alice"}}]},"tags":["team-a"]}},
  {"agents_templates":{"actions":["get","list"],"within":"any"}},
  {"accounts":{"actions":["logs"],"within":{"identities":[{"issuer":"'$ISS'","subject":"ronald.alice"}]}}}]}'
# 2. The account.
diverge run accounts create '{"identity":{"issuer":"'$ISS'","subject":"ronald.alice"},"roles":["team-a"]}'
# 3. Tag the existing agents the team should see.
diverge run agents tag '{"agent":{"name":"echo"},"tags":["team-a"]}'
# 4. Check as alice (after adding her to the civilization's accounts: diverge cli civilizations <INDEX> accounts add …).
diverge run --account alice agents list
```

## Diagnosing a refusal

There are three different failures. Tell them apart first.

| What you see | What it is |
|---|---|
| The command fails before any answer: the civilization "closed the connection with no answer" / rejected | **Not admitted.** The identity is no account and no administrator of this civilization, or its issuer is not in the civilization's `identities`, or the token could not be had (not signed in on this root). Fix: `accounts create` (as an administrator), check the identity of the CLI account you dialled as (`diverge cli civilizations <INDEX> accounts get`), `diverge identities list`. |
| The answer is `"forbidden"` | **Admitted, not allowed.** No grant of the account allows this action over everything the request names. |
| The answer is `"not_found"`, `"no_role"`, `"in_use"`, `{"error":…}` | The request was allowed and came to something else. Not an access problem. |

For `"forbidden"`, work through this list:

1. **Who was I?** The CLI dials as that civilization's default account (`diverge cli civilizations <INDEX> default get`) unless `--account` says
   otherwise. `diverge run accounts get '{"account":{…}}'` shows the account's `roles` and whether `admin`.
2. **What do the roles grant?** `diverge run roles list '{"accounts":[<identity>]}' --jq '.added | {name, grants}'`.
3. **Is the action held at all?** Look the command up in [references/grants.md](references/grants.md): the
   kind and the action it needs. A making action (`create`, `add`, `insert`, `login`) needs the bare-array
   grant; an Over grant listing `create` does not exist.
4. **Does `within` reach the record?** Get the record as an administrator and test the filter by hand:
   every member given must pass (tags, names, creators, `active`, …). A `within` with a tag the record does
   not carry reaches nothing. `forbidden` is also what a record that exists but is out of reach answers;
   with no grant of the action at all, `forbidden` comes before the record is even looked up.
5. **Does the request name a second thing?** See "Requests that need more than one grant": roles named in
   an account, a template's `arguments` asked for, a transfer's destination, the first `relay` ID.
6. **Tagging:** the grant's `tags` must cover every tag in the request, or be `"any"`.
7. **Relayed?** With `relay`, `forbidden` can come from this civilization (no `relay` grant reaching the record)
   or from the remote, which judges the request as the account the record names, by *its* roles there. If
   that account is an administrator there, it is allowed everything there.
8. **Is the requester a container?** A tool's container and an agent's container each hold only what
   their image's program declared at registration, and are no account. No request is closed to a
   container as such: `frontend` and `api` are judged for it as for an account. See
   "Grants a container's image declares" in the grants reference.
9. **Read the command log.** The civilization keeps every request a requester put, with whether it was let
   through. As an administrator (or with `logs` over accounts):

   ```bash
   diverge run logs '{"of":{"type":"account","issuer":"https://identity.diverge.network","subject":"ronald.alice"}}' \
     --jq '.item.account | select(.allowed == false) | {logs_index, created, path, request}'
   ```

   `allowed:false` is exactly a `forbidden`; `path` is the request (`agents/message`), `request` its body.
   An administrator's log is read the same way.
   See `diverge-logs`.

Fixes, in order of preference: tag the record so an existing grant reaches it; add a narrowly scoped grant
to the role with `roles edit`; add a role to the account with `accounts edit` (this disconnects it).
Changes apply at the next request; nothing needs restarting.

## Not verified

- The whole access model is read from the SDK and civilization source and from the CLI's schemas. The read-only
  requests (`accounts list|get`, `roles list`, `identities list`, `logs`) were run against a live civilization as
  an administrator; no account, role or tag was created, edited or deleted while writing this, and no
  request was run as a non-administrator account.
- The exact error text of an unadmitted connection is the CLI's own and may differ by version.
- The SDK's module documentation mentions an `assign` action over accounts; no such action exists in the
  grant types on this branch, so it is not listed.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
