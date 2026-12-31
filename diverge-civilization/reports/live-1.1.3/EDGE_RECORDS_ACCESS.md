# Live test plan: records, authorization and storage (unreleased 1.1.3)

Everything here comes from reading the source on branch `1-1-13-bug-fixes`. Nothing was compiled or run, so every bug
is a suspicion until a live step shows it. Paths are relative to `diverge-civilization/src` unless they begin with
`sdk/` (`diverge-sdk-rs/src`) or `skills/` (`diverge-skills`). "sql" is `store/schema.sql`.

Words used for the probes:

- **auth tool**: the tool probe with `"authorizer": true` in its document. It answers `POST /authorizer` as told by
  its arguments, or by the request's `justification`: `yes`, `no`, `no+message`, `garbage` (200 with a body that is
  no answer), `500`, `hang`, `crash` (the program exits), `slow:N`.
- **scope T / scope I**: image scope `template` / `instance`.
- **ADM**: an administrator. **ACC**: an ordinary account.

Rig needs: tool images T-lazy, T-eager, I-lazy and I-eager, all with `authorizer`; one tool image without it; one agent
image, lazy and eager; `idle_seconds` short (3); direct SQL access to the civilization's own database for checking.

---

## Suspected bugs

### 1. A client's compartment connection dropped while it is being made leaks a Postgres advisory lock. It can hang the whole civilization

- **Trace.** `serve/postgres/compartments/connect.rs:87-125` polls `connect::run` inline in a `select!` and returns, so
  dropping `run`, on the client's `Close`, cancel or departure. `run` may then be inside `database::provisioned`
  (`database/scopes.rs:153-172`). That takes a session lock, `pg_advisory_lock` (`database/provision.rs:66-72`, called
  at `scopes.rs:235`), on a pooled connection, and releases it only by code after the await (`scopes.rs:163`).
  Dropping the future skips both the unlock and `close_on_drop`, so the connection returns to the pool still holding
  the lock.
- **Effect.** The next create, connect, or delete of what owns that compartment waits on the lock with no limit
  (`scopes.rs:235`, `273-279`, `294`), each holding one of only 8 pool connections (`store/store.rs:14-17`), and a
  delete also holds its template locks. Eight such waits stop every request of the civilization. The lock is
  re-entrant, so a waiter that happens to get the same pooled connection passes: expect it to be intermittent.
- **Not affected.** A container's own connection runs on a spawned task (`containers/answerers/postgres.rs:29`), and
  nothing aborts it.
- **Repro.** Loop over fresh agents: `agents create`; `postgres compartments connect` to its `instance`, send the
  startup packet, then `Close` (or kill the client) after a random 0-150 ms. After each, `postgres compartments create`
  on the same compartment with a 20 s bound, then `agents delete`. Confirm with
  `SELECT * FROM pg_locks WHERE locktype = 'advisory'` while idle: there must be none.
- **Confidence:** 85%. The dropped future is certain. That sqlx does not reset session locks is from knowledge of sqlx,
  not checked in its source.

### 2. A client's compartment connection ended by `Close` or by leaving stays listed as open until a restart

- **Trace.** `database/connect/run.rs:167-177` registers the backend and the connection, awaits the relay, then removes
  them. `Live::open_connection` returns a bare `u64`, with no guard that removes it on drop (`civilization/live.rs`),
  and `serve/postgres/compartments/connect.rs:118-124` drops the future on `Close` or departure, so the removal never
  runs. Only an end from the database's side, or Postgres's own Terminate, is clean.
- **Effect.** A permanent row in `postgres list`, a `connections` count that never falls, and `postgres compartments
  delete` of that image compartment answering `in_use` for good (`serve/postgres/compartments/delete.rs`, rule 3).
  The backend's key stays registered to its holder as well.
- **Repro.** R60.
- **Confidence:** 95%.

### 3. A database of 1.0.4 to 1.0.7 stops the start for good

- **Trace.** Those releases made `diverge.tools` with the columns `remote_agent` and `daemon`. The `$owned$` block (sql
  388-417) fires on `remote_agent`, then adds a CHECK that names a column `civilization`. That column does not exist:
  the rename of daemon to civilization rewrote the migration's text, not the old databases. The statement errors, the
  one schema transaction rolls back, and every start fails the same way. The comment at sql 82 promises that a 1.0.7
  database is brought forward.
- **Reach.** Needs a database the new civilization actually opens: a `remote` one, or a local cluster moved by hand
  (bug 4). **1.0.3 and 1.1.2 are not affected**: 1.0.3's `tools` is dropped first, and 1.1.2 has no such column.
- **Repro.** R71.
- **Confidence:** 95%.

### 4. A local installation of any 1.0.x is not brought forward: the new civilization starts empty

- **Trace.** `git show v1.0.3:diverge-postgres/src/serve/run.rs:28` keeps the cluster in `<root>/daemon/postgres`; this
  tree's `diverge-postgres/src/serve/run.rs:28` uses `<root>/civilization/postgres`. A search of the tree's Rust and
  shell files found nothing that moves or mentions the old folder. So the 1.0.3 migration can only run on a `remote`
  database or after a manual move.
- **Effect.** No error: an upgrade looks like total data loss. It may be known and accepted.
- **Repro.** R70.
- **Confidence:** 90% on the behaviour; whether it is intended is not for me to say.

### 5. An account that edits, deletes or disconnects itself may never get the answer

- **Trace.** `serve/accounts/edit.rs:74`, `delete.rs:42` and `disconnect.rs:37` tell the account's connections to close
  before the answer is written. The connection loop breaks at once and drops the session (`serve/connection.rs:114-142`),
  which ends every scope's window with `Ended::Connection` (`sdk/wire/server/session.rs`, `end`), after which
  `send_response` returns without writing (`sdk/wire/server/scope_handle.rs:345-350`). `edit` with a tool authorizer
  (`settle`) and `delete` (removing the log) do database work between the two, so there the answer is nearly always lost.
  For `disconnect` it is a close race. Its rule 3 (`disconnect.rs:27-28`) says an account may disconnect itself.
- **Effect.** The change is made and the client sees a failure.
- **Repro.** R23.
- **Confidence:** 90% for `edit` with a tool authorizer and for `delete`; 60% that `disconnect` loses it now and then.

### 6. First connections as several different new roles of one compartment can fail with "tuple concurrently updated"

- **Trace.** `database/provision.rs:131` runs `GRANT CONNECT ON DATABASE <owner> TO <member>`, which updates the one
  `pg_database` row of the compartment. Makings of different roles run at once, since each takes the compartment's lock
  shared (`database/scopes.rs:196`) and only its own role's lock alone (`scopes.rs:203`). `database/connect/run.rs:126-129`
  does not retry, and answers SQLSTATE `08004`.
- **Repro.** R59.
- **Confidence:** 75%. Two connections as the same new role are safe.

### 7. Two changes of who has an eager tool can leave it not kept though an agent has it

- **Trace.** `containers/eager/held.rs:31-49` reads the records, then acts, with no lock over the two. Agent A detaches a
  shared eager tool and reads "nobody"; agent B attaches it and reads "somebody", keeps it (already kept, a no-op), and
  attaches; then A's half runs `unkeep`. The reverse order leaves a tool kept that nothing has.
- **Effect.** The tool goes down after `idle_seconds` and is not restarted, against `skills/diverge-tools` ("held up as
  well while any has it"). The next use or a civilization restart heals it.
- **Repro.** R41.
- **Confidence:** 80% that the race exists; low chance per try.

### 8. A template with members the civilization does not know is accepted and the members are dropped

- **Trace.** Neither template type has `deny_unknown_fields` (`sdk/civilization/template`,
  `sdk/civilization/endpoints/tools/templates/template.rs`), though the authorizer, reference and expose types in them do.
  `skills/diverge-tools` says "These members and no others".
- **Effect.** A 1.1.2 body with `provider` or `volume_mounts` answers `created` and makes an agent without its mounts,
  under the id of the body without them. A misspelt optional member, such as `tool` for `tools`, does the same silently.
- **Repro.** R30.
- **Confidence:** 90% on the behaviour; it may be a choice.

### 9. A 1.0.9 database with an account's agent that listed a tool also stops the start

- **Trace.** `accounts_agents_tools.tool` in 1.0.9 references `tools` with `ON DELETE RESTRICT`. The `$local$` block that
  would drop that table asks for the column `tools.civilization`; 1.0.9 calls it `daemon`, so the block returns, and
  `DELETE FROM diverge.tools` in `$authorized$` (sql 845-909) is refused. Same cause and reach as bug 3.
- **Confidence:** 85%.

### 10. A tool whose own program asks to change its agent's tools before it is ready hangs both for good

- **Trace.** An agent's start holds the agent's start lock while it waits for every tool to come up
  (`containers/start.rs`, setup rule 2). `agents attach` and `agents detach` wait for the same lock
  (`serve/agents/attach.rs:71`, `detach.rs:67`). A tool program that awaits an `agents attach` to its own agent before it
  answers `/register` waits on the start that waits on it. Nothing here has a time limit.
- **Effect.** The agent, and every later message to it, hangs until the tool's container is ended.
- **Repro.** R42.
- **Confidence:** 85% if the provider lets a program use its civilization connection before it is registered, which I did
  not check. Only a program's own doing causes it.

### 11. Smaller ones

| # | What | Trace | Confidence |
|---|---|---|---|
| 11a | `tools list --watch`: renaming an agent gives `added` and `removed` for each tool it owns, not `changed`. The key holds the owner's name | `serve/tools/list.rs:55,98`; `sdk/civilization/key/agent.rs` derives `Eq` with `name`; `serve/stream/diff.rs` | 95%, whether wanted is unclear |
| 11b | Two `identities tag` at once on an identity with no tags and no row of its own (one on the host): one set is lost, since there is no row to lock | `store/identities/kept.rs:225-233`, `serve/identities/tag.rs:27-39` | 95% |
| 11c | An agent template may name a tool's image (nothing checks it). An `image` compartment first made from outside is then recorded as kind `agent`; once that template is deleted, it can be deleted while tool templates still use the image | `store/postgres_compartments/of.rs:23-34`, `holds.rs` rules 3 and 4 | 85% |
| 11d | A request that crosses an `accounts edit` can get `unauthorized_with_error` "the authorizer is not there": the account and its named tool are read by two statements with no transaction | `authorizers/authorize.rs:137-143` | 90% possible, tiny window |
| 11e | `agents attach` crossing the `agents delete` of the same agent can answer a raw foreign-key `error` in place of `not_found` | `serve/agents/attach.rs:142-152` takes no lock on the agent's row | 70% |
| 11f | Detaching an eager tool at the instant its container dies can abort its supervisor inside the run's take-down, leaving the log with no `undeployed` | `containers/eager/keep.rs:32-38`, `supervise.rs:65-67` | 50%, very rare |
| 11g | A 1.0.3 database keeps a dead `diverge.daemons` table and three dead `providers` columns. Harmless: the columns have defaults | sql `$dialled$` 114-161 looks for the new names | 95% |

### Checked and found sound

- An agent or tool deleted while it starts: the start looks for its row after it is live and undoes itself
  (`containers/start.rs`, `containers/deploy/tool.rs:167-184`).
- An `image_info` row cached by 1.1.2 still parses (`authorizer` defaults to `false`), and one that does not parse counts
  as no record (`store/image_info/load.rs`).
- Migrations of 1.0.3 and 1.1.2, by comparing the old schemas with each block: every column dropped without `IF EXISTS`
  is there.
- Authorizer cycles: a template's id contains its authorizer, so a cycle cannot be written.
- Lock order: tool-template locks sorted by id, then the exposure lock, then rows, in every path read.
- One answer to a request: the row is taken by one statement.

---

## Tests

Priority: 1 must, 2 should, 3 nice.

### Authorizers: the decision

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R1 | ACC with authorizer `"none"`: `info`, `agents list`, `accounts list` | Each `"unauthorized"`, no container started (`authorizers/authorize.rs:61,91`) | 1 |
| R2 | ACC with `"admin"`: `agents create`, `accounts create` | Served, no container started (`authorize.rs:61,90`) | 1 |
| R3 | ACC named to T-lazy `yes`, the tool down. `agents list` | Served; the tool's log has `deployed` with cause `authorizer` and nothing of the question; idle stop after `idle_seconds` (`authorize.rs:62-65,123`) | 1 |
| R4 | The same with `no`, then `no+message` | `"unauthorized"`, then `{"unauthorized_with_message":...}` with the exact text; nothing done (`serve/dispatch.rs` rule 3) | 1 |
| R5 | `yes` with a `message`; and `yes` with an unknown extra member | Served; the message shown nowhere, not in the command log (`authorize.rs:64,106`; `commands/record.rs:45-48`) | 2 |
| R6 | `garbage`, `500`, an empty body, `{"authorized":"yes"}`: four requests | Each `{"unauthorized_with_error":...}` holding "the authorizer gave no answer"; not served (`sdk/shared/containers/authorizer/mod.rs` rules 2-3; `authorize.rs:125`) | 1 |
| R7 | `crash` while asked; then the same request with `yes` | First: `unauthorized_with_error`, promptly and with no hang. Second: the tool deploys again and it is served | 1 |
| R8 | An auth tool that cannot start: exits before `/register`; then an image no provider has | `unauthorized_with_error` "the authorizer could not be started: ..." (`authorize.rs:123`). Naming such a tool was accepted (`authorizers/fit.rs:34-36`) | 1 |
| R9 | `hang`: send `agents create`, wait well past `idle_seconds`, then cancel the client | Waits all that time, the tool stays up (`authorize.rs:68-71`). After the cancel no agent exists, and the command log has `authorized:false` and "the caller left before the authorizer answered" (`commands/record.rs:42`) | 1 |
| R10 | As R9, but kill the client's connection instead of cancelling | The same; the tool then goes idle and stops | 1 |
| R11 | The auth tool's first start takes 15 s; send 10 requests at once meanwhile | One start only; all 10 answered after it (`containers/deploy/tool.rs`, rule 1) | 1 |
| R12 | Record the body the auth tool is given for: `agents message` with `justification`; `tools templates create` with `arguments`; a request with `relay` | `{"caller","path","request"}`, the body whole, `arguments`, `justification` and `relay` in it (`sdk/.../authorizer/request/request.rs`). `caller` is in creator form for an account, an agent and a tool | 1 |
| R13 | An agent whose template names an auth tool: its program puts one allowed and one refused request | Judged by the template's authorizer; both are `command` entries in the agent's own log, with the authorizer named (`authorize.rs:146-161`) | 1 |
| R14 | An auth tool whose template names a second auth tool: the first asks `agents get` while it decides | The second is started and asked; the first answers; no hang | 1 |
| R15 | The same, the first asking before it is ready (before `/register` answers) | Record what happens: served, or a prompt refusal. A hang is a bug | 2 |
| R16 | ADM whose account names an auth tool that says `no` | Everything is served and the tool is not started (`authorize.rs:140-141`) | 1 |
| R17 | Open `agents list --watch` as `yes`, then make the tool say `no`, then change an agent | The open list goes on and sends `changed`; a new request is refused (`skills/diverge-access`, rule 6) | 2 |
| R18 | A request over 64 MiB from an ACC whose authorizer hangs | Its own `error` at once: the authorizer is not asked, nothing is logged (`dispatch.rs` rule 7) | 2 |

### Authorizers: order of messages

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R19 | ACC1, one connection, agent X: message M1 (`slow:10`), M2 (`yes` at once) | The log has M1 before M2; M2 waits (`containers/arrivals.rs` rule 9) | 1 |
| R20 | Meanwhile ACC2 messages X | Delivered without waiting for M1 (rule 9) | 1 |
| R21 | M1 to X `slow:10`, M2 from the same sender to agent Y | Y's is not held (rule 4) | 1 |
| R22 | M1 slow then `no`; and M1 hangs and is cancelled; M2 behind it each time | M2 goes on at once when M1 is refused or leaves (rule 6) | 1 |

### Accounts and administrators

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R23 | ACC (`admin`) on its own connection, 20 times each: `accounts disconnect` itself; `accounts edit` its own description; edit its own `/authorizer` to a T tool; at last `accounts delete` itself | The answer arrives each time, then the connection closes (`serve/accounts/disconnect.rs:25-28`). **Bug 5** | 1 |
| R24 | Two connections as ACC, each with an open watch. ADM: `accounts disconnect` ACC | `{"disconnected":2}`, both close, and ACC can connect again at once. For an account with none open: `0` | 1 |
| R25 | `accounts create` of an identity that is there, and of an administrator's | `"exists"`, nothing changed (`serve/accounts/create.rs:26-31`) | 1 |
| R26 | `accounts edit` with a patch that adds an unknown member, removes `/authorizer`, or fails a `test` | The patch `error`; the account is unchanged and its connections stay open (`edit.rs:55-58`) | 2 |
| R27 | `accounts edit` to authorizers: a template that is not there; the T form for an I image; the I form for a T image; the image without `authorizer`; an agent's image | `authorizer_not_found`, then four `error`s in the sentences of `authorizers/fit.rs:61-79`; the account is unchanged | 1 |
| R28 | `accounts delete` of ADM; then take it out of `admins`, restart, and use it; then edit its authorizer | `"administrator"`. After the restart it is an account with `none`: everything `unauthorized` (`store/accounts/admins.rs:12-20`). Once edited it works | 1 |
| R29 | Put an existing ACC (with tags and a tool authorizer) in `admins`, restart, take it out, restart | Administrator and never asked; then its old authorizer and tags are in force again | 1 |

### Templates

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R30 | `tools templates create` with the extra member `provider`; `agents templates create` with `volume_mounts`, and with `tool` for `tools` | Record it. The skill says no other member is taken. **Bug 8** | 1 |
| R31 | The same template with its keys reordered, other image `references`, and `arguments` keys reordered | `{"exists":<same id>}` each time; the id is the SHA-256 of the canonical JSON (`store/hash`) | 1 |
| R32 | `agents templates create` with one tool id twice; with two ids that are not there; with an agent template's id in `tools` | `error` "is listed twice"; `tool_template_not_found` naming both; likewise for the third (`serve/agents/templates/create.rs:30-40`) | 1 |
| R33 | An agent template over a tool's image, then `agents create` from it | The template is `created`; the agent is the `image` error and nothing is made (`serve/agents/create.rs:43-48`) | 1 |
| R34 | An agent template that lists two tools, the second over: an agent's image; `expose` of `api` where the image has none; a `path` on an I image; `extra_memory` of 2^64-1; a path another tool has | `agents create` is an `error` naming that tool template. No agent and no first tool is left, the next index is unchanged, and the name is free (`create.rs:52-59`; `containers/deploy/made.rs` rules 1-3) | 1 |
| R35 | `tools templates create` with `expose`: a bad path, a provider that is not on record, two alike entries | `error` each, nothing made (`exposures/check.rs` rules 1-3) | 2 |
| R36 | `tools templates delete` while a tool is made of it; while an agent template lists it; while neither | `in_use`, `in_use`, `deleted` (`serve/tools/templates/delete.rs:28-33`). `agents templates delete` with an agent of it: `in_use` | 1 |
| R37 | Tag a template, delete it, create the same body as another account | `created`, the same id, the first creator and `created`, no tags (`store/agents_templates/create.rs:32-60`) | 2 |
| R38 | 20 parallel creates of one new template that names a T auth tool not made yet | One `created`, 19 `exists`; one tool, one row naming it | 2 |

### Agents and their tools

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R39 | Create 3 agents of a template, delete the third, create again; delete the template's agents and the template, revive it, create | Indexes 1, 2, 3, 4, then 5: never given again (`store/counters.rs`) | 1 |
| R40 | 20 parallel `agents create` with one name; then with no name | One `created`, 19 `in_use`; then 20 distinct indexes | 1 |
| R41 | A shared T-eager tool, agents A and B, 200 rounds: A detaches while B attaches, then swap. After each round wait `idle_seconds` + 5 | The tool is up whenever one of them has it. **Bug 7** | 2 |
| R42 | An I tool that asks `agents attach` for its own agent and waits for the answer before it is ready | No hang. **Bug 10**. Run it last: it may wedge that agent | 2 |
| R43 | `agents rename` to a taken name; to `null`; mid-turn; then message the old name | `in_use`; `renamed`; the turn is not disturbed; the old name is an `error` (`serve/agents/rename.rs:21-31`) | 1 |
| R44 | `agents attach` on a running agent: a good tool; one attached already; one the template lists; a template that is not there | `attached` with the agent told its list changed; `attached` and no second tool; `in_template`; `template_not_found` (`serve/agents/attach.rs:38-41`) | 1 |
| R45 | Attach, to a running agent, a tool that will not start: made for this, then again with a tool another agent has | `error`; the agent never saw it. The tool made for this is gone with its compartment, the other is kept (`attach.rs` rule 8) | 1 |
| R46 | The same tool attached to a stopped agent, then a message | `attached`; the message is an `error` naming the tool; detach it and the message is delivered | 1 |
| R47 | `agents detach` of `[X, Y]` while the agent has a 20 s call open in X | `{"active":{"templates":[X]}}`; Y is still had. After the call: `detached` (`serve/agents/detach.rs:37-45`) | 1 |
| R48 | As R47 with the open call made by another agent on the shared tool | `detached`: only this agent's calls count | 1 |
| R49 | Calls into X in a tight loop while X is detached; then detach `[given, attached]`, an empty list, and a tool it has not | Each call completes or fails plainly, none hangs (`detach.rs` rule 4). Then `in_template` naming only the given one with nothing taken; `error`; `detached` | 1 |
| R50 | Detach an I tool that wrote to its `instance` compartment, attach it again | The same tool, log and rows (`detach.rs` rule 5) | 1 |
| R51 | `agents delete` while active; while inactive with a 20 s call open in an owned tool, made through `agents connect`; idle with 3 owned tools | `active`; `active`; `deleted`, with owned tools, their databases and logs gone and shared tools kept (`serve/agents/delete.rs:75-103`) | 1 |
| R52 | `agents delete` while the agent is starting on a slow image; and while a message is on its way | Never a container left up with no record; the message is an `error`; its `watch` ends | 1 |
| R53 | Kill -9 the civilization 0-200 ms after `agents delete` is sent, 30 times; restart each time | The agent is whole or gone. No log without an owner, no row left in `postgres_compartments_dropping`, no stray database (`integrity/mod.rs`; `serve/run.rs:97`) | 1 |
| R54 | `tools delete`: had by an agent; named by an account; by nothing, with a `terminal` open in it | `in_use` listing `agents`; `in_use` listing `accounts`; `deleted`, and the terminal ends (`serve/tools/delete.rs:25-37`) | 1 |

### Authorizers and deletion

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R55 | Agent A owns I auth tool K; tool template P names K; P's tool is only A's (attached). `agents delete` A | `deleted`, with K, P and P's tools (`authorizers/going.rs:22-31`) | 1 |
| R56 | As R55, each time with one of: P's T tool also had by agent B; P listed by an agent template; P with no tool made; an account naming K | `in_use` naming exactly what stays; nothing deleted at all (rule 3, `alone`) | 1 |
| R57 | An account names T-eager; then edit it to `"admin"` | The tool starts at the naming and is made with no agent having it; it stops after `idle_seconds`, stays on record, and can then be deleted (`authorizers/settle.rs`) | 1 |
| R58 | Race `accounts create` naming K against the `tools delete` of K, 50 rounds | Each round: named and `in_use`, or deleted and `authorizer_not_found`; never an account whose tool is gone (`authorizers/name.rs` rules 1-2) | 2 |

### Postgres compartments

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R59 | A compartment already made: the probe opens connections as 20 new role names at once, 10 rounds | All succeed. **Bug 6** shows as SQLSTATE `08004`. Then 20 at once as one new role: all succeed (`skills/diverge-storage`, Roles) | 1 |
| R60 | `compartments connect` to an image compartment, run `SELECT 1`, then end it by: Terminate; `Close`; killing the client. After each: `postgres list`, the item's `connections`, and, with no template left, `delete` | The row is gone, `0`, `deleted`. **Bug 2** | 1 |
| R61 | Bug 1's loop, 300 rounds, then `info` and `pg_locks` | Every step ends within its bound; no advisory lock held at rest. **Bug 1** | 1 |
| R62 | An agent, an I tool and a T tool each connect on ports 81, 82, 83 and print `current_database()` | Three each, but the T tool on 81: SQLSTATE `3D000`. Names equal the SDK's `role_name` (`database/scope.rs:16-26`) | 1 |
| R63 | Two agents of one template: tables written through each scope | `instance` separate, `template` shared; a second template over the same image shares only `image` | 1 |
| R64 | Users: none, `Admin`, `a-b`, 37 bytes, `diverge`, `reader` | The first four `28000`; the last two connect and can read nothing until granted (`database/connect/run.rs:52-81`) | 1 |
| R65 | As `reader`: `SELECT` before and after a `GRANT` to its real name; `CREATE TABLE`; `CREATE ROLE`; `\c` to another compartment and to `diverge` | Refused, works, refused, refused, refused | 1 |
| R66 | 20 connections at once to a compartment never made; then `create` of it | All connect, one database; `exists` (`database/scopes.rs:123-152`) | 1 |
| R67 | `compartments create` for an agent, tool, template and image that are not there; `delete` of an `instance` and a `template` one; of an image a template uses; with a container connected | `not_found` four times; `not_deletable` three times; `in_use` | 1 |
| R68 | Kill the civilization between a delete's commit and the drop (hold the database busy with a superuser session to widen the window); restart; make the same image compartment again | Dropped at the start; the new one is empty, never the old data | 1 |
| R69 | 11c: agent template over a tool image, `compartments create` of the image, tool template over it, delete the agent template, `compartments delete` | `not_deletable`, since a tool template uses the image. **Bug 11c** | 3 |

### Migrations and starts

Make each old database with the old release's own binary, holding: accounts with roles, administrators with tags,
agents, tools, templates, providers, remote records, compartments with data in every scope, and identities. Work on a copy.

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R70 | A local 1.0.3 root, then start 1.1.3 on it, untouched | Record it. **Bug 4** says it starts empty and says nothing | 1 |
| R71 | 1.0.4-1.0.7 and 1.0.9 databases (`remote` mode, or the cluster folder moved) | It starts. **Bugs 3 and 9** say the start fails | 2 |
| R72 | A 1.0.3 database reached the same way | Starts. Accounts kept with `"admin"`; templates, agents, tools and logs gone; image compartments and their data kept; `providers add` works (sql 10-80, 845-909) | 1 |
| R73 | A 1.1.2 local root | The same, with the providers and remote records kept and administrators' tags carried to their accounts (sql 193-207). An account 1.1.2 made has `"admin"`, a former administrator `"none"`. Agent, tool and template databases are dropped, checked in `pg_database` | 1 |
| R74 | After R73: create a template over an image 1.1.2 had cached; create the same tool template 1.1.2 had; `providers`, `accounts` and `civilizations` `list` | No "did not parse" error; `created`, index 1; every `creator` reads | 1 |
| R75 | Start R72 and R73 again twice, with a dump of the schema and row counts between | No difference | 1 |
| R76 | R73's start killed -9 at 50, 100, 200, 400 and 800 ms, on a fresh copy each time, then started again | The end state of R73 every time: the schema is one transaction (`store/store.rs:67-69`); the drops resume | 1 |
| R77 | Kill -9 with an agent mid-turn, a tool in a call and an authorizer hanging; restart | Each log is closed: `call_interrupted`, `inactive`, `undeployed` with `civilization_died`; no index twice (`integrity/mod.rs`). Eager agents and tools, a named one included, come back (`containers/eager/boot.rs`) | 1 |

### Requests, events, watches, identities

| id | Do | Expect (rule) | P |
|---|---|---|---|
| R78 | `requests create` to one account, an agent and a tool; 10 answer at once | One `responded`; the others `not_found`; the creator gets that one; every list says `removed` (`serve/requests/respond.rs:33-37`) | 1 |
| R79 | `to` of `{"only":{}}`, of a name that is not there, and of a tag only an agent has, put in `account_tags` | `no_recipient` three times (`serve/requests/create.rs:105-117`) | 1 |
| R80 | Create, then end the creator by: cancel; connection killed; `agents delete` of a creator agent; civilization restart | Off every list, the row gone, `respond` is `not_found` | 1 |
| R81 | `respondable:false`, then `respond`; `respond` by a party it is not made of | `not_respondable` and it stands; `not_found`, not saying why | 2 |
| R82 | `requests list --watch` as ACC while a tag the request addresses is put on it and taken off | `added`, then `removed` (`serve/requests/eligible.rs`) | 2 |
| R83 | `agents list --watch` with `count:2` over 3 agents, then delete the first | `removed` it and `added` the third, in one reading (`serve/stream/listing.rs`). With no agents: `listed` alone | 1 |
| R84 | A filter with a tag; put the tag on and off an agent; and 500 tag changes against a client that reads slowly | `added`, `removed`; the end state is right and no watch dies (the `Lagged` branch) | 2 |
| R85 | `tools list --watch`, rename the owner of an I tool | Record `changed`, or `removed` and `added`. **Bug 11a** | 3 |
| R86 | `events list --watch` with `count:1` over 3 edges; raise one outside the window; delete an agent that is an end of a sent and of an unsent edge | 1 `added`, `listed`; `added` for the raised one; `removed` for sent edges only (`serve/events/list.rs:45-59`) | 1 |
| R87 | The command log of ACC after `tools templates create`, `tools exec` with `env`, `tools api` with a cookie | `arguments`, `env` values and header values replaced, names kept (`commands/redact.rs:12-19`), though the auth tool saw them | 1 |
| R88 | `identities delete` of: the civilization's own; one a remote record names; one on the host only; one in Postgres with tags; an unknown one | `own`, `in_use`, `filesystem`, `deleted` with its tags, `not_found` (`serve/identities/delete.rs:24-29`) | 1 |
| R89 | Two `identities login` of one identity at once; cancel the first and try again | `held` for the second; then it may go on (`serve/identities/login.rs:21-38`) | 2 |
| R90 | Two `identities tag` at once, `a` and `b`, on an untagged host identity, 50 rounds | Both tags every time. **Bug 11b** | 3 |

### Suggested order

1. R70-R77 first, on copies: they decide whether there is anything to test on.
2. R60 and R61 next. If bug 1 is real it can make every later test look broken, so check `pg_locks` whenever something hangs.
3. The rest by priority. R42 last.

### Not read

The provider's and the proxy's side of the authorizer channel, the CLI's handling of an answer that never comes (R23),
and whether the CLI ends `compartments connect` by `Close` or by Terminate, which decides how often bug 2 shows in ordinary use.
