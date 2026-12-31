---
name: diverge-access
description: Who may do what on a Diverge civilization. Covers accounts (an (issuer, subject) identity the civilization admits), the civilization's administrators, authorizers (what every account, agent template and tool template names to decide its requests — `"admin"`, `"none"`, or a tool that answers yes or no to each one), choosing, naming, changing and holding one, tags, creators, requests (a question put to accounts, agents and tools, and the one answer it gets), the civilization's own identities, and how to diagnose an `unauthorized`, `unauthorized_with_error` or `authorizer_not_found` answer or a connection the civilization closes. Load it before running any `diverge run accounts …`, `diverge run requests …` or `diverge run identities …` command, when creating an account for a person, an agent host or another civilization, when choosing the `authorizer` of an account or a template, when deciding what an agent or a tool may ask of the civilization, when disconnecting an account, when asking an account or a tool a question and waiting for its answer, when listing and answering the questions asked of this account, or whenever a Diverge request answers `unauthorized`.
---

# Diverge access: accounts and authorizers

A Diverge civilization serves every request for exactly one requester: an **account** (an identity the
civilization admits), an agent's container, or a tool's container. Every account, every agent template and every
tool template names exactly one **authorizer**, and the civilization asks it about each request before serving it.
The answer is yes or no.

All commands here are `diverge run <family> <request> '<JSON body>'`. Each prints one compact JSON line per
answer. Run `<command> request-schema` or `<command> response-schema` for exact shapes (they dial nothing).
Every body may also carry `justification`, a string that says why you are running the command, and `relay` (see the
`diverge-civilizations` skill).

## The model in six rules

1. **An identity is `(issuer, subject)`**, written `{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}`.
   It is what a client's access token establishes in the handshake, once the client has proven it holds
   the key that token is bound to. The civilization keeps no list of
   trusted issuers: an identity from any issuer connects once a record (account, provider) names it.
2. **An account is one identity the civilization admits**, with a description, an authorizer and tags. One account per
   identity; the identity is the account's name and never changes. An identity that is no account
   and no provider is refused in the handshake: the connection closes with no frame.
3. **An administrator is an account that is always authorized**, whatever authorizer it names. Which accounts are
   administrators is the civilization's `admins` setting (`diverge civilization admins get`), read once at its start
   (see `diverge-config` to change it): every identity named there is one, and is made an account, with the authorizer
   `"none"`, if it is none. So a fresh civilization's first accounts are its administrators, and they make the others.
   - It cannot be deleted (`"administrator"`), and `accounts create` of its identity answers `"exists"`.
   - **Taken out of `admins`, it stays an account** after the next start, with the authorizer it names. An
     account the civilization made from `admins` names `"none"`, so it may do nothing from then on, unless its
     authorizer was edited.
4. **Admin status is local to one civilization.** Being an administrator of civilization A gives nothing on civilization B.
   A request relayed to B is served as whatever account the presented identity is **on B**. B knows nothing of who it
   was relayed for, and asks that account's authorizer alone.
5. **A container is judged by its template.** What an agent or a tool may ask of the civilization is decided by the
   `authorizer` of the template it was made from. Its image has no say in it.
6. **Every request is asked about fresh**, once, before it is relayed or served, `info` included. What passes inside a
   request already open (terminal input, the calls within an `agents connect`) is not asked about again, and nor
   is a request to a public URL a tool is exposed at.

## Authorizers

An `authorizer` is one of four values:

| Form | Is |
|---|---|
| `"admin"` | Everything is authorized, and nothing is asked |
| `"none"` | Nothing is authorized, and nothing is asked: every request is answered `"unauthorized"`, `info` included |
| `{"template":"<tool template id>"}` | The one tool of a template whose image's `scope` is `template`. It is made if there is none |
| `{"template":"<tool template id>","agent":{"template":"<agent template id>","index":3}}` | The tool of that template which that one agent owns, where the image's `scope` is `instance`. It must exist already. The agent is never named by name |

It is **required** in three places: `accounts create`, `agents templates create` and `tools templates create`.

### What an authorizer decides

- **Yes or no, to the whole request.** The tool is told who asks, the request's path (`agents/message`, `logs/list`) and
  its whole body. An authorized request does all of what it says: a `list` shows everything its own filter matches,
  `images read` looks everywhere, `requests create` reaches everyone it addresses. Nothing is left out of an answer
  because of who asked. An authorizer that finds a list's filter too wide refuses the request.
- **It is started for it.** An authorizer that is not running is deployed, held up while it is asked, and stopped when
  idle, as any tool (`diverge-tools`). Its log's `deployed` says `"cause":"authorizer"`. The questions themselves
  are not in its log.
- **There is no time limit.** A request waits as long as its authorizer takes. Bound a command with `--timeout`.
- **Messages keep their order.** Messages from the same sender to the same agent are delivered in order, so a later
  one waits while the authorizer decides on an earlier one.
- **It sees credentials.** The body it is given is whole, a template's `arguments` included. Name only an image you
  would trust with them.

### Choosing one

- **`"admin"` for whatever you trust with everything.** It is the right one for your own accounts. An agent or a tool whose template says `"admin"` may do anything on the civilization, to every
  record of it: choose it for an image only when you mean that.
- **`"none"` for whatever asks the civilization for nothing**, which is most tools and many agents. It limits only
  the requests its program puts to the civilization: the agent still runs, is messaged, and uses its tools and its
  database.
- **Otherwise a tool whose image is an authorizer**: one whose `DIVERGE.md` says `"authorizer": true`
  (`diverge run images read --info`, skill `diverge-images`). What it allows is the image's own to say and is set by
  its `arguments`, so a different policy is usually a different tool template. To write one, see
  `diverge-development`.
- **The authorizer's own template names one too.** It governs what the authorizer itself may ask of the civilization.
  For an image that asks nothing, name `"none"`.

**What amounts to giving everything away.** An authorizer that allows one of these allows, in effect, whatever the
requester then makes of it:

| Request | Because |
|---|---|
| `accounts/create`, `accounts/edit` | the `authorizer` in the body may be `"admin"` |
| `agents/templates/create`, `tools/templates/create` | the same |
| `agents/exec`, `agents/terminal`, `tools/exec`, `tools/terminal`, uploads and transfers | whoever is inside a container may ask what that container may |
| `postgres/compartments/connect` | full read and write of a compartment, an authorizer's own included |
| `identities/login`, `identities/delete` | the civilization's own identities |
| anything with a `relay` in its body | it is served elsewhere, as this civilization's account there |

An authorizer reads the body, so it can allow such a request for some bodies only.

**`logs/accounts/delete` removes the record of what accounts did.** Whoever may ask it can erase their own command
log or anyone's, though the delete itself is always left in the log of the account that asked. Its `accounts` names
exactly whose logs would go; `logs_index_to` and `created_to` say how far, and with neither, all of each goes.
`logs/tools/delete` does the same to the record of who called which tools, its `tools` naming them, and
`logs/agents/delete` to agents' whole conversations, its `agents` naming them.

**An agent is given tools by three requests, not one.** An authorizer that limits which tools agents get must look at
all of them:

| Request | What to look at in the body |
|---|---|
| `agents/attach` | `template`: the tool template |
| `agents/templates/create` | `tools`: every tool template each agent of the template will have |
| `agents/create` | `template`: the agent template, which brings its `tools` with it |

Each names templates by id alone. Allow the ids you know, rather than refuse the ones you do not want.

### Naming one

It is checked where it is named. `accounts create`, `accounts edit` and both `templates create` answer:

- `"authorizer_not_found"`: there is no such tool template, or, for an agent's own tool, no such tool. Nothing was
  made or changed.
- `{"error":…}`: the image is not a tool's, its `DIVERGE.md` does not say `"authorizer": true`, its `scope` is not the
  one the form is for, or the tool is not there yet and cannot be made, for a reason `agents attach` would also
  give (`diverge-tools`).

Nothing else is checked. A tool that cannot be started now is accepted, and requests are answered
`unauthorized_with_error` until it can.

An agent template cannot list a tool template whose authorizer is a tool of one of that template's own agents: each id
would have to contain the other. Attach such a tool to the agent once it exists.

### Changing one

- **An account's**: `accounts edit`, replacing `/authorizer`. It closes the account's connections, so the new one
  applies at once.
- **A template's never changes.** It is part of the template and of its id: a different authorizer is a different
  template, and so other agents and tools.

### A named tool is held

While an account or a template names a tool, the tool is held as if an agent had it: an `eager` one is kept running,
what it exposes stays open, and it cannot be deleted.

- `tools delete` answers `in_use`, naming the `accounts`, `agent_templates` and `tool_templates` that name it beside the
  `agents` that have it.
- `agents delete` answers `in_use` with the same three lists while a tool the agent owns is named, with one exception:
  **a tool template that only this agent uses is deleted with the agent**, and so are its tools and their data, instead
  of refusing the delete. Only this agent uses it when every tool made from it (at least one) is owned by the agent, or
  is shared (`scope: "template"`) and had by no other agent, and no agent template lists it. It is all or nothing: if anything else names such a tool,
  nothing is deleted.
- If `agents delete` lists a tool template that other agents use, take its tool from them (`agents detach`, or delete an
  agent whose template lists it). If an agent template lists it, delete that agent template first. If it lists one no
  agent uses, delete that template's tools and then the template.
- To let it go: delete the template, delete the account, or edit the account to name another.

## Tags, and what a creator is

- **Tags** are plain strings on a record, put on with the family's `tag` request and taken off with `untag`.
  List filters reach groups of records by them, `requests create` addresses by them, and an authorizer may go by
  them. Agents, both kinds of template, tools, providers, remote civilization records, accounts, Postgres
  compartments and the civilization's identities all carry tags.
- **A creator** is who made a record, carried on every list item as `creator`:
  `{"type":"client","identity":{…}}` for an account over an endpoint,
  `{"type":"agent","template":…,"index":…,"name":…}` for an agent, or
  `{"type":"tool","template":…,"owner":…}` for a tool that made it through the civilization. Only the direct maker is
  carried. Records are not owned: having made one gives no right to it.

## Accounts

```bash
# Create: the identity is admitted from now on.
diverge run accounts create '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"},
  "description":"crew operator","authorizer":{"template":"<tool template id>"}}'
# -> "created" | "exists" | "authorizer_not_found" | "unauthorized" | {"error":…}

diverge run accounts get '{"account":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"}}'
# -> {"found":{"identity":{…},"description":…,"authorizer":{…},"connected":false,"last_connected":…,"tags":[…],
#              "created":…,"creator":{…}}}   (an administrator also carries "admin":true)
#    `creator` is absent for an account the civilization made itself, from `admins`

diverge run accounts list                                  # every account, oldest first
diverge run accounts list '{"connected":true,"all_tags":["crew"]}'

# Edit: a JSON Patch over {"description":…,"authorizer":…}. The identity is not editable.
diverge run accounts edit '{"account":{"issuer":"https://identity.diverge.network","subject":"ronald.alice"},
  "patch":[{"op":"replace","path":"/authorizer","value":"admin"}]}'
# -> "edited" | "not_found" | "authorizer_not_found" | "unauthorized" | {"error":…}

diverge run accounts tag   '{"account":{"issuer":"…","subject":"ronald.alice"},"tags":["team-a"]}'   # -> "tagged"
diverge run accounts untag '{"account":{"issuer":"…","subject":"ronald.alice"},"tags":["team-a"]}'   # -> "untagged"

diverge run accounts disconnect '{"account":{"issuer":"…","subject":"ronald.alice"}}'   # -> {"disconnected":2}
diverge run accounts delete     '{"account":{"issuer":"…","subject":"ronald.alice"}}'   # -> "deleted" | "administrator" | "not_found" | "unauthorized"
```

What to know:

- **Creating an account does not create the identity.** The subject must exist at its issuer and sign in
  there to get a token (`diverge-config`: `diverge identities login`).
  The issuer string must match the token's `iss` exactly. The account record alone admits the identity.
- To use the new account from the CLI, add it to that civilization's accounts
  (`diverge cli civilizations <INDEX> accounts add …`, skill `diverge-config`) and pass `--account <name>`.
- **`accounts edit` closes every connection the account holds**, so it reconnects as it now stands;
  `accounts delete` closes them too. What a deleted account created stays, keeping its creator.
- **`accounts disconnect`** closes every connection made as the account (a client's, and every one
  another civilization dialled as it), answers the count (`0` if none) without waiting, and
  changes nothing else: the account may reconnect at once. Use it to force a reconnect or to cut a session off; to
  keep someone out, delete the account.
- **Administrators** are listed among the rest, with `"admin":true`, and every request here works on one as on
  any account, but `accounts delete`, which answers `"administrator"`. An administrator's authorizer may be edited; it
  counts only once the account is one no more.
- List filter members for accounts: `identities`, `self` (`true`: only the account asking), `connected`, `creators`,
  `all_tags`, `any_tags`, `created_from`, `created_to`, plus `count`. `accounts list` takes `--watch` (an account's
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
- **Addressed as you list.** Whether a request is made of you is judged each time the list is read: gaining a
  tag it addresses adds it to your list, and losing one removes it.
- **Who is asked.** The members of `to.only` are `accounts`, `account_tags`, `agents`, `agent_tags`, `tools` (each
  `{"template":…,"owner":…}`) and `tool_tags`. A tag in `account_tags` names accounts only; an agent or a tool carrying the same
  tag is not addressed by it. The request goes to everything addressed that exists, and `"to":"all"` to every
  account, agent and tool there is.
  - `"no_recipient"`: nothing that exists is addressed (also `{"only":{}}`).
  - Recipients that exist but are not listing do not refuse it: the request is created and waits.
- **Containers.** An agent and a tool can each list, answer and create, as itself, when its template's authorizer
  allows the command.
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
# -> or, refused: "held" | "unauthorized" | {"error":…}, or an error naming the account to sign in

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
- This is not `diverge identities login` (no `run`), which signs in on the host the CLI runs on and for the programs there. See
  `diverge-config`.

## Diagnosing a refusal

| What you see | What it is |
|---|---|
| The command fails before any answer: the civilization "closed the connection with no answer" / rejected | **Not admitted.** The identity is no account of this civilization, or the token could not be had (not signed in on this root). Fix: `accounts create` (as an administrator), check the identity of the CLI account you dialled as (`diverge cli civilizations <INDEX> accounts get`), `diverge identities list`. |
| `"unauthorized"` | **Admitted, and refused.** The requester's authorizer said no, or is `"none"`. Nothing was done. Do not retry: the answer is a decision. |
| `{"unauthorized_with_message":"…"}` | **Admitted, and refused, with a word on it.** The authorizer said no and says more, often what you may do instead. Nothing was done. Do not repeat the same request: read the message, and make the request it allows, or add the `justification` it asks for. |
| `{"unauthorized_with_error":…}` | **Admitted, and nobody answered.** The authorizer could not be started, failed, or answered with something that is no answer, an answer over 64 MiB included. The error says which. Nothing was done. |
| `"authorizer_not_found"` | The request was allowed. The `authorizer` in its body names no tool. |
| `"not_found"`, `"in_use"`, `{"error":…}` | The request was allowed and came to something else. Not an access problem. |

Work through this list:

1. **Who was I?** The CLI dials as that civilization's default account (`diverge cli civilizations <INDEX> default get`)
   unless `--account` says otherwise. `diverge run accounts get '{"account":{…}}'` shows the account's `authorizer` and
   whether it is `admin`. For a container, it is the `authorizer` of its template (`agents templates get`,
   `tools templates get`).
2. **Read the command log.** Every request is kept with the authorizer asked and what came of it:

   ```bash
   diverge run logs list '{"of":{"type":"account","issuer":"https://identity.diverge.network","subject":"ronald.alice"}}' \
     --jq '.item.account | select(.authorized == false) | {logs_index, created, path, request, authorizer, authorizer_error, authorizer_message}'
   ```

   `authorizer_error` is there only when no answer came, the requester leaving before the answer included.
   `authorizer_message` is there only when the authorizer said something with its refusal. A container's own requests are `command` entries in its own
   log. See `diverge-logs`.
3. **For `unauthorized` and `unauthorized_with_message`**, read the message, where there is one, then what the authorizer allows: its image's `DIVERGE.md`, and its template's `arguments`.
   Every body may carry `justification`: why you are running the command. An authorizer may weigh it, or refuse without
   one. Where the message asks for a reason, or for a better one, send the request again with the true reason in
   `justification`. Never make one up.
4. **For `unauthorized_with_error`**, look at the authorizer as at any tool that will not start: its log
   (`diverge run logs list '{"of":{"type":"tool",…}}'`), and its `exposures`, since a tool with a closed exposure is not
   started (`diverge-tools`).
5. **Relayed?** With `relay`, the refusal can come from this civilization, whose authorizer is asked about the whole
   request, `relay` included, or from the remote, which asks the authorizer of the account the record names.

**An administrator is never locked out**, so a broken authorizer is always repaired as one.

## Not verified

- The whole access model is read from the SDK and civilization source and from the CLI's schemas. No authorizer
  has been asked about a request on a live civilization.
- The exact error text of an unadmitted connection is the CLI's own and may differ by version.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
