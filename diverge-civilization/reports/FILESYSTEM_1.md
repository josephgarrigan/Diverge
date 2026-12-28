# The filesystem under `.diverge/`: provider, civilization, postgres

Written 2026-10-08; revised 2026-10-13, when each program took its
own document. From the code as it stands in `diverge-provider`,
`diverge-civilization`, `diverge-postgres` and `diverge-cli`.
Every path below is relative to one root, written `<root>`, and every
file and directory is named as the code names it. Nothing here has been observed on a live
host; the three programs have never been run.

## 1. The root, one document per program, and the directories under it

Every Diverge program finds ONE root, the same way, each through its
own `config::root`:

1. `--config <dir>`, the one argument any of them takes;
2. else the environment variable `DIVERGE_CONFIG`;
3. else `.diverge` under the home directory, `HOME` or, on Windows,
   `USERPROFILE`.

The CLI alone takes one more turn before the home directory:
`.diverge` in the working directory, where that directory exists. The
path is made absolute against the working directory without following
links, and the root is made if absent. Each program reads ITS OWN
document in the root — `provider.yaml`, `civilization.yaml`, `cli.yaml` —
and keeps its state under a directory of its own:

```text
~/.diverge/                         <root>
├── provider.yaml                   the provider's document
├── civilization.yaml                     the civilization's document
├── cli.yaml                        the CLI's document
├── provider/                       the provider's directory
└── civilization/                         the civilization's directory
    └── postgres/                   the supervisor's, by the civilization or by hand
```

Three rules of a document, each program's `config` stating them for
its own:

- **An absent file is the defaults; an absent key is its default.** A
  key the document does not have, at any level, is refused, so a
  misspelled setting is an error and not a silence. No program reads
  another's document.
- **A relative path resolves against the root**, the directory that
  holds the file, never the working directory. The provider's `load`
  resolves every path as it reads — `podman.storage_path`
  and `images.path` — so it holds every path absolute. The default `storage_path` is
  `provider/podman_data`.
- **`config` reads; the program checks its own disk.** What a document
  names on disk — a directory to make, a capacity that must not be
  `0` — is checked by the program at its
  start, with its own errors.

Two things to hold onto before the trees:

- **The provider and the civilization share the root and nothing else.**
  Neither reads the other's document or the other's directory; they
  talk to each other over the wire. An image's bytes are the
  provider's; an agent's log is the civilization's, in its database, and
  so is every identity signed in through it. The root's identities are
  read besides, unless `filesystem_identities` is `false`.
- **The civilization's Postgres lives inside the civilization's directory, and is
  told its settings by the civilization.** The civilization runs
  `diverge-postgres --root <root> --max-connections <n>`, from the
  local kind of its own `postgres`; the supervisor reads no document
  and keeps its cluster at `<root>/civilization/postgres/`, so one started
  by hand with the same two arguments and one the civilization starts are
  the same cluster. Under the remote kind nothing is started.

Beside the directories there are two binaries each program expects
NEXT TO ITS OWN EXECUTABLE, not under `<root>`:

| Program | Looks for | Why |
|---|---|---|
| `diverge-provider` | `diverge-container-proxy` | bind-mounted into every container it runs; missing is a start error |
| `diverge-civilization` | `diverge-postgres` (`.exe` on Windows) | spawned when `postgres` is `{kind: local}` |

## 2. The provider: `<root>/provider/`

```text
<root>/provider/                    made at start
├── hooks/                          made at start, even when empty
│   └── <name>/                     one folder per hook, named in provider.yaml
│       ├── hook.yaml               {windows|macos|linux: [argv…]}, no shell
│       └── …                       the program argv[0] names, resolved in this folder
├── run/                            made at start; the provider's own scratch
│   └── known_hosts                 macOS/Windows only: the podman machine's ssh key
└── podman_data/                    provider.podman.storage_path, DEFAULT location
    └── …                           podman's own store (Linux: --root); the machine (macOS/Windows)
```

### 2.1 `provider.yaml`

The file is optional, every section of it is optional, and an
unknown key is refused. Every relative path resolves against the
root.

```yaml
port: 14979                       # OUTSIDE_PORT; what peers dial
auth:                             # who may dial in; absent = nobody
  unbrokered:
    - key: {key: "…", identity: "…", address: 203.0.113.7}   # address optional
    - hook: {authorize_hook: "<name>"}                       # provider/hooks/<name>/
clients:                          # whom the provider dials; absent = nobody
  unbrokered:
    - {address: "host:port", key: "…", identity: "…"}
podman:                           # read only with containers or images; absent = defaults
  registries:                     # default: docker.io, ghcr.io, quay.io, anonymous
    - docker.io                   # a host, and no credential: every pull is anonymous
  storage_path: provider/podman_data   # relative → <root>/provider/podman_data
  image_cache_disk: 34359738368   # 32 GiB
containers:                       # absent = the provider runs no containers
  container_overlay_disk: 34359738368
  memory: 8589934592              # 8 GiB
images:                           # absent = no client image store
  path: provider/images           # relative → <root>/provider/images; root/ and meta/ inside
  capacity: 274877906944          # 256 GiB over every client image; 0 refused
```

What the provider checks at its start, in `serve::Provider::start`:
`<root>/provider/`, `hooks/`, `run/` and `storage_path` made if
absent; a capacity of `0` refused with the provider's own error.

### 2.2 Who writes what, when

| Path | Made | Written by | Removed |
|---|---|---|---|
| `hooks/` | `Provider::start`, every start | the operator | never by the provider |
| `run/known_hosts` | tunnel open (macOS/Windows) | emptied every start | — |
| `<storage_path>/` | `Provider::start` | podman, as `--root` on Linux; the machine's disk elsewhere | a path changed by hand leaves the old store as it was; `diverge provider podman storage_path set` moves it |

The provider also labels every container it runs
`diverge.provider=<root>/provider`, which is how it finds and sweeps
the containers of an earlier life. The podman machine on macOS and
Windows is made under `storage_path` and is handed the provider's directory and the proxy's directory
as shares.

## 3. The civilization: `<root>/civilization/`

```text
<root>/civilization/                      made with what is in it
└── postgres/                       ONLY when civilization.postgres is {kind: local}; see §4
```

The records — accounts, administrators among them, roles, providers,
agents, tools, templates, tags, grants — are not files: they are rows in
Postgres, local or remote, under the civilization's own schema. So are the
logs: every entry of every agent's, tool's and account's log is a row of
`diverge.logs`. What a container keeps is in Postgres too, in the
compartments the civilization serves it; its own disk goes with it.

### 3.1 `civilization.yaml`

```yaml
port: 14980                       # DEFAULT_PORT, one above a provider's
postgres: {kind: local, max_connections: 1024}   # or {kind: remote, url: "postgres://user:pw@host:port/db"}
idle_seconds: 10                  # a container unused this long is stopped
accept_civilizations: true              # other civilizations reached through the providers
```

Four keys, all optional, unknown keys refused, including a key the
`postgres` kind does not have. `postgres` is read once; another
database is another start. With `remote` nothing of §4 exists and the
civilization dials the URL. `max_connections` is handed to the supervisor
as an argument.

### 3.2 What the start does to the logs

The civilization writes no file of its own here. At every start, before a provider is dialled or the port
listened on, it makes its logs whole (`diverge-civilization/src/integrity/`): a log whose owner is gone is
deleted, and a log that still ends in a run that was never closed is closed, its `undeployed` carrying the
reason `civilization_died`.

## 4. The Postgres supervisor: `<root>/civilization/postgres/`

What `diverge-postgres` makes under the root it is given, with the
settings the civilization hands it:

```text
<root>/civilization/postgres/             made at start
├── bin/                            the embedded PostgreSQL, extracted once
│   ├── locks/
│   │   ├── install.lock            held while extracting
│   │   └── init.lock               held across password → initdb → stop → start → ready
│   └── <version>/                  postgresql_embedded appends the baked-in version
│       ├── complete                the marker: extraction finished and proven
│       └── bin/{postgres,pg_ctl,initdb,…}
├── password                        the superuser password, read by initdb --pwfile
├── data.ready                      the marker: initdb finished; data/ without it is discarded
└── data/                           the cluster (PGDATA); postmaster.pid while it runs
```

The postmaster listens on `127.0.0.1` on a port chosen at start, with
no Unix socket, accepting the `--max-connections` it was given at
once; the supervisor prints one `Ready {url}` line on stdout
and the civilization takes the URL from it. The civilization does not leash the
supervisor: the next civilization start has the supervisor stop whatever
the last one left, under `init.lock`.

## 5. The whole picture, on one host with everything local

```text
~/.diverge/
├── provider.yaml
├── civilization.yaml
├── cli.yaml
├── provider/
│   ├── hooks/<name>/hook.yaml
│   ├── run/known_hosts
│   └── podman_data/…podman's store…
└── civilization/
    └── postgres/{password, data.ready, data/, bin/<version>/, bin/locks/}

beside the executables:
<provider exe dir>/diverge-container-proxy
<civilization exe dir>/diverge-postgres
```

## 6. What is NOT on disk, for the diagram's sake

- The civilization keeps no provider path and no container path.
  Everything of a provider's it knows arrives on the wire and lives in
  memory or in Postgres.
- The provider keeps no record of what it runs: its containers are
  podman's, found again by label.
- Neither program writes a log file, a pid file or a socket of its
  own. The supervisor's `postmaster.pid` is Postgres's.
- The container proxy, inside a container, writes nothing to the
  host: its database is a socket to
  the civilization.
