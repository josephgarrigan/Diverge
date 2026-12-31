---
name: diverge-config
description: Configuring and operating a Diverge installation. Load it to choose the config root (`--config`, `DIVERGE_CONFIG`, `~/.diverge`); to read or change any setting of the civilization (`diverge civilization port|idle_seconds|admins|identity|filesystem_identities|postgres|connections …`), the provider (`diverge provider port|identity|incoming|outgoing|podman|containers|images|expose …`), the viewer (`diverge viewer port|redial|civilizations|default …`) or the CLI itself (`diverge cli civilizations …`, `diverge cli default …`); to move or wipe the provider's podman data or the image Store; to sign an identity in, list or remove one (`diverge identities login`; the accounts at Diverge's own issuer, `diverge identity.diverge.network …`; `diverge run identities …` in the civilization's database); to start or stop the civilization, the provider or the viewer; or to work out what must be restarted after a change and why a connection or handshake is refused.
---

# Diverge: settings, identities, start and stop

Everything a Diverge program is told is a **setting**, and every setting is read and changed with a `diverge`
command. This skill covers every command that is not a request to a civilization's records — the settings of the
civilization, the provider, the viewer and the CLI, the identities signed in on this host, and starting and stopping
the servers — plus `diverge run identities`, the identities a civilization keeps in its database.

If you have not loaded the `diverge` skill in this task, load it first.

## The one rule

**Work through `diverge` commands only. Never open, list, read, search, copy or edit anything inside the config
root.** It holds the signed-in identities and their private keys, which are secrets. Everything you need to
read has a `get`; everything you need to change has a `set`, `add`, `delete`, `enable` or `disable`. If a
command cannot do what you need, say so to the user. Do not go around it.

## The config root

Every Diverge program on a host is told which **config root** to use. All of them choose it the same way:

| Order | The root is |
|---|---|
| 1 | the directory given as `--config <dir>` |
| 2 | else the directory named by the `DIVERGE_CONFIG` environment variable |
| 3 | else `~/.diverge` |

- `--config` is written before the command: `diverge --config <dir> civilization port get`.
- The root is created if it does not exist. A mistyped `--config` path silently gives a fresh installation with
  every setting at its default.
- A server started by the CLI runs on the root the CLI was given.
- One civilization and one provider per root. A second civilization on the same host is a second root, with its own
  settings and its own signed-in identities.
- Identities are per root: a program uses only the identities signed in under its own root. A civilization has more,
  in its database (`diverge run identities`).
- That is all there is to know about the root. What is inside it is not yours to look at.

## Ports

| Port | Who | Setting |
|---|---|---|
| 14979 | provider (all interfaces) | `diverge provider port` |
| 14980 | civilization (all interfaces) | `diverge civilization port` — and the address each CLI civilization entry and each viewer civilization entry dial |
| 14981 | viewer (this host only) | `diverge viewer port` |

## How settings work

Each setting is a command of its own under its program: `diverge civilization …`, `diverge provider …`,
`diverge viewer …`, `diverge cli …`. Every setting, with its default and meaning, is in
[references/settings.md](references/settings.md). What they share:

- **`get` reads, `set` writes.** A list has `get`, `add` and `delete`; `delete` takes the `index` that `get`
  prints, and the items after it move down one. Delete from the highest index down when deleting several.
- **A `get` prints the value in effect**, which is the default when the setting was never set. A number or a
  path is printed bare; an object or a list item as one JSON line.
- **A write prints nothing.** No output and exit 0 is success.
- **Nothing is given as JSON.** Values are plain arguments and flags.
- **A write to a civilization, provider or viewer setting is refused while that program is running**:
  `Error: the civilization is running on this root, as process <pid>, and nothing was written: stop it first, with`
  `` `diverge civilization stop` ``. Stop it, change the setting, start it. CLI settings have no such rule.
- **Only the value's shape is checked.** A wrong port, an identity that is not signed in, or a path that does
  not exist is found when the program starts.
- An optional part of the provider is switched with `enable` and `disable`, and asked with `enabled`. While it
  is disabled, a `get` of one of its settings prints `null` and a `set` is refused ("enable it first").
- The `issuer` string must be identical everywhere it appears: in logins, in an `identity`, in `admins`,
  `incoming`, CLI accounts and the viewer. `https://identity.diverge.network` and
  `https://identity.diverge.network/` are different issuers.

## The civilization's settings

```bash
diverge civilization port get                 # 14980
diverge civilization port set 15000
diverge civilization idle_seconds get         # 10
diverge civilization idle_seconds set 300
diverge civilization filesystem_identities get    # true
diverge civilization filesystem_identities set false
diverge civilization admins get               # {"index":0,"issuer":"https://identity.diverge.network","subject":"ronald.admin"}   one line per administrator
diverge civilization admins add --issuer https://identity.diverge.network --subject ronald.other
diverge civilization admins delete 0
diverge civilization identity get             # {"issuer":"…","subject":"…"}, or null
diverge civilization identity set --issuer https://identity.diverge.network --subject ronald.civilization-a
diverge civilization postgres get             # {"kind":"local","max_connections":8192}  or  {"kind":"remote","url":"…","has_password":true}
diverge civilization postgres set local                             # the civilization's own Postgres, 8192 connections
diverge civilization postgres set local --max-connections 200
diverge civilization postgres set remote --url postgres://diverge@db.example.com:5432/diverge --password s3cret
```

- `identity` is who the civilization is: the one identity it presents on every connection. It must be signed in,
  under this root or in the civilization's database. With none, the civilization completes no handshake. `identity set` takes both flags and replaces
  it whole; it cannot be cleared. It does not check that the identity is signed in.
- `filesystem_identities` is whether the civilization uses the identities signed in under this root, besides those
  in its database, which it always uses and prefers. `true` by default. Before setting it to `false`, sign the
  civilization's own `identity` in with `diverge run identities login`: it completes no handshake without it.
- `admins` are the accounts that may do everything, whatever authorizer they name. At its start the civilization makes an account of each that is
  none, so a fresh civilization has its administrators and they make the other accounts. One taken out of the list
  stays an account, with the authorizer it names, which is `"none"` for one the civilization made itself: after
  the next start it may do nothing, unless its authorizer was edited. `admins add` refuses one already listed.
- `idle_seconds`: a container unused this long is stopped; the next use starts it again.
- `postgres set` writes the whole choice and carries nothing over: `set local` without `--max-connections`
  writes 8192, and `set remote` without `--password` writes no password, whatever was set before. `--url` is
  required for `remote` and holds no password. `postgres get` never prints the password. A password given as a
  flag is in the shell's history. A different database is a different set of records.
- A `remote` Postgres must be **version 16 or newer**, and the URL's role must hold **`CREATEROLE` and
  `CREATEDB`** (or be a superuser): the civilization makes a role and a database of its own for every
  compartment (see `postgres` in `diverge-storage`). **One civilization per Postgres server**: two civilizations on
  one server are not supported.
- Another civilization reaches this one by dialling its `port`, as one of its accounts or administrators. Which
  civilizations this one reaches is not a setting: each is a record (`diverge run civilizations add`, skill
  `diverge-civilizations`).

### connections

How many connections the civilization keeps to one **peer**, and how much one of them carries before it counts
as full. A peer is an enabled provider on record, or a remote civilization whose record has an address (skill
`diverge-civilizations`). The six settings are the civilization's and hold for every peer alike.

```bash
diverge civilization connections min get            # 1
diverge civilization connections min set 2
diverge civilization connections max get            # 128
diverge civilization connections max set 16
diverge civilization connections frames_in get      # 128
diverge civilization connections frames_in set 256
diverge civilization connections frames_out get     # 128
diverge civilization connections frames_out set 256
diverge civilization connections bytes_in get       # 125000
diverge civilization connections bytes_in set 250000
diverge civilization connections bytes_out get      # 125000
diverge civilization connections bytes_out set 250000
```

- Each of the six is read and written by itself; a `set` leaves the other five as they are. Every value is
  a plain integer, `1` or more: `0` is refused.
- `min`: the fewest connections the civilization keeps open to a peer, whether or not anything uses them.
  `max`: the most it opens to one. Between the two the civilization decides by itself: it keeps one unused
  connection ready whenever it can, more while unused ones are being used up, and closes an unused one
  beyond that after fifteen seconds. While it has no connection to a peer, and for fifteen seconds after
  the first one is made, each thing it asks of the peer gets a connection of its own, up to `max`.
- **A `max` below `min` is no error and means `min`**: exactly that many connections. `max get` then
  prints `min`'s number, which is the one the civilization goes by.
- `frames_in`, `frames_out`, `bytes_in`, `bytes_out`: what one connection takes in and sends out in one
  second, in frames and in bytes as they are on the wire, before it counts as full. `125000` bytes is one
  megabit a second.
- **The four are targets, not limits.** Nothing is refused, delayed or cut off for being over one. A
  connection at any of its targets is full, and what the civilization opens next goes on another connection.
  Lower targets spread the same work over more connections, up to `max`; higher ones over fewer.
- A provider that dials the civilization (an `incoming` record) opens its own connections. The civilization opens and
  closes none to it, so `min` and `max` change nothing there; the targets still decide which of its
  connections new work goes on.
- The civilization reads all six at its start. A change is `diverge civilization stop`, the `set`, `diverge civilization start`,
  as for every civilization setting, and nothing else needs a restart.

## The provider's settings

```bash
diverge provider port get               # 14979
diverge provider port set 15001
diverge provider identity get           # {"issuer":"…","subject":"…"}, or null
diverge provider identity set --issuer https://identity.diverge.network --subject ronald.provider
diverge provider incoming get           # {"index":0,"issuer":"…","subject":"…"}   one line per identity that may dial in
diverge provider incoming add --issuer https://identity.diverge.network --subject ronald.civilization-b
diverge provider incoming delete 0
diverge provider outgoing get           # {"index":0,"address":"…","issuer":"…","subject":"…"}   one line per peer the provider dials
diverge provider outgoing add --address relay.example.com:14979 --issuer https://identity.diverge.network --subject ronald.relay
diverge provider outgoing delete 0
```

- `identity` is who the provider is; as the civilization's. With none, it completes no handshake.
- `incoming` is who may dial the provider. A peer whose verified identity is not listed is closed in the
  handshake; with none listed, nobody dials in. **A civilization that dials this provider must be here.**
- `outgoing` is for a provider that cannot be dialled: peers it dials itself and keeps redialling. `add` takes
  all three flags, and refuses only the same identity at the same address.

### podman

Read only by a provider that has containers or images enabled; one with neither runs no podman and needs none
installed.

A provider that uses podman needs podman 6.0.0 or later. It checks at every start, before anything else, and
does not start with an earlier podman or with one whose version it cannot read; the error names the version
it found. On macOS and Windows it checks the podman on the host and the podman inside its machine.

```bash
diverge provider podman registries get                      # {"index":0,"host":"docker.io"}   one line per registry
diverge provider podman registries add registry.example.com:5000
diverge provider podman registries delete 2
diverge provider podman image_cache_disk get                # 34359738368   bytes
diverge provider podman image_cache_disk set 68719476736
diverge provider podman storage_path get                    # the absolute path podman's data is kept at
diverge provider podman storage_path set /mnt/big/podman    # MOVES podman's data there, then changes the setting
diverge provider podman storage_path set /mnt/big/podman --no-transfer   # changes the setting, moves nothing
diverge provider podman storage_path delete                 # DELETES podman's data; the next start sets podman up again
```

- `registries`: hosts the provider pulls from when an image's references name them (default `registry.diverge.network`,
  `docker.io`, `ghcr.io`, `quay.io`). A host is what a reference names before its first `/`. The provider holds no registry
  credential, so only public images are pulled from one. Deleting every registry leaves none.
- `image_cache_disk`: the most podman's image cache may hold, in plain bytes. Lowering it deletes nothing at
  once; the provider trims the cache at its next container start.
- `storage_path`: where podman keeps everything: on Linux its image store, on macOS and Windows the whole
  `diverge-provider` machine, which can be tens of gigabytes. By default it is inside the config root.
  - `set <path>` **moves the data**. Same drive or filesystem: a rename, instant, no extra space. Another
    drive: a copy, checked, with the old copy deleted afterwards; it needs room for all of it there.
  - The new path must not exist or must be empty, and must not be inside the old one or contain it.
  - All or nothing: on any failure everything is put back and the setting is unchanged. If it was interrupted
    (power loss, a kill), run the same command again.
  - The machine is stopped for you if it is running.
  - Linux: run it as root, as the provider runs. It is refused while anything is mounted there, or while
    podman's store there holds a container, pod or volume.
  - Windows: it needs a WSL with `wsl --manage --move` (2.3.11 or later; `wsl --update`).
  - `--no-transfer` leaves the old data where it is and starts podman empty at the new path. On Windows it is
    refused while the old machine exists; run `storage_path delete` first.
  - `delete` wipes podman's data at the current path so the next `provider start` sets it up from scratch.
    There is no undo and no prompt. Every image pulled into it must be pulled again. The
    image Store is separate and untouched.

### containers

```bash
diverge provider containers enabled                         # true or false
diverge provider containers enable                          # 32 GiB overlay disk, 8 GiB memory
diverge provider containers disable
diverge provider containers container_overlay_disk get      # 34359738368, or null while disabled
diverge provider containers container_overlay_disk set 68719476736
diverge provider containers memory get                      # 8589934592, or null while disabled
diverge provider containers memory set 17179869184
diverge provider containers memory_usage enabled            # true or false, or null while disabled
diverge provider containers memory_usage enable|disable
diverge provider containers disk_usage enabled              # true or false, or null while disabled
diverge provider containers disk_usage enable|disable
```

- A fresh provider runs no containers. With containers disabled every agent and tool run is refused as
  unsupported.
- `enable` on an already enabled provider changes nothing. `disable` forgets both numbers; a later `enable`
  starts from the defaults.
- The two numbers cap what all running containers may take together. `memory` also sizes the podman machine on
  macOS.
- Enabling containers makes the provider need podman at its next start.
- `memory_usage` and `disk_usage` are whether the provider says how much memory a running container is using,
  and how much it has written to its own disk. Both are on by default, and each shows as a member of the
  provider's `containers` capability. Off, a caller that asks is answered unsupported. Like the two numbers,
  each is refused while containers are disabled.

### images

```bash
diverge provider images enabled
diverge provider images enable                              # a Store of 32 GiB
diverge provider images disable                             # switches the Store off; its images are kept
diverge provider images path get                            # the absolute path, or null while disabled
diverge provider images path set /mnt/big/images            # MOVES the Store there
diverge provider images path set /mnt/big/images --no-transfer
diverge provider images path delete                         # DELETES every image in the Store
diverge provider images capacity get                        # 34359738368, or null while disabled
diverge provider images capacity set 214748364800
diverge provider images capacity_used                       # {"capacity":…,"used":…,"cached":…,"free":…}, or null while disabled
```

- The Store is where clients push images on the provider. Disabled, a push is refused.
- `enable` on an already enabled provider changes nothing. `disable` keeps the images; enabling again finds
  them.
- `path set` moves the Store as `podman storage_path set` does. `path delete` empties it, with no undo.
- `capacity_used`: `used` is what the images clients own take; `cached` is what is kept besides, which the
  provider removes whenever it needs room; `free` is `capacity` minus `used`. `capacity set` is refused below
  `used`.
- Enabling images makes the provider need podman at its next start.

### expose

```bash
diverge provider expose enabled
diverge provider expose enable                              # the URL http://localhost, on port 80
diverge provider expose disable
diverge provider expose url get                             # "http://localhost", or null while disabled
diverge provider expose url set https://tools.example.com
diverge provider expose port get                            # 80, or null while disabled
diverge provider expose port set 15080
```

- Enabled, the provider serves a tool's frontend or API to the public, for the identities connected to it.
  Disabled, it serves none.
- An exposed tool is reached at `<url>/<a part per identity>/<path>`. The provider makes the middle part, one
  for each connected identity; whoever exposes chooses the `path`. Everything beneath that address goes to
  the same tool.
- `url` is the address that reaches `port` from outside: `http` or `https`, with a host, with no user, query
  or fragment, and with no trailing slash (one that ends in `/` is refused). The provider serves plain HTTP on `port`, so TLS is yours to put in front of it, and
  `url` is then the `https` address of what you put there.
- `port` is not the provider's own port; that is refused.
- The default URL only suits use from the provider's own host: set `url`, and usually `port`, before exposing
  to the public. Port 80 may need elevated rights on some systems.
- `enable` on an already enabled provider changes nothing.
- Enabling it exposes nothing by itself: it only lets the provider serve what is exposed through it. A tool
  is exposed by an `expose` list on its tool template: see
  `diverge-tools`.
- The provider removes any `diverge.network` header the outside caller sent and hands each request to the
  civilization that exposed the tool. That civilization marks the caller `public` and sends the request to the tool,
  which does its own authentication.

### logging

```bash
diverge provider logging enabled                            # true or false; true by default
diverge provider logging enable
diverge provider logging disable
```

- On, the provider keeps a small log of who connected, whether the handshake was accepted (and why not, when
  it was refused), which requests each connection opened, and when it disconnected. It is the first thing to
  check when a civilization's provider record stays `disconnected`.
- It records a request only by its number, never its contents, so it holds no secret and no file data.
- It is bounded: old entries are dropped, and it never grows past a few tens of megabytes. Identical
  consecutive entries are counted instead of repeated.
- Off, nothing is written. What was written before stays.

## The CLI's settings

The CLI keeps a list of civilizations it may dial, each with a list of accounts to dial it as.

```bash
# the list of civilizations
diverge cli civilizations get                  # {"index":0,"name":"local"}   one line per civilization
diverge cli civilizations add --name b --address ws://127.0.0.1:14982/
diverge cli civilizations delete 1
diverge cli default get                  # {"index":0,"name":"local"}, or null
diverge cli default set 1                # by index

# one civilization: its index first, then the setting
diverge cli civilizations 0 address get        # ws://127.0.0.1:14980/
diverge cli civilizations 0 address set ws://10.0.0.5:14980/
diverge cli civilizations 0 accounts get       # {"index":0,"name":"me","issuer":"…","subject":"…"}   one line per account
diverge cli civilizations 0 accounts add --name me --issuer https://identity.diverge.network --subject ronald.admin
diverge cli civilizations 0 accounts delete 0
diverge cli civilizations 0 default get        # {"index":0,"name":"me"}, or null: the account used when --account is not given
diverge cli civilizations 0 default set 0      # by the account's index
diverge cli civilizations 0 identity get       # null, or {"issuer":"…","subject":"…"}: the civilization's OWN identity
diverge cli civilizations 0 identity set --issuer https://identity.diverge.network --subject ronald.civilization-a
```

- A fresh CLI has one civilization, `local`, at `ws://127.0.0.1:14980/`, with no account.
- `civilizations get` lists index and name only. What a civilization holds is read one setting at a time, after its index.
- `get`, `add` and `delete` work on the list and take no index before them; `address`, `accounts`, `default`
  and `identity` work on one civilization and need its index first.
- `civilizations add` makes a civilization with no account, so `run` cannot use it until `accounts add`.
- An account is who the CLI dials **as**: an identity signed in under this root. `identity` is who the civilization
  must **be**; unset, whichever civilization answers at the address is accepted. `identity set` cannot clear it.
- `civilizations delete` refuses the default civilization, and `accounts delete` refuses the civilization's default account: make
  another the default first.
- The names are the CLI's own labels (`--civilization`, `--account`). The civilization knows an account only by its
  identity.
- CLI settings take effect at the next command.

## The viewer's settings

The viewer keeps a list of civilizations it may dial, each with accounts to dial it as, exactly as the CLI does, plus
two settings of its own. Every write is refused while the viewer runs on the root: stop it first.

```bash
diverge viewer port get                  # 14981: the loopback port the viewer hears its stop on
diverge viewer port set 14983
diverge viewer redial get                # 5, or never
diverge viewer redial set never

# the list of civilizations, and the default
diverge viewer civilizations get               # {"index":0,"name":"local"}   one line per civilization
diverge viewer civilizations add --name b --address ws://127.0.0.1:14982/
diverge viewer civilizations delete 1
diverge viewer default get               # {"index":0,"name":"local"}, or null
diverge viewer default set 1             # by index

# one civilization: its index first, then the setting
diverge viewer civilizations 0 address get     # ws://127.0.0.1:14980/
diverge viewer civilizations 0 address set ws://10.0.0.5:14980/
diverge viewer civilizations 0 accounts get    # {"index":0,"name":"me","issuer":"…","subject":"…"}   one line per account
diverge viewer civilizations 0 accounts add --name me --issuer https://identity.diverge.network --subject ronald.admin
diverge viewer civilizations 0 accounts delete 0
diverge viewer civilizations 0 default get     # {"index":0,"name":"me"}, or null
diverge viewer civilizations 0 default set 0   # by the account's index
diverge viewer civilizations 0 identity get    # null, or {"issuer":"…","subject":"…"}: the civilization's OWN identity
diverge viewer civilizations 0 identity set --issuer https://identity.diverge.network --subject ronald.civilization-a
```

- A fresh viewer has one civilization, `local`, at `ws://127.0.0.1:14980/`, with no account: the same civilization a fresh
  CLI dials. The viewer's list is its own; adding a civilization or an account to the CLI adds nothing to the viewer.
- Everything said of the CLI's civilizations above holds here: index before a civilization's setting, `delete` refusing the
  default, `identity set` that cannot be cleared.
- **The viewer does not start until the civilization it is to dial has an account** to dial it as (a default account,
  or one named at the start). Sign the identity in first, then `accounts add` and `default set`. What the viewer
  shows is what that account may see.
- `redial` is `never` or a whole number of seconds (1 or more) the viewer waits before dialling again.
- `port` is heard on this host only. Two viewers on one host are two roots, and need two ports.

## Accounts at Diverge's own issuer: `diverge identity.diverge.network`

`https://identity.diverge.network` is Diverge's hosted issuer. Every subject there is `<username>.<name>`:

- `<username>` is the owner's username, which the owner's account sets once (below).
- `<name>` is chosen by the owner: 1 to 64 characters of `a-z`, `0-9`, `-`, `_`.

An **account** is one GitHub or Google sign-in, written `<issuer>.<id>`:

- `<issuer>` is `github` or `google`: who issued the owner's own sign-in. In these commands "issuer" always
  means GitHub or Google, never `identity.diverge.network` itself.
- `<id>` is the owner's permanent user id there.

An account owns every subject that starts with its username. Sign an account in once per root and set its
username once; after that, signing any of its subjects in needs no person (see the next section).

**The username is permanent.** It is set once and can never be changed or given up, and every subject of
the account carries it. Choosing it is the person's decision: ask them, and never pick one yourself. It is
1 to 39 characters of `a-z`, `0-9`, `-`, `_`; it begins and ends with a letter or a digit; and no two of `-`
and `_` are next to each other. No two accounts have the same username. An account with no username cannot
sign any subject in.

```bash
diverge identity.diverge.network accounts login github
# {"user_code":"ABCD-EFGH","verification_uri":"https://github.com/login/device","verification_uri_complete":null,"expires_in":899,"browser_opened":true}
diverge identity.diverge.network accounts list
# {"account":"github.12345","issuer":"github","id":"12345"}        one line per account
diverge identity.diverge.network accounts info github 12345
# {"account":"github.12345","issuer":"github","id":"12345","info":{…}}
diverge identity.diverge.network accounts token github 12345        # the access token, alone on one line
diverge identity.diverge.network accounts token github 12345 --id   # the ID token instead
diverge identity.diverge.network accounts username get github 12345
# {"account":"github.12345","username":null}                      null: none set yet
diverge identity.diverge.network accounts username set github 12345 ronald
# {"account":"github.12345","username":"ronald"}
diverge identity.diverge.network subjects list github 12345
# {"subject":"ronald.civilization-a","name":"civilization-a","refresh_tokens":2}     one line per subject signed in somewhere
diverge identity.diverge.network refresh-tokens list github 12345 civilization-a
# {"id":"…","created":…,"ip":"…","user_agent":"…","last_used":…,"last_ip":"…"}   one line per place it is signed in
diverge identity.diverge.network refresh-tokens end github 12345 civilization-a <id>
# {"ended":"<id>"}
```

| Command | What it does |
|---|---|
| `accounts login <issuer>` | Starts a device login at GitHub or Google, opens that page in this host's browser, prints the code, and **ends**. A person enters the code on the page. A background process saves the account once it is approved. `--no-browser` opens nothing. |
| `accounts list` | The accounts signed in under this root. Asks nobody. |
| `accounts info <issuer> <id>` | What GitHub or Google says about that user right now. The `info` object is the issuer's own and differs between the two. |
| `accounts token <issuer> <id>` | The account's access token (`--id`: its ID token), good now, alone on one line and not JSON. Renewed first if it has expired. See "A token for a raw HTTP request" below. |
| `accounts username get <issuer> <id>` | The account's username, or `null` when it has set none. |
| `accounts username set <issuer> <id> <username>` | Sets the account's username. **Once**: a second `set` is refused with `username_set`, whatever username it names. A username another account has is refused with `username_taken`: ask the person for another. |
| `subjects list <issuer> <id>` | The account's subjects that are signed in somewhere, with how many places each. |
| `refresh-tokens list <issuer> <id> <name>` | Where one subject is signed in: one entry per sign-in, with the address and program that started it and when it was last used. |
| `refresh-tokens end <issuer> <id> <name> <refresh-token-id>` | Signs one of them out. Tokens it already holds last until they expire (15 minutes). |

Facts and pitfalls:

- **`accounts login` needs a person once.** Read `user_code` from the printed line and give it to the person.
  If `browser_opened` is `false`, also give them `verification_uri`. `true` means a browser was started, not
  that anyone saw the page, so the address is always in the line.
- **`accounts login` prints no outcome.** Check with `accounts list`: the account appears once the code was
  approved. If it was denied or expired, nothing changes: run it again.
- The account's id is not chosen: it is whoever approved the code. One person signing in twice replaces the
  same account.
- An account whose issuer no longer accepts it answers an error that says it is signed out. Run
  `accounts login` again.
- A subject is listed only while it is signed in somewhere. Ending its last refresh token makes it vanish
  from `subjects list`; signing in under the same name brings the same subject back.
- Only `accounts token` prints a token.
- `DIVERGE_IDENTITY_URL` points these commands at another copy of the service. Unset, they use
  `https://identity.diverge.network`.

## Identities on this host: `diverge identities`

An identity is one subject at one issuer, signed in once and kept signed in. All programs on a root share the
identities signed in under it. No command prints a private key, and only `identities token` prints a token.
Do not look for either in the files under the root.

**Every identity has a private key on its host that never leaves it.** Each request for tokens proves the key
to the issuer (a DPoP proof, RFC 9449), the issuer binds the access token to it, and every connection made as
the identity is signed with it. A token copied off the wire or out of a log cannot be used by anyone else. The
key is made by itself, at the login or the first time a token is needed, and there is no command for it. The
same identity signed in on another host has a different key there.

The issuer binds the sign-in to that key: only the key it was signed in with can refresh it. So a key that is
lost or replaced means logging in again. To replace a key you believe was copied, `remove` the identity and
log in again.

### login

```bash
# At Diverge's own issuer: nothing to approve, the command does it and waits.
diverge identities login --issuer https://identity.diverge.network --subject ronald.admin --client-id diverge
# → {"issuer":"https://identity.diverge.network","subject":"ronald.admin"}     signed in

# At any other issuer: a code to approve there.
diverge identities login --issuer https://auth.example.com --subject alice --client-id my-client
# → {"user_code":"…","verification_uri":"…","verification_uri_complete":"…","expires_in":…}   then the command ends
```

The login is the device authorization grant (RFC 8628), and it is the only login there is. It behaves in one
of two ways, decided by `--issuer` alone:

| | `--issuer https://identity.diverge.network` (exactly) | Any other issuer |
|---|---|---|
| Who approves the code | The command itself, as the account that owns the subject | A person, at the issuer |
| When the command ends | When the identity is signed in (a couple of seconds) | As soon as the code is printed |
| What it prints | `{"issuer","subject"}`, the identity signed in | The code and where to approve it |
| How to know it worked | The printed line; an error otherwise | `diverge identities list`, later |
| What it needs first | The subject's account signed in under this root | Nothing |

| Flag | Meaning |
|---|---|
| `--issuer` (required) | The issuer, exactly as it names itself. `https`, or `http` on loopback. It must offer a device authorization endpoint. |
| `--subject` (required) | The subject to sign in as. An approval as any other subject signs nothing in. |
| `--client-id` (required) | The public client to sign in as. At `identity.diverge.network` it is `diverge`. |
| `--scope` | Space-separated; `openid` and `offline_access` are added if missing. Absent, those two. |
| `--resource` | RFC 8707 `resource` for the access token. Rarely needed. |

At `https://identity.diverge.network`:

- **The issuer string must match exactly.** A trailing slash, or any other address, is treated as another
  issuer and takes the code-and-background path.
- **The subject must be `<username>.<name>`.** It is split at its first period. Anything else is
  refused before anything is contacted, with the form it should have.
- **The account whose username it is must be signed in under this root.** If none is, the error says so and
  gives the fix: `diverge identity.diverge.network accounts login <issuer>`, then run the login again.
- **The account must have set its username.** The error names the command:
  `diverge identity.diverge.network accounts username set <issuer> <id> <username>`.
- **A new subject and an existing one are the same command.** Signing in under a name never used before is how
  a subject begins. Signing in again under a used name adds another sign-in for the same subject.
- The name must be 1 to 64 of `a-z`, `0-9`, `-`, `_`, or the issuer refuses the approval.

At any other issuer:

- **The command ends as soon as the code is printed.** It does not wait for the approval. A background
  process of the CLI keeps polling the issuer until the code is approved, denied or expires, and prints
  nothing.
- **Check the outcome with `diverge identities list`.** The identity appears once the login was approved as
  the subject named. If the code was denied or expired, or approved as another subject, nothing changes and
  nothing is reported: run `login` again.
- No browser is opened. Approve the printed code at the issuer.

At every issuer:

- A login replaces an identity already there, signed out or not. Logging in again is how a signed-out identity
  is repaired.
- A second `login` of the same identity while one is still waiting waits its turn behind the first.
- The issuer must be reachable.
- An identity whose sign-in was ended, or went unused past the issuer's lifetime for it (30 days at
  `identity.diverge.network`), is *signed out*: it is still listed, handshakes fail, and a new login fixes it.
- **The issuer must support DPoP with ES256.** `identity.diverge.network` does. A login at an issuer that does
  not list `ES256` under `dpop_signing_alg_values_supported` fails saying so, before anything is asked of it.
  An issuer that lists it but answers access tokens that are opaque, or not bound to the key, fails later with
  "answered an access token that is not bound to the identity's key".

### list, remove

```bash
diverge identities list
# {"issuer":"https://identity.diverge.network","subject":"ronald.admin"}      one line per identity; signed-out ones included
diverge identities remove --issuer https://identity.diverge.network --subject ronald.old
# {"removed":{"issuer":"…","subject":"ronald.old"}}
```

`remove` removes the identity's key with it.

### A token for a raw HTTP request: `token`

```bash
# an identity's access token
diverge identities token --issuer https://identity.diverge.network --subject ronald.admin
# an account's (the GitHub or Google sign-in behind your subjects)
diverge identity.diverge.network accounts token github 12345

# use it without ever showing it
curl -sS -H "Authorization: Bearer $(diverge identities token --issuer https://identity.diverge.network --subject ronald.admin)"   https://registry.diverge.network/…
```

- Each prints the token alone on one line, with nothing around it. On a failure it prints nothing to
  standard output and exits non-zero: an identity or account that is not there, or one that is signed out
  and cannot be renewed.
- **Safe beside a running civilization or provider.** The token is taken the way those programs take it: the
  identity's lock is waited for, an expired token is renewed and saved, and the lock is let go. Nothing is
  disturbed and no refresh token is used twice.
- `identities token --valid-for <seconds>`: the token is good for at least that long, renewed first if
  not. Left out, 60. `accounts token` takes no such flag and answers a token that is good now.
- **Never print the token.** Put the command inside `$(…)` in the request that needs it, as above. Do not
  echo it, store it in a variable you later print, or write it to a file: your output is logged.
- **An identity's token is tied to that identity's key on this host.** A service that checks it as a plain
  bearer token accepts it from `curl`. A service that also asks for proof of the key refuses it, because
  `curl` cannot give that proof. A refusal with a correct, fresh token usually means this.

Removing the identity a running civilization or provider presents (its `identity`) breaks every later handshake of
that program. Removing one that a CLI account or the viewer names breaks that account.

## The civilization's identities: `diverge run identities`

The identities the civilization you dial is signed in with. Each has a `source`: `"postgres"`, kept in its database,
or `"filesystem"`, signed in under its root and used while `filesystem_identities` is `true`. `"missing"` is one in neither,
known by its tags or by a remote civilization record that names it. `login` and `delete` work on the database alone. One in both is listed once, as `"postgres"`, and that one is used.
These are requests to the civilization: they take
the usual `run` flags, `justification` and `relay`, and answer `"unauthorized"` where the account's authorizer refuses them (skill `diverge-access`).

```bash
diverge run identities list                                   # {"listed":[{"issuer":…,"subject":…,"tags":[…],"source":"postgres"}, …]}
diverge run identities list --issuer https://identity.diverge.network   # also --subject; body: issuers, subjects, all_tags, any_tags
diverge run identities get   '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-a"}}'                  # {"found":{…}} | "not_found"
diverge run identities tag   '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-a"},"tags":["prod"]}'   # "tagged" | "not_found"
diverge run identities untag '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-a"},"tags":["prod"]}'   # "untagged" | "not_found"
diverge run identities login --issuer https://identity.diverge.network --subject ronald.civilization-a --client-id diverge
# {"signed_in":{"issuer":"https://identity.diverge.network","subject":"ronald.civilization-a"}}
diverge run identities delete '{"identity":{"issuer":"https://identity.diverge.network","subject":"ronald.old"}}'   # "deleted" | "in_use" | "filesystem" | "own" | "not_found"
```

- `list` is one snapshot (`{"listed":[…]}`), not a stream; there is no `--watch`. Tags are for filtering it.
- `login` takes `--issuer --subject --client-id [--scope --resource]`, or the same members in a BODY
  (`issuer`, `subject`, `client_id`, `scope`, `resource`). The civilization does the device login itself and keeps the identity in its database.
  What happens next depends on the issuer, exactly as for `diverge identities login` above.
- **At `https://identity.diverge.network`** the command approves the code itself and waits. It prints
  `{"signed_in":{…}}`, or why not. The civilization does the sign-in, but the approval uses the account
  signed in under **the CLI's own root**, on the machine where you run the command. The same rules apply:
  exact issuer string, subject `<username>.<name>`, the account with that username signed in here first.
- **At any other issuer** the command prints `{"pending":{"user_code",…}}` and ends. A background process of
  the CLI keeps the login alive until the code is approved, denied or expires. Check the outcome with
  `diverge run identities list`; it is never printed.
- Where the login could not begin, either way: `"held"` (another login of that identity is under way; try
  again), `"unauthorized"`, or `{"error":…}` (issuer unreachable, or it has no device authorization endpoint).
- An identity signed in this way is the civilization's alone: no other program on its host can use it.
- `delete`: `"filesystem"` means the identity is only on the civilization's host, where `diverge identities remove`
  removes it; `"own"` means it is the one the civilization is, which is never deleted; `"in_use"` means a
  remote civilization record names it, and that record is deleted first. The identity's tags go with it.
- Signing an identity in does not make the civilization present it: which identity the civilization presents is its
  `identity` setting, read at start.

## Start and stop: `diverge civilization|provider|viewer start|stop`

```bash
diverge provider start > provider-start.out 2>&1; cat provider-start.out   # started provider, process <pid>
diverge civilization start   > civilization-start.out   2>&1; cat civilization-start.out     # started civilization, process <pid>

diverge viewer start   > viewer-start.out   2>&1; cat viewer-start.out     # started viewer, process <pid>
diverge viewer start --civilization b --account me > viewer-start.out 2>&1; cat viewer-start.out

diverge civilization stop      # stopped civilization      (or: civilization is not running — exit 0)
diverge provider stop
diverge viewer stop
```

**Never pipe a `start`** (no `|`, no `$(…)`): the detached server inherits the pipe and the shell hangs.
Redirect the command's output to a file of your own in your working directory, as above.

`start`:

- Starts the program detached, on the CLI's root, and returns once it is up.
- Refuses when one already runs on this root: `the civilization is already running on this root, as process <pid>`.
- If the program dies first, the error carries everything it said. Usual causes: the port is taken, a setting
  it refuses, and for a provider with containers or images enabled podman or `ssh` missing from `PATH`.
- A program that starts well prints nothing more.
- The first start on Windows or macOS of a provider with containers or images enabled creates and boots a
  podman machine and can take minutes.
- On Windows and macOS that machine (`diverge-provider`) runs only while the provider does: a start starts it,
  and `diverge provider stop` stops it after the provider's containers are removed, which adds some seconds.

`stop`:

- Asks the program to stop over its own port from this host, and returns once the whole teardown is done. A
  civilization stop ends every container run and its Postgres; a **provider stop removes every container it ran**.
- `civilization stop` dials **the CLI's default civilization** (`diverge cli default get`, then that civilization's `address`),
  not the civilization's own `port` setting. That address must be on this host (`127.0.0.1`, `localhost`, `::1`),
  else `… is not this host`. So each root's default CLI civilization must point at that root's own civilization, and its
  address must be updated when `diverge civilization port` changes. `provider stop` uses the provider's own `port`.
- `nothing is listening on port …: the program is not running, or is still starting` means it is still
  starting (or the CLI's default civilization names the wrong port). Wait and retry, or fix the address.
- A stop is honoured only from the same host; there is no remote stop.

The viewer is a desktop app, started and stopped the same way:

- `viewer start` opens the window on the viewer's default civilization as that civilization's default account.
  `--civilization <name>` and `--account <name>` pick others, by the names `diverge viewer civilizations get` and
  `diverge viewer civilizations <INDEX> accounts get` print. The window's title names the civilization it is on.
- One viewer runs per root. A second start is refused, as a civilization's is. To look at another civilization, stop the
  viewer and start it with `--civilization`.
- A start fails, with what the viewer said, when the civilization has no account to dial as, a name is not one the
  viewer has, or its port is taken.
- `viewer stop` closes the window. A person closing the window ends it too, and `viewer stop` then says
  `viewer is not running`.
- It needs a display: on a host with none, do not start it.

Order. Start: provider, then civilization (the civilization connects to the provider; a civilization redials its providers every
5 seconds, so a late provider is picked up). Stop in reverse: civilization, then provider. With several roots, stop
every civilization before the provider they share.

There is no `restart`: stop, then start.

## Updating the programs: `diverge update`

```bash
diverge update ~/.claude/skills                 # one version up, and that version's skills installed there
diverge update --skip-updating-skills           # one version up, the programs only
diverge update ~/.claude/skills --version 1.2.0 # that version, newer or older
diverge update --skip-updating-skills --os linux --arch aarch64   # for another platform than this host's
```

- **It must be told about skills, one way or the other.** Give it the directory to install the release's
  skills in, or `--skip-updating-skills`. With neither, or both, it is refused before anything is
  downloaded. Ask the user where their skills are kept if you do not know; do not guess.
- Each skill is a folder named for it (`diverge`, `diverge-access`, …). A folder of that name already in
  the directory is **replaced whole**; anything else in the directory is left alone. The directory is made
  if it does not exist.
- The skills installed are the ones released with the version being installed, so the programs and the
  skills always match. **After an update that installed skills, load the skills again**: what you read
  before is not what is installed.
- A version that ships no skills has none to install: naming a directory for it is refused with
  nothing changed, saying to pass `--skip-updating-skills`.

- With no `--version` it installs the version next after the one installed, never further in one run.
  Run it again to go up another. When the installed version is the newest it prints
  `<version> is the newest version` and changes nothing.
- It replaces every Diverge program on the host, the CLI included, and prints
  `updated to <version> for <os>/<arch>`, followed by `, and <n> skills installed in <dir>` when it
  installed them.
- **Stop the civilization, the provider and the viewer first.** While any of them runs the update is refused
  with the same "is running" error a setting gives, before anything is downloaded.
- It is safe to interrupt. Until the programs are replaced nothing installed has changed; the replacing
  itself cannot be interrupted part way, and a failure in it puts the old programs back.
- `--os` is `linux`, `macos` or `windows`; `--arch` is `x86_64` or `aarch64`. A version that does not
  exist, or was not built for the platform, is an error and changes nothing.
- Start the programs again afterwards (`diverge provider start`, `diverge civilization start`).

## What needs a restart

No server notices a changed setting while it runs, and its settings cannot be changed while it runs anyway.

| Change | Takes effect |
|---|---|
| Any civilization setting | `diverge civilization stop`, change it, `diverge civilization start`. Agents and tools keep their records; running containers are ended and start again on next use. |
| `diverge civilization port` | As above, **and** update every address that names it: each CLI civilization entry and each viewer civilization entry. Change the CLI's address after the stop, since the stop dials the old one. Other civilizations and providers that dial this one by address need their records edited. |
| `diverge civilization postgres` | As above. A different database is a different set of records. |
| Any provider setting | `diverge provider stop`, change it, `diverge provider start`. Stopping the provider removes every container it ran; connected civilizations show it `disconnected`, redial every 5 seconds, and start containers again on next use. |
| A CLI setting | The next CLI command. Nothing to restart. |
| A viewer setting | `diverge viewer stop`, change it, `diverge viewer start`. |
| `diverge identities login` or `diverge run identities login` of an identity a running program already uses | No restart. |
| Records in the civilization (providers, accounts, agents, …) | Immediate; those are `diverge run` requests, not settings. |

Before stopping anything, say what it will interrupt and make sure the user asked for it.

## Recipes

**From nothing to a working civilization you can talk to**, on one host, with Diverge's own issuer:

```bash
# 1. sign in: the account once (a person approves the code), then the identities
diverge identity.diverge.network accounts login github
diverge identities login --issuer https://identity.diverge.network --subject ronald.admin    --client-id diverge
diverge identities login --issuer https://identity.diverge.network --subject ronald.civilization   --client-id diverge
diverge identities login --issuer https://identity.diverge.network --subject ronald.provider --client-id diverge

# 2. the provider: who it is, who may dial it, and that it runs containers
diverge provider identity set --issuer https://identity.diverge.network --subject ronald.provider
diverge provider incoming add --issuer https://identity.diverge.network --subject ronald.civilization
diverge provider containers enable

# 3. the civilization: who it is, and its first administrator
diverge civilization identity set --issuer https://identity.diverge.network --subject ronald.civilization
diverge civilization admins add   --issuer https://identity.diverge.network --subject ronald.admin

# 4. the CLI: dial the local civilization as the administrator
diverge cli civilizations 0 accounts add --name me --issuer https://identity.diverge.network --subject ronald.admin
diverge cli civilizations 0 default set 0

# 5. start, and check
diverge provider start > provider-start.out 2>&1; cat provider-start.out
diverge civilization start   > civilization-start.out   2>&1; cat civilization-start.out
diverge run info        # {"info":{"version":"…"}}
```

Then add the provider to the civilization with `diverge run providers add` (skill `diverge-civilizations`), and point the
viewer at the civilization by giving its civilization `local` the same account:
`diverge viewer civilizations 0 accounts add --name me --issuer … --subject …`, `diverge viewer civilizations 0 default set 0`,
then `diverge viewer start`.

**Add a second civilization to the CLI.** `diverge cli civilizations add --name b --address ws://127.0.0.1:14982/`, find
its index with `diverge cli civilizations get`, give it an account and a default, then `diverge run --civilization b info`.

**Let a civilization use a provider.** On the provider's root, with the provider stopped:
`diverge provider incoming add` with the civilization's identity, then start it. On the civilization's side nothing is a
setting: the provider record is added with `diverge run providers add` (skill `diverge-civilizations`).

**Keep containers up longer.** `diverge civilization stop`, `diverge civilization idle_seconds set 300`, `diverge civilization start`.

**Let the provider hold images.** With the provider stopped: `diverge provider images enable`, then
start it. (Images: skill `diverge-images`.)

## When something refuses

| Message | Cause | Fix |
|---|---|---|
| `the civilization is running on this root … stop it first` (or `the provider …`, `the viewer …`) | A setting was written while the program runs | Stop it, change the setting, start it |
| `` `containers` is disabled … enable it first `` (or `images`, `expose`) | A setting of a part that is switched off | `diverge provider <part> enable` |
| `` the URL ends with `/` … `` / `the URL is not an http or https URL with a host …` / `the port is the provider's own port …` | An `expose` value the provider would not start with | Give a URL of that form, or another port |
| `no account was named, and the civilization … has no default` | The CLI's civilization has no default account (this stops even `request-schema`) | `diverge cli civilizations <INDEX> accounts add …` and `default set`, or pass `--account` |
| `no civilization is named …` / `the civilization … has no account named …` | `--civilization` / `--account` name nothing the CLI has | `diverge cli civilizations get`, then `diverge cli civilizations <INDEX> accounts get` |
| `the civilization could not be dialled: …` | Civilization down, or wrong address in the CLI's civilization entry | `diverge civilization start`, or `diverge cli civilizations <INDEX> address set …` |
| `the handshake did not complete: …` | The account's identity is not signed in under this root, is signed out, the issuer is unreachable, the civilization has no `identity` or its identity is signed in neither under the civilization's root nor in its database, or the CLI's civilization entry states an `identity` that is not the one that answered | `diverge identities list`; log in again; check `diverge civilization identity get` and `diverge cli civilizations <INDEX> identity get` |
| `the civilization closed the connection without answering: the account may be none of the civilization's` | The identity is neither an administrator nor an account on that civilization | `diverge civilization admins add …` (civilization stopped), or have an admin create the account |
| A provider record stays `disconnected` | The civilization's identity is missing from the provider's `incoming`; the civilization or the provider has no `identity`, or it is not signed in; the provider's `identity` is not the one the record names; the provider is down | Fix the setting, restart the provider; the civilization redials by itself |
| A setting command fails saying a setting it did not touch is invalid | The installation's settings are damaged | Tell the user. Do not try to repair it yourself |
| The wrong installation is being used | `DIVERGE_CONFIG` is set | Pass `--config <dir>` explicitly |

## Not verified

- No setting command was run while writing this; the behaviour is from the code.
- What the `connections` settings do to a running civilization — how many connections it keeps to a peer, and
  where it puts new work — is from the civilization source: no pool has been run live.
- On Linux the provider must run as root while the CLI and civilization usually do not; whether they should share
  one root is not established.
- What a civilization or provider does when its `identity` is not signed in, or is signed out — whether it refuses
  to start or starts and fails each handshake — was not traced. Either way the fix is a login under that root.
- Beyond its version and its role's `CREATEROLE` and `CREATEDB` (stated above), whether a `remote` Postgres
  needs anything prepared in it before the civilization's first start, such as the database its URL names, was not
  checked.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
