---
name: diverge-civilizations
description: Connecting a Diverge civilization to providers and to other civilizations. Covers provider records (`diverge run providers add|get|list|edit|delete|enable|disable|tag|untag`, incoming vs outgoing direction, ips and address, the pool of connections the civilization keeps to each, what an edit and a disable do to its connections and to the runs on them, status, capabilities and capacity), remote civilization records (`diverge run civilizations add|get|list|edit|delete|tag|untag`, the required `address` a civilization is dialled at, the id as the hash of the two identities, `connections`), how one civilization reaches another (it dials the record's address itself and keeps a pool of connections open there, which every use shares; the other civilization must be reachable there and must have this civilization's identity as an account), what a delete and an address edit do, the `relay` member every request may carry to have another civilization serve it. Load it when a provider shows `disconnected`, when adding or changing a provider, when making two civilizations talk, or when a request should run on another civilization.
---

# Diverge civilizations: providers, remote civilizations, relay

A **provider** is where containers run and images are kept; a civilization works with the providers it has records
of. A provider carries nothing between civilizations. A civilization reaches another civilization by **dialling it**, at the
address its **remote civilization record** names (one account of ours on another civilization). With such a record a
civilization may serve any request **on** the remote (`relay`), and look for images there.

All commands are `diverge run <family> <request> '<JSON body>'`, one compact JSON line per answer. Run
`<command> request-schema` / `response-schema` for exact shapes. An identity is always
`{"issuer":"…","subject":"…"}`. Grants named below are explained in `diverge-access`.

**What has never been run live:** everything civilization-to-civilization. One civilization dialling another and `relay`
are described from the source only. Provider records with an outgoing provider are live-proven. Expect to debug the two-civilization flow; see
"Not verified" at the end.

## 1. Provider records (`diverge run providers …`)

One record per provider identity. The record says which end dials and whether the civilization works with the
provider (`enabled`). A provider runs this civilization's containers, keeps its images, and
exposes its tools. Another civilization is never reached through a provider.

### Add

```bash
# Outgoing: the civilization dials the provider. Dialled at once when enabled.
diverge run providers add '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.provider"},
  "direction":"outgoing","address":"127.0.0.1:14979",
  "description":"local podman provider","tags":["local"]}'

# Incoming: the provider dials the civilization; admitted only from these source IPs (absent = any, [] = none).
diverge run providers add '{"identity":{"issuer":"https://issuer.example","subject":"edge-provider"},
  "direction":"incoming","ips":[{"type":"cidr","cidr":"10.0.0.0/24"},{"type":"ip","ip":"203.0.113.7"}]}'
# -> "added" | "exists" | "forbidden" | {"error":…}
```

Members: `identity` (required), `direction` with its own members beside it (`address` for `outgoing`: a
`host:port` dialled as `ws://host:port/`, or a full URL; `ips` for `incoming`), `enabled`
(default `true`), `description` (your own note about the provider; the provider never sees it), `tags`.
Grant: `{"providers":["add"]}`.

Rules:

- Exactly one direction per provider. An incoming provider is never dialled; an outgoing provider that
  dials in is refused. An IP is never a dial target, and an address is never an IP filter.
- Every connection is encrypted after its handshake, with keys only its two ends hold.
- The mutual handshake establishes the provider's identity; an outgoing dial is refused unless the
  identity that answers is the record's.
- The other side must agree: the provider's `incoming` setting must list this civilization's identity (and,
  for an incoming provider, its `outgoing` must dial this civilization), and each must have its own `identity` set, signed in
  under its root. The two need not be at the same issuer. See `diverge-config`.
- The civilization keeps a **pool of connections** to each enabled provider, and puts each thing it asks of
  the provider on one drawn at random, the likelier the more room it has. To an outgoing provider it opens
  them itself: never
  fewer than its `connections min` nor more than its `connections max` (settings of the civilization,
  `diverge-config`), with the unused ones it has no need of closed. An incoming provider opens its own,
  as many as it will (Diverge's own provider opens one), and the civilization uses every one and opens none.
  All of them are the one provider.
- **A container's run is on one of those connections for its whole life.** If that connection is lost
  the run ends (`undeployed` with `provider_lost`), whether or not other connections to the provider are
  open, and nothing on another connection is touched. The container is started again as after any
  unexpected end: on its next use, or at once where it is eager or held.

### Read: status, capabilities, capacity

```bash
diverge run providers list                      # {"added":{…}} per provider, then "listed"
diverge run providers list '{"connected":true,"enabled":true}'
diverge run providers get '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.provider"}}'   # {"found":{…}}
diverge run providers list --jq '.added? | {subject: .identity.subject, status: .status.type, enabled}'
```

A provider item: `identity`, `direction` (+ `address` or `ips`), `enabled`, `description`, `tags`,
`created`, `creator`, `status`, `capacity`.

- `status.type` is `disconnected`, `connected` (with `info`), or `different_version` (with `info`). It
  is the provider's, whatever the number of connections: `connected` is at least one connection the
  civilization uses, `disconnected` is none.
- A `disconnected` provider carries `status.reason` where the civilization knows one: why its last dial made no
  connection, or that its last connection ended. It is absent for a disabled provider, and for one no
  connection was yet made or tried with. Read it first. The civilization dials an outgoing provider again five
  seconds after a dial that failed, for as long as the record is enabled, so a `reason` that keeps saying
  the same thing is a problem to fix on the provider's side or the network, not something a restart of
  the civilization cures.
  `info` is what the provider answered: `version` and `capabilities`. A provider counts as `connected`
  only once that answer is cached. **`different_version`** means one connection is held open, no other
  is opened, and the provider is used for nothing (no container and no image) until civilization and
  provider are the same version.
- `capabilities` says which optional parts the provider serves: `containers` (an object, there when it
  runs containers: `platforms`, the platforms it runs, such as `["linux/amd64"]`, and `memory_usage` and
  `disk_usage`, each `true` when it says how much of that a running container is using), `images` (an object:
  `store`, `true` when it keeps a Store; and `registries`, the registries it pulls
  from), and `expose`
  (`true` when the provider serves frontends and APIs to the public). A member
  absent is the capability absent. The civilization asks a provider nothing its capabilities exclude.
- `capacity` is the provider's latest answer, polled every ten seconds (fixed; not configurable):
  `images_disk`, `container_memory`, `container_disk`, in bytes. `container_disk` is the room
  containers' `disk` is reserved from. Absent unless
  `connected`.
- List filter members: `identities`, `connected`, `enabled`, plus `count`. `providers list --watch` keeps
  the list open: a status or capacity change arrives as `{"changed":{…}}`.

If a record stays `disconnected`: the provider is down or unreachable at `address`; the civilization's identity
is not in the provider's `incoming`; the civilization or the provider has no `identity` set, or it is not signed in; or the record is disabled.
The civilization keeps redialling an enabled outgoing provider, so fix the cause and list again.

### Change

```bash
# Edit: every member given replaces the record's; absent members stay.
diverge run providers edit '{"identity":{"issuer":"…","subject":"ronald.provider"},"description":"main provider"}'
# An incoming provider's source IPs: a value replaces them, null admits any IP.
diverge run providers edit '{"identity":{"issuer":"…","subject":"edge-provider"},"ips":[{"type":"cidr","cidr":"10.0.1.0/24"}]}'
# -> "edited" | "not_found" | "forbidden" | {"error":…}

diverge run providers disable '{"identity":{"issuer":"…","subject":"ronald.provider"}}'   # -> "done" | "not_found" | "forbidden"
diverge run providers enable  '{"identity":{"issuer":"…","subject":"ronald.provider"}}'   # -> "done"
diverge run providers tag     '{"identity":{"issuer":"…","subject":"ronald.provider"},"tags":["gpu"]}'   # -> "tagged"
diverge run providers untag   '{"identity":{"issuer":"…","subject":"ronald.provider"},"tags":["gpu"]}'   # -> "untagged"
diverge run providers delete  '{"identity":{"issuer":"…","subject":"ronald.provider"}}'
# -> "deleted" | "not_found" | "enabled" | "in_use" | "forbidden" | {"error":…}
```

What `edit` takes: `identity` (names the record), `ips`, `description`. Nothing else: a body naming any
other member, `direction` and `address` included, fails to parse.

- **`ips`**: absent = leave as is, `null` = clear (any IP), a value = set. **`description`**: absent = leave,
  a value = set.
- **Fixed for the record's life:** the identity, the direction (incoming or outgoing) and an outgoing
  record's `address`. A provider reached another way is a `disable`, a `delete` and an `add`.
- **`ips` belongs to an incoming record.** `ips` (a value or `null`) on an outgoing record is refused with
  an `error`, and nothing changes.
- **An edit closes none of the provider's connections**, and no container stops, with one exception:
  each connection whose source IP the new `ips` no longer admit is closed.

Pitfalls, all of which stop running work:

- **`edit` whose new `ips` no longer admit a connection's source address closes that connection**, and
  only it. Every agent and tool container whose run is on it ends (its log's `undeployed` carries
  `reason: "provider_edited"`); the runs on the provider's other connections go on. The provider is
  admitted again when it dials from an admitted IP. No other edit closes a connection.
- **`disable` closes every connection to the provider and takes down every run on it**
  (`reason: "provider_disabled"`), stops the dials and refuses a dial in. `enable` dials or admits it
  again; containers start again on their next use.
- **`delete` stops nothing and so refuses to**: it answers `enabled` unless the record is disabled first,
  and `in_use` while a tool template's `expose` names the provider: delete the template first.
- `enabled` is changed only by `enable` / `disable`, and tags only by `tag` / `untag`, never by `edit`.
- Grants: `get`, `list`, `edit`, `enable`, `disable`, `delete` over providers, and the tagging shape; a
  providers grant's `within` is `"any"`, the providers named by identity, or a tags test over the record's
  tags.

## 2. Remote civilization records (`diverge run civilizations …`)

A record says: *that* civilization (`civilization`, the identity it answers as), reached as *this* account of ours
(`identity`, one of this civilization's signed-in identities, from any issuer), dialled at *this* `address`. It is
known by its **CivilizationId**: a base62 string of 1 to 11 characters that is the hash of `civilization` and
`identity`, and of nothing else. There are no names.

```bash
diverge run civilizations add '{"civilization":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-b"},
  "identity":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-a"},
  "address":"10.0.0.5:14980",
  "description":"civilization B","tags":["peer"]}'
# -> {"added":"3kTq9ZbW1xY"} | {"exists":"3kTq9ZbW1xY"} | "forbidden" | {"error":…}

# Capture the ID either way:
ID_B="$(diverge run civilizations add --jq '.added // .exists' '{…}' | tr -d '"')"

diverge run civilizations get    '{"id":"3kTq9ZbW1xY"}'      # {"found":{id, description, civilization, identity, address, tags, created, creator, connections}}
diverge run civilizations list                                 # {"added":{…}} …, "listed"; --watch supported
diverge run civilizations list '{"connected":true,"issuers":["https://identity.diverge.network"]}'
diverge run civilizations edit   '{"id":"3kTq9ZbW1xY","description":"civilization B (staging)"}'   # "edited" | "not_found" | "forbidden"
diverge run civilizations edit   '{"id":"3kTq9ZbW1xY","address":"wss://b.example.com/"}'     # where the next connection is dialled
diverge run civilizations tag    '{"id":"3kTq9ZbW1xY","tags":["staging"]}'                    # "tagged"
diverge run civilizations untag  '{"id":"3kTq9ZbW1xY","tags":["staging"]}'                    # "untagged"
diverge run civilizations delete '{"id":"3kTq9ZbW1xY"}'       # "deleted" | "not_found" | "in_use" | "forbidden"
```

`add` takes `civilization`, `identity` and `address` (all required), and `description` and `tags` (optional).
`edit` takes `id`, and `description`, `address` or both; any other member fails to parse.

The record:

- **The ID is the target.** It is the hash of the remote's identity and ours, so neither ever changes. The
  description, the address and the tags do. To reach another civilization, or the same one as another account:
  add another record, which has another ID.
- **The address is no part of the ID.** A record keeps its ID wherever its civilization is dialled. A record
  deleted and added again for the same two identities has the same ID.
- Adding the same `civilization` + `identity` again answers `exists` with the same ID and changes nothing: the
  record keeps the address it had. Change an address with `edit`.
- Several records may name the same remote: each is another account of ours there. One remote as one
  account is one record.
- `identity` and `civilization` may be from different issuers. `identity` must be one this civilization is
  signed in with (`diverge run identities list`) for the record to work; `add` does not check it. While the record is there the
  identity cannot be deleted, and is listed as `"missing"` if this civilization does not have it.
- **`address`** is a `host:port`, dialled as `ws://host:port/`, or a URL with its own scheme (such as
  `wss://…`), dialled as written. It is the other civilization's host and the port that civilization accepts
  connections on (`14980` unless that civilization was given another). It is not checked when it is given, and
  is dialled from the moment the record has it: a wrong address is a record whose `connections` stays
  `0`, and the error of whatever uses it.
- **`connections`** is how many connections this civilization has open to the remote now: those it keeps,
  whether or not anything uses them. It is `0` while the remote is not reached. It does not count uses:
  any number of them share one connection. The list filter's `connected` is `true` for a count above
  zero and `false` for zero, so it says that the remote is reached, not that anything is using it.
- Grants: `{"civilizations":["add"]}`; `get`, `list`, `edit`, `delete`, `relay` over civilizations. `relay` is the one
  grant to **use** a remote civilization: relaying a request, and asking it for images
  (`within` filter members `ids`, `issuers`, `creators`, `connected`, tags, created range); tagging shape.

### How this civilization reaches the remote

- **It dials the address itself.** No provider is asked, and none carries the connection. The two civilizations
  need no provider in common.
- **The handshake presents the record's `identity` and admits only the record's `civilization`.** Whatever else
  answers at the address is refused: an address says where to dial, never who is there. The connection is
  encrypted after the handshake, with keys only the two civilizations hold.
- **It keeps a pool of connections open to the remote**, whether or not anything uses them. It dials
  from the moment the record has an address and at every start of its own, and again five seconds after
  a dial that failed, for as long as the record stands. It keeps never fewer than its `connections min`
  nor more than its `connections max` (settings of the civilization, `diverge-config`), with one unused
  connection ready whenever it can; an unused one beyond that is closed after fifteen seconds.
- **Every use shares those connections.** A use is put on a connection drawn at random, the likelier the
  more room it has, beside whatever else that connection carries, and ends without closing it:

  | Use | It lasts |
  |---|---|
  | a relayed request | for that request |
  | an image looked for on the remote (`images read`, a push or a run that searches for an image) | while the remote is asked and taken from |

  While this civilization has no connection to the remote, and for fifteen seconds after the first one is made,
  each use gets a connection of its own, up to `connections max`.
- **A connection that is lost ends every use that was on it**, each as on a dropped connection, and
  nothing that was on another.
- **A use made while the remote is not reached** has a connection dialled for it and waits for that
  dial. In the five seconds after a dial that failed, or a connection that ended as soon as it was made,
  nothing is dialled, and the use is answered at once with why.
- **Nothing is timed.** A dial waits for as long as the network takes to answer or refuse. A connection
  whose other end vanished without closing it is ended by the transport's own keepalive, and what was open
  on it ends as on a dropped connection.
- **`edit` of the address** changes where the **next** connection is dialled. The connections dialled at
  the address before are used only where there is no other, and each is closed once nothing is open on
  it: what is open on one goes on to its own end. They count toward `connections max` meanwhile: where
  that leaves no room for a connection at the new address, they are closed at once, and what was on
  them ends as on a dropped connection.
- **`delete` closes every connection open to the remote**, and what was running on them ends as on a
  dropped connection.

### What civilization B needs before A can reach it

1. **B is reachable at the address in A's record.** A opens every connection, so A must be able to reach B's
   host and the port B's civilization accepts connections on. Nothing gets a connection through a NAT or a
   firewall: a civilization that cannot be dialled is not reached. Only the civilization that is reached needs to be
   dialled; B needs no record of A and never dials A for A's uses.
2. **The civilization that answers there is the record's `civilization`**: B's own identity (`diverge civilization identity
   get` on B's root), signed in on B's host.
3. The identity A presents (the record's `identity`) is an **account on B**, with roles
   for exactly what A should be able to do on B. One of B's administrators (B's `admins` setting) is
   allowed everything on B.
4. A's host holds the `identity` signed in. B keeps no list of trusted issuers: its account (item 3) is what
   admits that identity.

On B, A is an ordinary client connected as that account. Any number of connections are open as one account
at once: none is refused for another. A keeps its connections to B open whether or not it uses them, so
the account shows `connected` on B for as long as A reaches it. `accounts disconnect` of that account on B
closes them all, A's among them, and everything of A's that was on them ends; A then dials again by
itself.

## 3. `relay`: serving a request on another civilization

Every request body may carry `relay`, an array of CivilizationIds. Absent or empty, the civilization dialled serves
the request itself.

```bash
diverge run agents list  '{"relay":["3kTq9ZbW1xY"]}'                        # B's agents, as our account on B
diverge run info         '{"relay":["3kTq9ZbW1xY"]}'                        # B's version: the cheapest reachability test
diverge run agents message '{"agent":{"name":"echo"},"type":"chat","content":[{"type":"text","text":"hi"}],"relay":["3kTq9ZbW1xY"]}'
diverge run agents list  '{"relay":["3kTq9ZbW1xY","7Qm2"]}'                 # two hops: A -> B -> C; "7Qm2" is B's record of C
```

How it is served:

1. The civilization that reads a request with `relay` does not serve it. It takes the **first ID** off, finds
   *its own* record of that ID, and checks one thing: the caller holds `relay` over that record
   (`{"civilizations":{"actions":["relay"],"within":"any"}}`).
2. It picks one of the connections it keeps to that remote, each made **as the account the record
   names**, and puts the request there with the first ID removed, beside whatever else that connection
   carries. Nothing of you goes with it.
3. **In the order you sent them.** The requests it reads off your connection for one remote are put there
   in the order it read them, so messages you send an agent through a relay reach it in the order you
   sent them, however many civilizations are between.
4. The remote judges what is left: the next ID, if any, as that account's `relay` over *its* record; and
   finally the request itself, **by that account's roles on the remote**. The remote sees a request from
   that account, and nothing of whom it was relayed for.
5. The relaying civilization is a pure conduit: every answer, channel and stream comes back unchanged, so
   streams, `--watch`, uploads, downloads, exec, terminals and MCP connects all work through a relay.
6. The relay ends with the request: when the remote finishes it, when you cancel it, or when your own
   connection goes. The connection between the two civilizations stays open. A request held open (`--watch`, a
   terminal) is on that connection for as long, and ends with `{"error":…}` if the connection is lost.

Consequences:

- **Your identity on the remote is the record's `identity`, not you.** Things created through a relay have
  that account as their creator there. Being an administrator on A means nothing on B.
- A refusal looks like the request's own answer: `"forbidden"` (no `relay` grant here, or the remote
  account lacks the grant for the request) or `{"error":…}` (no record of that ID, the record has no address,
  the remote could not be dialled there, the handshake did not complete, or the connection was lost
  mid-request). The same `forbidden` can
  come from either civilization; check the local `relay` grant first, then the remote account's roles.
- IDs are per civilization: the second ID of a two-hop relay is a record held by the *first* remote. List them
  with `diverge run civilizations list '{"relay":["<first id>"]}'`.
- An ID finds nothing once its record is deleted. Adding a record for the same two identities again gives
  the same ID.
- A relay to an address that never answers waits for the network to give up; bound it with `--timeout`.

## 4. Worked example: A records B and relays to it

Civilization A is the CLI's default civilization; civilization B is `--civilization b`, a civilization the CLI was given with `diverge cli civilizations add`. B's civilization accepts
connections at `127.0.0.1:14982`, which A's host can reach. A's civilization presents `ronald.civilization-a`; B's presents `ronald.civilization-b`. You are an
administrator on both. B has an agent named `keeper`.

```bash
ISS=https://identity.diverge.network

# --- On B: a role and an account for the identity A will present (or name it in B's `admins` for full access).
diverge run --civilization b roles create '{"name":"peer","description":"civilization A on this civilization","grants":[
  {"agents":{"actions":["get","list","logs","message"],"within":"any"}},
  {"agents_templates":{"actions":["get","list"],"within":"any"}},
  {"tools":{"actions":["get","list","logs"],"within":"any"}},
  {"tools_templates":{"actions":["get","list"],"within":"any"}},
  {"events":["list"]},
  {"providers":{"actions":["read"],"within":"any"}}]}'
diverge run --civilization b accounts create '{"identity":{"issuer":"'$ISS'","subject":"ronald.civilization-a"},"roles":["peer"]}'

# --- On A: record B, reached as ronald.civilization-a, dialled at B's address.
ID_B="$(diverge run civilizations add --jq '.added // .exists' \
  '{"civilization":{"issuer":"'$ISS'","subject":"ronald.civilization-b"},"identity":{"issuer":"'$ISS'","subject":"ronald.civilization-a"},"address":"127.0.0.1:14982","description":"civilization B"}' | tr -d '"')"

# --- Relay: A forwards, B serves as ronald.civilization-a's account.
diverge run info        '{"relay":["'$ID_B'"]}'       # {"info":{"version":"…"}}
diverge run agents list '{"relay":["'$ID_B'"]}'       # B's agents (or just "listed"); not "forbidden"
diverge run civilizations get '{"id":"'$ID_B'"}' --jq '.found.connections'  # 1 or more: the connections A keeps open to B, used or not

# --- Message B's agent "keeper" through the relay, and read its answer in B's log of it.
diverge run agents message '{"agent":{"name":"keeper"},"type":"chat","content":[{"type":"text","text":"remember that the launch is on Friday"}],"relay":["'$ID_B'"]}'   # "delivered"
diverge run logs '{"of":{"type":"agent","name":"keeper"},"last":20,"relay":["'$ID_B'"]}'
diverge run tools list '{"arguments":false,"relay":["'$ID_B'"]}'      # B's tools, as ronald.civilization-a's account sees them
```

On B, the message's sender is ronald.civilization-a's account, and the role `peer` decides what that
account may do there. Messages and log reads are covered in `diverge-agents` and `diverge-logs`.

## Troubleshooting

| Symptom | Likely cause |
|---|---|
| Provider record stays `disconnected` | Provider down or wrong `address`; civilization not in the provider's `incoming`; the civilization or the provider has no `identity` set, or it is not signed in; record disabled. |
| Provider is `different_version` | Civilization and provider builds differ; the provider is held but unused. Reinstall so both match. |
| Containers died after a provider edit | The edit set `ips` that no longer admit the source address of a connection the incoming provider dialled in on: each such connection was closed, and the runs on it ended (`undeployed` with `provider_edited`). Runs on connections still admitted went on, and no other edit closes one. They start again on next use, while the provider is connected. |
| `providers edit` answers a parse error | The body names a member `edit` does not take, such as `direction`, `address`, `enabled` or `tags`. It takes only `identity`, `ips` and `description`. |
| `civilizations add` answers a parse error | The body has no `address`, or lacks `civilization` or `identity`. All three are required. |
| `civilizations edit` answers a parse error | The body names a member `edit` does not take. It takes only `id`, `description` and `address`. |
| Relayed request answers `{"error":…}` | No record of that ID; the record's address is empty or wrong, or nothing answers there (B down, or not reachable from A's host); the civilization that answers there is not the record's `civilization`; B has no **account** for the identity presented and it is not one of B's administrators; the identity is not signed in on A's host. The error says which: no address, could not be dialled, or the handshake did not complete. |
| Relayed request answers `"forbidden"` | Caller lacks `relay` over the record on A, or the account on B lacks the grant for the request itself. |
| A relayed request does not answer | Nothing answers at the address and nothing refuses the connection (a firewall that drops it, for example). The civilization sets no deadline on a dial and waits until the network gives up: end the command, or run it with `--timeout`, and fix the address or the network. |
| `civilizations get` shows `connections` at `0` | The remote is not reached: this civilization keeps connections open to it whenever it can. Nothing answers at the record's address, or the address is empty; the civilization that answers there is not the record's `civilization`; it has no account for the record's `identity`; or that identity is not signed in on this host. This civilization dials again five seconds after each attempt that fails. A relayed `info` answers `{"error":…}` with why. |
| Relayed requests to a remote ended at once | They were on one connection, and it was lost: a lost connection ends everything that was on it. Or the record was deleted: a delete closes every connection open to the remote. Or the account was disconnected, edited or deleted on the remote, which closes them all. This civilization dials the remote again by itself, and the remote admits and judges each new use as the account then stands. |

## Not verified

- **Civilization-to-civilization has never been run live**: one civilization dialling another, and `relay` (single or multi-hop).
  Everything in sections 2 to 4 is from the SDK, the civilization source and the CLI schemas. Expect debugging.
- Incoming-direction providers have not been run live either.
- The pool of connections to a provider and to a remote civilization has not been run live: how many are kept,
  which one a use is put on, what a lost connection ends, and what an address edit does to the connections
  open are from the civilization source.
- What `providers edit` does to a live connection is from the SDK's request types and the civilization source;
  no edit has been run against a connected provider.
- Provider records with an outgoing provider have been run live. The record, status, capabilities and
  capacity shapes above are from the SDK's types.
- The example ID `3kTq9ZbW1xY` and the example addresses are illustrative.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
