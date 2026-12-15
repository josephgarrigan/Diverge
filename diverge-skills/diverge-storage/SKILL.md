---
name: diverge-storage
description: Storage in Diverge through the `diverge` CLI — volumes (`diverge run volumes create|get|list|edit|delete|stat|tag|untag|filetree|download|upload|transfer`; modes persistent/ephemeral/read_only, sizes in bytes and the provider's 4 MiB floor, stored vs fixed volumes, mounting a volume into an agent or tool as a volume mount or a FUSE mount, what the provider's volume capabilities mean, `held` and `in_use` answers), and postgres (`diverge run postgres get|list` and `diverge run postgres compartments list|get|tag|untag|create|connect|delete`; the one Postgres server the daemon serves, each compartment a database of its own on it, the three compartments every container reaches, one per scope `instance`, `template` or `image`, the owner `admin` and the roles a program makes in a compartment and grants rights to, computing a role's real name with `role_name`, which of them are shared, how each is removed, listing open container connections). Load it when you create or resize a volume, put files into or take files out of a volume, mount storage into a container, debug a start error about a volume, or need to know where a container's database is.
---

# Diverge storage: volumes, postgres

Two kinds of state outlive a container:

- A **volume** is a directory a *provider* keeps on its disk, mounted into containers. It belongs to
  the provider, is named by `{provider, name}`, and outlives every container and connection.
- **Postgres** is the one Postgres server the *daemon* serves into its containers. Each container
  reaches three compartments on it with no credential: its own, its template's and its image's. Each
  compartment is a database of its own.

Every command is `diverge run <family> <leaf> [BODY]`, the body one JSON object. `request-schema` and
`response-schema` beneath any leaf print the exact shapes and dial nothing. Global flags
(`--daemon`, `--account`, `--jq`, `--timeout`) go right after `run`. Every body also accepts `relay`
(see `diverge-daemons`). Every leaf can answer `"forbidden"` (no grant; see `diverge-access`) and
`{"error":…}`.

Two shapes recur:

```json
{"issuer": "https://identity.diverge.network", "subject": "ronald.provider"}                               // a provider's identity
{"provider": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"}, "name": "data"}  // a volume reference
```

Get a provider's identity from `diverge run providers list` (see `diverge-daemons`). Paths inside a
volume or a container are **arrays of components** (`["site","index.html"]`), never strings; no
component is empty, `.` or `..`, or holds `/`.

---

# Volumes

## What a volume is

- **Stored volume** — one a client created. On the provider it is an ext4 filesystem in a sparse
  image file; its size is *reserved*, not taken. It can be resized, re-moded and deleted.
- **Provided volume** — one the provider provides as it is, which no client made. A list shows it
  with `"provided": true` (the member is absent on any other volume). Its size and mode cannot be
  edited and it cannot be deleted: `volumes edit` and `volumes delete` answer `"provided"`, and
  asking again changes nothing. Everything else works as on any volume: mount it, FUSE serve it,
  read, write, stat and tag it. On our own provider these are the directories its configuration
  names (`diverge provider volumes fixed`); it may list one only to some identities.
- **Whether a provider creates volumes** is its capability, per mode: `create` in the mode's object
  (see "What the provider's capabilities mean"). A provider may keep volumes of a mode and create
  none; `volumes create` is then answered `unsupported` without the provider being asked. Our own
  provider creates volumes only if its configuration has `volumes.stores`.

**Mode** is a fact of the volume, set at create and changed only by an edit:

| mode | what a container's writes become | who may hold it at once (at most) |
|---|---|---|
| `persistent` | kept in the volume | any number of running containers sharing one filesystem, **or** one FUSE serve; never both |
| `ephemeral` | discarded with the container; every container starts from the volume as it is | any number of containers and FUSE serves |
| `read_only` | refused inside the container | any number of containers and FUSE serves |

Uploads at rest land in all three modes; the mode governs containers, not `volumes upload`.

**Size** is `bytes`. The provider refuses fewer than **4 MiB (4194304)**: less cannot hold the
filesystem's journal. A too-small size comes back as `{"error":…}`.

**At rest, or held.** A volume is read, written, walked, resized and deleted only *at rest*. While a
running container has it, or while a download, upload, transfer or FUSE serve is on it, those requests
answer `"held"`: wait and ask again. Agents are stopped after the daemon's `idle_seconds` (default 10) of
disuse, so a volume an idle agent mounted frees itself shortly.

## Create

When: before the first agent or tool that needs disk state.

```bash
diverge run volumes create '{
  "provider": {"issuer":"https://identity.diverge.network","subject":"ronald.provider"},
  "name": "data", "bytes": 1073741824, "mode": "persistent"}'
```

All four members are required. `name` is the handle forever (it cannot be renamed): one path
component, not starting with `.`, with no `/`, `\` or NUL, and not a fixed volume's name.

| answer | meaning |
|---|---|
| `"created"` | the volume exists and a list shows it |
| `"no_provider"` | no provider on record has that identity |
| `"exists"` | that provider already lists a volume of the name; nothing changed |
| `"insufficient_capacity"` | the provider cannot reserve that many bytes; ask smaller |
| `"unsupported"` | the provider keeps no volumes, or creates none of that mode (the mode's `create` is not among its capabilities); ask another provider |
| `{"error":…}` | could not ask (provider not connected) or the provider refused (bad name, under 4 MiB) |

Grant: `{"volumes":["create"]}`.

## Get, list, stat

```bash
diverge run volumes get '{"volume":{"provider":{…},"name":"data"}}'
diverge run volumes list                                   # every volume the grants reach
diverge run volumes list '{"modes":["persistent"],"mounted":false,"count":20}'
diverge run volumes list --watch '{"all_tags":["prod"]}'   # keep the stream open
diverge run volumes stat '{"volume":{"provider":{…},"name":"data"}}'
```

A volume as `get` (`{"found":{…}}`) and `list` (`{"added":{…}}`) report it:

```json
{"provider":{"issuer":"…","subject":"ronald.provider"},"name":"data","bytes":1073741824,"mode":"persistent",
 "created":"2026-11-10T09:00:00Z",
 "agents":[{"template":"…","index":0,"name":"worker"}],
 "tools":[{"template":"…","owner":"template"}],"tags":["prod"]}
```

`agents` and `tools` are the records that name the volume in their mounts, running or not (absent
when empty; a tool is `{"template":"<tool template id>","owner":…}`, and names what its tool template
names). There is no creator: a volume is the provider's.

`list` filter members, all optional: `providers` (identities), `names`, `modes`, `mounted`
(true/false: whether any agent or tool names it in its mounts), `all_tags`, `any_tags`,
`created_from`, `created_to` (RFC 3339), and `count` (a cap). It prints one `{"added":…}` per volume,
provider by provider and by name, then `"listed"`, and ends; with `--watch` it stays open and prints
`{"added":…}`, `{"changed":…}`, `{"removed":…}` as things change. Only volumes of **connected**
providers appear: a provider on record but not connected contributes nothing.

`stat` walks the volume (so it needs the volume at rest) and answers what a listing leaves out:
`{"stat":{"bytes_used":123456,"dirhash":"h1:…"}}` — bytes in use and a content hash (Go's `dirhash`
`h1:` form; equal hashes mean equal content). Other answers: `"not_found"`, `"held"`.

Grants: `get`, `list`, `stat` actions over the volume.

## Edit (size, mode)

```bash
diverge run volumes edit '{"volume":{"provider":{…},"name":"data"},
  "patch":[{"op":"replace","path":"/bytes","value":2147483648}]}'
diverge run volumes edit '{"volume":{…},"patch":[{"op":"replace","path":"/mode","value":"read_only"}]}'
```

`patch` is a JSON Patch (RFC 6902) applied to the document `{"bytes":…,"mode":…}`; those two members
are the whole of what can change. Both in one patch are one edit: a size the provider refuses changes
the mode no more than the size. An empty patch, or one that changes nothing, is `"edited"` with
nothing asked.

| answer | meaning |
|---|---|
| `"edited"` | the volume is as the patch states |
| `"not_found"` | no such volume |
| `"insufficient_capacity"` | the provider cannot reserve that many bytes |
| `"content_too_large"` | the volume holds more than the smaller size asked |
| `"held"` | a running container has it, or a download/upload/transfer is on it |
| `"provided"` | the provider provides this volume as it is (`"provided": true` in a list): its size and mode are not edited, ever |
| `{"error":…}` | a patch that does not apply, under 4 MiB, a provider failure |

Changing the mode changes what every existing mount of the volume means: a mount states the mode it
expects, and a mismatch is a start error (see mounting). Grant: `edit`.

## Delete

```bash
diverge run volumes delete '{"volume":{"provider":{…},"name":"data"}}'
```

Irreversible: the content is gone. Answers: `"deleted"`, `"not_found"`, `"in_use"`, `"forbidden"`,
`{"error":…}`. **`in_use`** means some agent or tool of the daemon's names the volume in its mounts —
whether or not it is running — or an agent template or tool template names it, whether or not anything
was made from that template, or a download, upload, transfer or FUSE serve is on it now. Find the mounters with
`volumes get` (`agents`, `tools`), take the volume out of an agent's own mounts (an edit of the agent)
or delete the agent, and ask again. A template's mounts cannot be edited: a volume a template names is freed
only by deleting the template (`volumes get` does not list templates; look in the template lists). A
tool's mounts are its tool template's: a volume a tool names is freed only by deleting that tool template,
which is possible once no agent has a tool of it. A tool template that an agent's image declared stays on
the daemon until you delete it, and holds its volumes until then. To get space back and keep the name,
delete and create. Grant: `delete`.

## Tag, untag

```bash
diverge run volumes tag   '{"volume":{…},"tags":["prod","team-a"]}'     # "tagged"
diverge run volumes untag '{"volume":{…},"tags":["team-a"]}'            # "untagged"
```

Tags are the daemon's, kept beside the provider's listing and dropped when the provider stops listing
the volume. Tagging a tag already there, or removing one not there, is not a failure. Tags are what
grants narrow by (`within`), so tag volumes you want to delegate. Answers also include `"not_found"`.
Grant: the tagging shape, `{"volumes":{"actions":["tag","untag"],"within":"any","tags":"any"}}`.

## Files on a volume: filetree, download, upload, transfer

All four need the volume **at rest** (`"held"` otherwise) and hold it for their length.

```bash
# what is in it: one snapshot of the tree (path [] is the whole volume)
diverge run volumes filetree '{"volume":{…},"path":[]}'
diverge run volumes filetree '{"volume":{…},"path":["site"]}'

# a file or a directory out of it, to a local path
diverge run volumes download --path ./index.html '{"volume":{…},"path":["site","index.html"]}'
diverge run volumes download --path ./backup     '{"volume":{…},"path":[]}'

# one local file in, at a path
diverge run volumes upload --path ./config.json '{"kind":"file","volume":{…},"path":["etc","config.json"]}'

# several files of a local directory in, under a path ([] is the volume's root)
diverge run volumes upload --path ./site '{"kind":"directory","volume":{…},"path":["site"],
  "files":["index.html","css/main.css"]}'

# copy from the volume into an agent, a tool or a volume; bytes never reach you
diverge run volumes transfer '{"volume":{…},"path":["site"],"to":{"agent":{"name":"worker"},"path":["srv","site"]}}'
diverge run volumes transfer '{"volume":{…},"path":["site"],"to":{"volume":{"provider":{…},"name":"backup"},"path":["site"]}}'
```

- **filetree** answers `{"tree":[…]}`: nodes with `type` `file` (`name`, `size`, times), `directory`
  (`name`, `children`) or `symlink` (`name`, `path`). `"not_directory"` when a file is at the path;
  `"not_found"` when nothing is. It is a snapshot; nothing is watched.
- **download** `--path` is required: the local file a file download is written to, or the local
  directory a directory download is written under (parents made). It prints one
  `{"path":[…],"bytes":N}` per file written, or `"not_found"` / `"held"`. A directory with no file
  prints nothing.
- **upload** `--path` is required: the local file, or the local directory each name in `files` is
  read under. `files` are `/`-separated paths relative to that directory, at least one, none twice;
  **the CLI uploads only the files you list**, it does not walk the directory. Each file lands whole,
  parents made, replacing what was at its path and touching nothing else. Answers `"uploaded"`,
  `"not_found"`, `"held"`.
- **transfer** `to` is exactly one of `{"agent":…,"path":[…]}`,
  `{"tool":{"template":…,"owner":…},"path":[…]}`, `{"volume":…,"path":[…]}`; the destination
  `path` has at least one component. A file lands at `path`; a directory lands *as* `path`, nothing
  already there removed. An agent that is not running is started for the copy and
  stopped after. A tool is a destination only while it runs: one that does not answers
  `"no_destination"`, and nothing is started for it. Answers `"transferred"`, `"not_found"`,
  `"no_destination"`, `"held"` (either end).

Grants: `filetree`, `download`, `upload`, `transfer` over the source volume; a transfer's
destination is judged by its own grant (`upload` over a destination volume).

## Mounting a volume into an agent or a tool

Mounts are stated in two places. A **template** may name a provider and mounts, which every agent or
tool made from it gets and which never change. The **create** of an agent (or a later edit) adds
its own beside them. **A tool has no create and no edit: every mount into a tool comes from its tool
template**, and a different mount is a different template, so a different tool. Naming a volume in a mount
takes the `mount` grant over it, wherever a request names it; a tool template that an agent's image
declares is asked no grant. Two ways:

1. **Volume mount** — the container runs on the volume's provider and the volume is mounted directly.
   On a create, when the template names no provider:

   ```json
   {"template":"<id>","name":"worker",
    "provider":{"issuer":"…","subject":"ronald.provider"},
    "volume_mounts":[{"volume_name":"data","volume_relative_path":[],
                      "volume_mode":"persistent","container_path":["data"]}]}
   ```

   On a template the two are one member: `"provider":{"identity":{…},"volume_mounts":[…]}`.

2. **FUSE mount** — a file or a directory of *any* provider's volume, served live across the daemon:

   ```json
   {"template":"<id>","name":"worker",
    "fuse_directory_mounts":[{"provider":{"issuer":"…","subject":"ronald.provider"},"volume_name":"creds",
        "volume_relative_path":[],"volume_mode":"persistent","container_path":["root",".config","tool"]}],
    "fuse_file_mounts":[{"provider":{…},"volume_name":"creds","volume_relative_path":["token.json"],
        "volume_mode":"ephemeral","overlay_disk":16777216,"container_path":["etc","token.json"]}]}
   ```

Key rules: `volume_mode` must equal the volume's actual mode or the start fails; `overlay_disk` is
required for an `ephemeral` FUSE mount and forbidden otherwise; no mount path may be the root or lie
inside another mount; a persistent volume cannot be FUSE-served while a container mounts it or
another serve holds it; a FUSE mount with `"daemon":"<record id>"` reaches a volume on another daemon,
judged here only by `relay` over that record; a FUSE mount whose serve is lost ends the run
(`mount_lost`). Full rules, the capability flags and every start error are in
[references/mounting.md](references/mounting.md). The agent create and edit commands are in
`diverge-agents`; tool templates are in `diverge-tools`.

---

# Postgres

The daemon serves exactly **one** Postgres server into its containers, and keeps its own records on
it too. Which server is the daemon's `postgres` setting (`diverge daemon postgres get`: `local`, a
Postgres the daemon runs beside itself, the default; or `remote`, one it dials), read at start.
Nothing on the wire changes it; see `diverge-config`.

What a container sees: its own proxy listens for Postgres on three loopback ports, one per **scope**,
**no password**. The **port** the driver dials picks the scope: `81` is `instance`, `82` is
`template`, `83` is `image`. The **user** picks the role (see Roles below): `admin` is the owner.
The URL has no path; a database name the driver sends anyway is read by no one. The daemon
authenticates toward the real database for it.

```
postgres://admin@127.0.0.1:81?sslmode=disable
postgres://admin@127.0.0.1:82?sslmode=disable
postgres://admin@127.0.0.1:83?sslmode=disable
```

Each scope reaches one **compartment**: a Postgres database on the daemon's server, its owner role,
and any roles of its own the program makes. The database and the owner role share the compartment's
name, `d` and 25 base-36 characters, which the daemon and the program both compute from the
compartment (see Roles below).

- The owner owns its database, every schema and every object in it, including the `public` schema.
  Unqualified names land in `public` (the default search path).
- Inside its database the owner may create schemas of its own, and extensions Postgres marks
  trusted (`CREATE EXTENSION` of a trusted extension).
- Only the compartment's own roles connect to the database. A connection reaches its one
  compartment's database and no other, so another compartment's tables cannot be reached at all.

Which compartment each scope reaches:

| container | `instance` | `template` | `image` |
|---|---|---|---|
| an agent | that agent's own | every agent's of the same agent template | every agent's of the same image digest |
| a tool an agent owns (its image's `scope` is `instance`) | that tool's own: that agent's, for that tool template | every tool's of the same tool template, under whatever owner | every tool's of the same image digest |
| a tool that is nobody's in particular (owner `"template"`; its image's `scope` is `template`) | **none**: the connection is refused | the same | the same |

- One connection reaches exactly one compartment. A program may hold any number of connections to
  each, so a pool per scope is the ordinary case. No single query reaches two compartments.
- A connection to port `81` from a tool whose owner is `"template"`, which runs for no one agent, is
  refused with Postgres's own error for a database that does not exist (SQLSTATE `3D000`). A wrong
  name in the URL changes nothing: the port alone decides.
- A compartment is made by the first connection to it (or by `postgres compartments create`): its
  record, its role and its database together. Before that it does not exist: it is not listed and cannot be tagged or deleted. A
  container that never opens a connection to one of its three leaves that one unmade, and a connection
  makes only the one compartment its port reaches.
- A program built with the Rust SDK asks for the owner's URL with
  `client.postgres_url(Scope::Instance)` (or `Template`, `Image`), and for a role's with
  `client.postgres_url_as(Scope::Instance, "reader")`.

## Roles

The user of a connection names its role in the compartment. `admin` is the **owner**. Any other user
is a **role of the compartment's own**, which the program makes and the owner gives rights:

```
postgres://reader@127.0.0.1:82?sslmode=disable
```

- **Names**: 1 to 36 bytes, only `a`-`z`, `0`-`9` and `_`. `diverge` is an ordinary name like any
  other. No user, or a user that breaks these rules, is refused with Postgres's `ErrorResponse`,
  SQLSTATE `28000`, and the connection closes.
- **Made by its first connection.** A role that does not exist yet is made when a connection first
  names it. Many connections of one new role at once all succeed; the role is made once.
- **Connect, and nothing else.** A new role can connect and that is all: it reads nothing and creates
  nothing until the owner grants it rights, with ordinary `GRANT`, `REVOKE` and row-level security.
- **Its name in Postgres** is not the user. The owner's real name is the compartment's name, and a
  role `reader`'s is the compartment's name, `_`, and `reader`. A `GRANT ... TO` and a row-level
  security policy's `TO` need that real name. Compute it from what the program was registered with
  (the body of its `POST /register`) with the SDK's `role_name(registered, scope, role)`:

  ```rust
  use diverge_sdk::container_proxy::inside::{role_name, Scope};

  // registered: the register request the program's server was handed.
  let reader = role_name(&registered, Scope::Template, "reader")?;   // "d…_reader"
  let owner = role_name(&registered, Scope::Template, "admin")?;     // "d…", the owner
  sql.execute(&format!("GRANT SELECT ON ALL TABLES IN SCHEMA reports TO {reader}"), &[]).await?;
  ```

  In the JS SDK it is `await roleName(registered, "template", "reader")`. The name is only `a`-`z`,
  `0`-`9` and `_`, so it goes into SQL unquoted. It fails for scope `instance` in a tool
  whose owner is `template` (that tool has no `instance` compartment), and for a user the role rules
  refuse.

  The compartment's name is `d` and 25 base-36 digits: the first 16 bytes of the SHA-256 of the
  compartment's JSON form (keys sorted, compact) as one 128-bit number, zeros leading. Its JSON form is
  built from the registration's `template`, `index` (an agent) or `owner` (a tool), `kind` (`agent` or `tool`) and image `digest`, exactly as
  the `postgres compartments` forms below write it, an agent always by template and index. The SDK
  function is that computation; there is no need to write it by hand.

  As an aside, inside a session of the compartment the same name is
  `current_database() || '_' || 'reader'`, so SQL alone can grant with a `DO` block:

  ```sql
  DO $$
  BEGIN
    EXECUTE format('GRANT SELECT ON ALL TABLES IN SCHEMA reports TO %I',
                   current_database() || '_reader');
  END
  $$;
  ```

- **Connect once before granting.** A grant needs the role to exist, so the program opens one
  connection as the role (and closes it) before the owner grants to it.
- **Removal**: a compartment's roles stay until the compartment is removed, and go with it.

How each compartment goes away:

| compartment | removed |
|---|---|
| an agent's `instance` | with the agent's delete |
| an agent's `template` | with the agent template's delete |
| a tool's `instance` | with the tool: when nothing has the tool any more (no agent declares or lists it and no `tools connect` is open on it), or with the delete of the agent that owns it. **A tool you take from its agent loses this database at once** |
| a tool template's `template` | **only** with the tool template's delete (`tools templates delete`). It stays while the tools made from the template come and go, and no `postgres compartments delete` removes it |
| an `image` | only by `postgres compartments delete`. An agent's image: only while no existing agent template contains the digest. A tool's image: only while no existing tool template contains the digest |

Removing a compartment drops its database with everything in it (every schema, table and extension),
then its roles, the owner and every role of its own. It cannot be undone.

## `postgres get`: which database

```bash
diverge run postgres get        # {"mode":{"kind":"local"}}  or  {"mode":{"kind":"remote","url":"postgres://user@host:5432/db"}}
```

The body is `{}`. A remote URL is answered with its password taken out. Grant: `{"postgres":["get"]}`.

## `postgres list`: open container connections

```bash
diverge run postgres list
diverge run postgres list --watch
```

One line per connection a container holds open through the database now, oldest first, then
`"listed"`:

```json
{"added":{"id":17,"container":{"agent":{"template":"…","index":0}},"opened":"2026-11-10T09:01:02Z"}}
```

`container` is `{"agent":{"template":…,"index":…}}` or `{"tool":{"template":…,"owner":…}}`.
`compartment` is which of the container's three the
connection reaches, in the form below. A container holding a pool is listed once per connection,
told apart by `id`. There is no filter and no count. With `--watch`, connections are printed as
`{"added":…}` when they open and `{"removed":…}` when they close. Use it to see which containers are
actually using their database. Grant: `{"postgres":["list"]}`.

## `postgres compartments`: list, get, tag, untag, create, connect, delete

A compartment is named by one JSON object, its one member saying which of the three it is:

| form | names |
|---|---|
| `{"instance":{"agent":<agent>}}` | an agent's own. `<agent>` is `{"name":…}` or `{"template":…,"index":…}` |
| `{"instance":{"tool":{"template":"<tool template id>","owner":{"agent":<agent>}}}}` | a tool's own. Only a tool an agent owns has one: a tool whose owner is `"template"` has no `instance` compartment |
| `{"template":{"kind":"agent"\|"tool","template":"<id>"}}` | a template's: an agent template's or a tool template's |
| `{"image":{"digest":"sha256:…"}}` | an image's |

The daemon always answers an agent by template and index, a tool's owning agent included. A list filter and a grant's
`within` match that form only.

```bash
diverge run postgres compartments list                              # {"added":…}… "listed"
diverge run postgres compartments list '{"deletable":true}'         # what a delete would be allowed for now
diverge run postgres compartments list '{"scopes":["image"]}' --watch
diverge run postgres compartments get '{"compartment":{"image":{"digest":"sha256:…"}}}'
diverge run postgres compartments tag '{"compartment":{"template":{"kind":"tool","template":"<id>"}},"tags":["keep"]}'
diverge run postgres compartments untag '{"compartment":{"instance":{"agent":{"name":"echo"}}},"tags":["keep"]}'
diverge run postgres compartments delete '{"compartment":{"image":{"digest":"sha256:…"}}}'
```

### Reaching a compartment from outside its container: `create`, `connect`

For working on the data itself, such as moving what an old compartment holds into a new one.

```bash
# Make a compartment before any connection has. -> "created" | "exists" | "not_found" | "forbidden" | {"error":…}
diverge run postgres compartments create '{"compartment":{"instance":{"agent":{"name":"echo"}}}}'

# Run SQL in a compartment, as its owner, and print what it returns.
diverge run postgres compartments connect '{"compartment":{"instance":{"agent":{"name":"echo"}}}}' \
  --sql 'SELECT id, name FROM notes ORDER BY id'
# {"row":{"id":"1","name":"first"}}
# {"row":{"id":"2","name":null}}
# {"done":"SELECT 2"}
```

- `create` answers `"not_found"` where there is nothing to make it for: no such agent, tool
  or template, or an image no template contains. `"exists"` changes nothing.
- `connect` makes the compartment if it is not there yet, and reaches one that is on record even where its
  agent, tool or template is gone.
- `connect` runs one `--sql`, which may hold several statements separated by `;`. It prints one line per
  row (`{"row":{<column>:<text or null>}}`, every value as text), `{"done":"<tag>"}` per statement,
  `{"notice":{…}}`, and `{"error":{"severity":…,"code":"<SQLSTATE>","message":…}}` for a statement that
  failed. Then it ends. It is not an interactive session.
- The owner owns its own database and nothing else: a `connect` reads and writes that one compartment only.
- A `delete` of the compartment answers `"in_use"` while a `connect` is open on it.

One list item:

```json
{"added":{"compartment":{"image":{"digest":"sha256:…"}},"kind":"agent","created":"2026-11-25T09:01:02Z","deletable":false,"connections":2}}
```

| member | meaning |
|---|---|
| `compartment` | which one, in the form above |
| `kind` | `"agent"` or `"tool"`: what kind of container it is of. For an `image`, the `type` its image's `DIVERGE.md` states |
| `tags` | absent when empty |
| `created` | since when it is on record |
| `deletable` | whether `delete` would be allowed now, connections apart. Always `false` for the compartments that go with an agent, a tool or their template |
| `connections` | how many connections containers hold through it now |

List filter, all optional; a list matches any one of its items:

| member | matches |
|---|---|
| `compartments` | exactly these, each in the answered form |
| `scopes` | `"instance"`, `"template"`, `"image"` |
| `kinds` | `"agent"`, `"tool"` |
| `templates` | template ids: a `template` compartment's own, an agent's `instance`'s agent template, a tool's `instance`'s tool template |
| `images` | image digests: an `image` compartment's own |
| `deletable` | `true` or `false` |
| `all_tags`, `any_tags` | tags |
| `created_from`, `created_to` | inclusive RFC 3339 bounds |
| `count` | keep to the first N that match |

Answers:

| leaf | answers |
|---|---|
| `list` | `{"added":<item>}`…, `"listed"`; with `--watch` also `{"changed":…}`, `{"removed":…}` |
| `get` | `{"found":<item>}`, `"not_found"` |
| `tag` | `"tagged"`, `"not_found"` |
| `untag` | `"untagged"`, `"not_found"` |
| `delete` | `"deleted"`, `"not_found"`, `"not_deletable"`, `"in_use"` |

- **Only an `image` compartment is ever deleted by this command.** An `instance` compartment goes with its
  agent or its tool, and a `template` compartment with its template: both always answer `"not_deletable"`.
- `"not_deletable"`: the compartment goes with what it is of, or what keeps it is still there (a
  template that contains the image). Nothing changed.
- `"in_use"`: a container holds a connection through it.
  Nothing changed. Wait for the container to stop and retry. A tool stays up until nothing holds it
  for `idle_seconds`, and an agent that has it holds an eager one (see `diverge-tools`).
- To empty a tool template's `template` compartment, take the tool from every agent that has it, then
  `diverge run tools templates delete '{"id":"<id>"}'`. An agent that comes to have the same template
  again gets a new tool with new, empty compartments.

Grants: `{"postgres_compartments":{"actions":["get","list","delete","create","connect"],"within":…}}` and
the tagging shape, `{"postgres_compartments":{"actions":["tag","untag"],"within":"any","tags":"any"}}`.
`connect` is full read and write of a compartment's data: grant it narrowly. A compartment not made yet
has no tags, so a grant that reaches by tag alone allows no `create`.

---

## Grants at a glance

| family | make (bare array) | over actions (`{"actions":[…],"within":…}`) | tagging |
|---|---|---|---|
| `volumes` | `create` | `get`, `list`, `delete`, `edit`, `stat`, `download`, `upload`, `transfer`, `filetree`, `mount`, `fuse_serve` | `tag`, `untag` |
| `postgres` | — | bare array: `get`, `list` | — |
| `postgres_compartments` | — | `get`, `list`, `delete`, `create`, `connect` | `tag`, `untag` |

`mount` (volumes) is not a command: it is what naming a volume in a mount takes. `fuse_serve` (volumes) is what **another daemon's account** holds here
so that its containers can FUSE-mount the volume; `diverge run volumes fuse-serve` exists only for its
schemas, and the CLI refuses to put the request. Admins hold everything. Shapes, `within` and diagnosing
`forbidden` are in `diverge-access`.

## Not verified

- No request was run live while writing this (the daemon was down); answers are from the SDK's
  response types, the daemon's handlers and the CLI's `response-schema`.
- The largest size a volume may have (a resize refuses sizes whose 4 KiB block count exceeds 32
  bits, about 16 TiB; whether create applies the same bound was not traced).

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
