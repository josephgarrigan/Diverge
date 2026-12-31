# Every setting

Every setting of the four programs, with its default and what it means. Each is read with `get` and changed
with the command shown in the `diverge-config` skill; nothing here is changed any other way. Byte sizes are
plain integers in BYTES.

Contents: [the civilization](#the-civilization) · [the provider](#the-provider) · [the CLI](#the-cli) ·
[the viewer](#the-viewer)

---

## The civilization

Read once, when the civilization starts. Commands: `diverge civilization <setting> …`.

| Setting | Default | Meaning |
|---|---|---|
| `port` | `14980` | TCP port the civilization accepts clients, providers and other civilizations on: a WebSocket upgrade at any path, on every interface. One above a provider's, so the two do not contend on one host. |
| `identity` | none | `{issuer, subject}`: who the civilization is. The one identity whose token it presents on every connection, those it accepts and those it makes. It must be signed in, under the civilization's root or in its database. **With none, the civilization completes no handshake.** It is not a list of trusted issuers: whom the civilization admits is its administrators, its accounts and its providers' records. |
| `filesystem_identities` | `true` | Whether the civilization uses the identities signed in under its root (`diverge identities login`) besides those in its database (`diverge run identities login`). Those in its database are always used, and first. `false`: the ones under the root are neither used nor listed. |
| `admins` | none | List of `{issuer, subject}`: the accounts that may do everything, whatever authorizer they name, each made an account at the start if it is none. A fresh civilization has these accounts alone, and they make the others. One taken out of the list stays an account, with the authorizer it names: `"none"`, by which it may do nothing, for one the civilization made itself. |
| `postgres` | `local`, 8192 connections | The database the civilization keeps its records in. `local`: a Postgres the civilization runs itself, with `max_connections` (every container connection is one, so it is sized for many containers). `remote`: one it dials, by `url` (`postgres://user@host:port/database`, no password in it) and an optional `password`; it must be Postgres 16 or newer, its role must hold `CREATEROLE` and `CREATEDB` (or be a superuser), and it serves this civilization alone (two civilizations on one server are not supported). Every compartment is a database and its roles that the civilization makes on that server. Another database is another set of records. |
| `idle_seconds` | `10` | How long a container, an agent's or a tool's, may go unused before the civilization ends its run. The clock does not run while anything holds the container, and starts over when the last hold lets go and on every use. The record stays, and the next use starts the container again. |
| `connections min` | `1` | The fewest connections the civilization keeps open to one peer, whether or not anything uses them. A peer is an enabled provider on record, or a remote civilization whose record has an address. `1` or more. The civilization opens none to a provider that dials it. |
| `connections max` | `128` | The most connections the civilization opens to one peer. `1` or more. One set below `min` is no error and means `min`: exactly that many connections. |
| `connections frames_in`, `connections frames_out` | `128` each | How many frames one connection takes in, and how many it sends out, in one second before it counts as full. **A target, not a limit**: nothing is refused, delayed or cut off for being over it, and what the civilization opens next goes on another connection. `1` or more. |
| `connections bytes_in`, `connections bytes_out` | `125000` each (one megabit a second) | The same, in bytes as they are on the wire. `1` or more. |

Which providers the civilization works with and which other civilizations it reaches are not civilization settings. They are
records, added with `diverge run providers add` and `diverge run civilizations add` while the civilization runs (skill
`diverge-civilizations`).

---

## The provider

Read once, when the provider starts. Commands: `diverge provider <setting> …`.

| Setting | Default | Meaning |
|---|---|---|
| `port` | `14979` | TCP port the provider accepts peers on: a WebSocket upgrade at any path, on every interface. |
| `identity` | none | `{issuer, subject}`: who the provider is. The one identity whose token it presents in every handshake. It must be signed in under the provider's root. **With none, the provider completes no handshake.** |
| `incoming` | none | List of `{issuer, subject}`: the identities that may dial the provider. A peer whose verified identity is not listed is closed in the handshake. **With none, nobody dials in.** A civilization that dials this provider must be listed. |
| `outgoing` | none | Peers the provider dials itself and keeps redialling, for a provider that cannot be dialled. Each is an `address` (`host:port`, or a URL with its own scheme) and the `{issuer, subject}` that must answer there. |

### podman

Used only by a provider with containers or images enabled. A provider with neither runs no podman and needs
none installed. A provider that uses podman needs podman 6.0.0 or later, and does not start with an earlier
one or with one whose version it cannot read.

| Setting | Default | Meaning |
|---|---|---|
| `podman registries` | `registry.diverge.network`, `docker.io`, `ghcr.io`, `quay.io` | The registries the provider pulls from when an image's references name them. Each is a host: what a reference names before its first `/`; no scheme, no path; a port is allowed. The provider holds no credential for any, so only public images are pulled. A reference naming an unlisted registry is ignored. The civilization refuses a run unless at least one of the image's references names a listed registry. |
| `podman storage_path` | inside the config root | Where podman's data is kept: on Linux its image store, on macOS and Windows the `diverge-provider` machine. On Linux its filesystem must support project quotas (XFS `pquota`, or ext4 with project quota) or every container run fails. Changing it moves the data. |
| `podman image_cache_disk` | `34359738368` (32 GiB) | The most podman's image cache may hold. The provider removes images no running container uses, least recently run first, except images labelled `diverge.network/keep`. An image larger than this cannot be pulled. |

### containers (off by default)

| Setting | Default | Meaning |
|---|---|---|
| `containers` | disabled | Whether the provider runs containers. Disabled, every agent and tool run is refused as unsupported. |
| `containers container_overlay_disk` | `34359738368` (32 GiB) | The room containers write into, reserved up front: every running container's `disk`. A run that would take the total past it is refused. |
| `containers memory` | `8589934592` (8 GiB) | The sum of every running container's `memory` never exceeds it; a run that would is refused. On macOS the podman machine is given exactly this much. |
| `containers memory_usage` | `true` | Whether the provider says how much memory a running container is using. It is measured only when a caller asks. Off, the ask is answered unsupported. |
| `containers disk_usage` | `true` | Whether the provider says how much a running container has written to its own disk (not its image). It is measured only when a caller asks, and takes longer the more the container has written. Off, the ask is answered unsupported. |

### images (off by default)

| Setting | Default | Meaning |
|---|---|---|
| `images` | disabled | Whether the provider keeps a Store: the images clients push to it. Disabled, a push is refused, a listing is empty, and an image comes only from podman's cache, a listed registry, or the caller. |
| `images path` | inside the config root | Where the Store is kept. Changing it moves the Store. |
| `images capacity` | `34359738368` (32 GiB) | The most the Store may hold, every piece counted once. A push that would pass it is refused as insufficient capacity. Nothing a client owns is ever evicted. |

### expose (off by default)

| Setting | Default | Meaning |
|---|---|---|
| `expose` | disabled | Whether the provider serves a tool's frontend or API to the public, for the identities connected to it. Disabled, it serves none, and exposing through it is answered unsupported. |
| `expose url` | `http://localhost` | The address that reaches `expose port` from outside: `http` or `https`, with a host, with no user, query or fragment, and with no trailing slash. An exposed tool is reached at `<url>/<a part per identity>/<path>`. The default only suits use from the provider's own host. |
| `expose port` | `80` | The port exposures are served on, in plain HTTP. TLS is the operator's to put in front. Not the provider's own port. Port 80 may need elevated rights on some systems. |

---

## The CLI

Read by every CLI command. Commands: `diverge cli civilizations …`, `diverge cli default …`.

| Setting | Default | Meaning |
|---|---|---|
| `civilizations` | one, named `local` | The civilizations the CLI may dial, each with a name of the CLI's own (`--civilization <name>`). |
| `default` | `local` | Which civilization is dialled when a command names none. |
| a civilization's `address` | `ws://127.0.0.1:14980/` for `local` | Where the civilization is dialled: a WebSocket URL, or a `host:port`. |
| a civilization's `accounts` | none | The identities the CLI may dial that civilization as, each with a name of the CLI's own (`--account <name>`) and an `{issuer, subject}` signed in under this root. The identity must be an administrator or an account of that civilization. |
| a civilization's `default` | none | Which of its accounts is used when a command names none. With none, every `run` must pass `--account`. |
| a civilization's `identity` | none | `{issuer, subject}`: the civilization's **own** identity. Stated, the CLI connects only if that identity answers and proves its key. Unset, whichever identity answers with a valid token and key is accepted. |

The names (`local`, `me`) are the CLI's own labels. They are not the civilization's account names; the civilization knows
an account only by its identity.

---

## The viewer

Read once, when the viewer starts. Commands: `diverge viewer port|redial|civilizations|default …`.

| Setting | Default | Meaning |
|---|---|---|
| `port` | `14981` | The port the viewer hears its stop on, on this host only: how `diverge viewer stop` reaches it. One above a civilization's. |
| `redial` | `5` | `never`, or a whole number of seconds (at least `1`) the viewer waits before dialling again after a connection ends or a dial fails. |
| `civilizations` | one, named `local` | The civilizations the viewer may dial, each with a name (`diverge viewer start --civilization <name>`). The viewer's own list, apart from the CLI's. |
| `default` | `local` | Which civilization a start dials when it names none. |
| a civilization's `address` | `ws://127.0.0.1:14980/` for `local` | Where the civilization is dialled: a WebSocket URL, or a `host:port`. |
| a civilization's `accounts` | none | The identities the viewer may dial that civilization as, each with a name (`--account <name>`) and an `{issuer, subject}` signed in under this root. The identity must be an administrator or an account of that civilization. What the viewer shows is what that account may see. |
| a civilization's `default` | none | Which of its accounts a start uses when it names none. **With none, a start must pass `--account`, or the viewer does not start.** |
| a civilization's `identity` | none | `{issuer, subject}`: the civilization's **own** identity. Stated, the viewer connects only if that identity answers and proves its key. Unset, whichever identity answers is accepted. |
