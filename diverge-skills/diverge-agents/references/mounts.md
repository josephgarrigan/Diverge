# Agent mounts: the provider, volume mounts, FUSE mounts

This is about agents. A tool has no create and no edit: its provider and mounts come from its **tool
template** alone, with the same template members described here (`provider`, `fuse_file_mounts`,
`fuse_directory_mounts`), and are part of the template's id. Volumes themselves (create, list, modes,
resize) are in `diverge-storage`.

## Where a provider and mounts are named

| | on the template | on the agent (create, edit) |
|---|---|---|
| provider | `provider.identity`, optional | `provider`, an identity; **only when the template names none** |
| volume mounts | `provider.volume_mounts` | `volume_mounts`, on whichever provider is in effect |
| FUSE mounts | `fuse_file_mounts`, `fuse_directory_mounts` | the same two members |
| can it change | never; it is part of the template's hash | yes, by an edit |

- **What a create or an edit names is added, never substituted.** The mounts a container has are its
  template's, in order, then its own. An edit can add to and remove from the container's own; it cannot
  reach the template's.
- **The provider in effect** is the template's if it names one, else the container's own, else none (the
  daemon picks one at each start).
- A create or an edit that names a `provider`, for a template that already names one, is an error.
- A template that names a provider or a mount is checked when it is created, exactly as a create's own are:
  every volume must exist then, and you need `mount` over each.
- A template holds every volume it names until the template is deleted. Deleting such a volume answers
  `"in_use"`, whether or not anything was made from the template.

## Two ways a volume reaches a container

| | volume mount | FUSE mount |
|---|---|---|
| where it is stated | `provider.volume_mounts` on a template, `volume_mounts` on a create | `fuse_file_mounts` / `fuse_directory_mounts` on either |
| whose volume | only the provider in effect for the container | any provider the daemon knows, or a volume on another daemon; each mount names its own |
| how it is served | mounted directly by that provider | every read and write is forwarded by the daemon to the volume's provider, live, nothing buffered |
| cost | none | one round trip per file operation |
| pins the container | yes, to that provider | no |
| granularity | the volume or a subdirectory | one file, or one directory tree |

Use a volume mount for working data. Use a FUSE mount to reach a volume on another provider, or to mount a
single file (for example a credential file a vendor CLI rewrites).

## The provider and volume mounts

On a template, the provider and its volume mounts are one member:

```json
"provider": {
  "identity": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"},
  "volume_mounts": [
    {
      "volume_name": "notes",
      "volume_relative_path": [],
      "volume_mode": "persistent",
      "container_path": ["data"]
    }
  ]
}
```

On a create, they are two members, and `provider` is the identity alone:

```json
"provider": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"},
"volume_mounts": [
  {"volume_name": "notes", "volume_relative_path": [], "volume_mode": "persistent", "container_path": ["data"]}
]
```

- The identity is the provider as the daemon knows it, `{"issuer","subject"}` (see `diverge run providers
  list`, `diverge-daemons`). A provider the daemon does not know is the create's error.
- On a create, a provider with no volume mounts fixes where the container runs and mounts nothing. On a
  template that is refused: a template names a provider only together with at least one volume mount.
- A create's `volume_mounts` are volumes of the provider in effect, so they work with a template's
  provider too. With no provider in effect, naming one is the create's error.
- `volume_name`: the volume's name in that provider's listing. Needs the `mount` grant over the volume.
- `volume_relative_path`: components into the volume; `[]` is the volume itself.
- `volume_mode`: `persistent`, `ephemeral` or `read_only`. It states the mode the mount **expects** the
  volume to be in. It does not set it. A volume in another mode refuses the run, which is the agent's start
  error (in its log), not the create's. Only a `volumes edit` changes a volume's mode.
- `overlay_disk` (bytes): required exactly when `volume_mode` is `ephemeral`, forbidden otherwise; the
  wrong way round is the create's error. It is the most the container may write into that volume. The
  provider reserves it for the container's life from the same room as the container's own `disk`, and
  refuses the start if the room is not there. A write past it fails inside the container with "no space
  left"; `0` makes the volume unwritable.
- `container_path`: components from the container's root. Never the root (`[]` is refused).
- With no provider on the template or the agent, the daemon chooses a provider at each start and the agent
  mounts no volume. Its state is then only its conversation, which the daemon keeps.

## FUSE mounts

```json
"fuse_file_mounts": [
  {
    "provider": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"},
    "volume_name": "creds",
    "volume_relative_path": ["claude", "credentials.json"],
    "volume_mode": "persistent",
    "container_path": ["home", "agent", ".claude", "credentials.json"]
  }
],
"fuse_directory_mounts": [
  {
    "provider": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"},
    "volume_name": "shared",
    "volume_relative_path": [],
    "volume_mode": "ephemeral",
    "overlay_disk": 268435456,
    "container_path": ["shared"]
  }
]
```

- Which list a mount is on says whether it is a file or a directory.
- The volume path must exist when the agent is created and be of the right kind (a regular file for a file
  mount, a directory for a directory mount), else the create's error.
- `overlay_disk` (bytes): required exactly when `volume_mode` is `ephemeral`, forbidden otherwise. It caps
  the layer the container's changes land in; the layer goes when the agent's run does.
- A **file mount** can be read and overwritten in place, but never deleted, moved, or replaced by a rename.
  A program that saves by writing a temporary file and renaming it over the original fails at the rename:
  give it a **directory mount** instead.
- A `read_only` volume is served read-only; writes fail inside the container as a read-only filesystem.
- **A volume on another daemon**: add `"daemon": "<record id>"` (and optionally `"route": ["<id>", …]`) to
  the mount. `provider` and `volume_name` then name the volume as that daemon names it. The create checks
  only that you hold `relay` over the record; the volume, its path and its mode are checked by the other
  daemon at the container's start, where the account the record names needs `fuse_serve` over the volume.
  See `diverge-daemons`, section 5b.

## Rules for every mount

- No mount's `container_path` may be the root, equal another mount's, or lie inside another mount's, across
  all three lists.
- Path components are names: not empty, not `.` or `..`.
- Volumes are held for the run's life: from container start until the run ends, the volume's provider
  refuses to read, write, walk, resize or delete it through the volume endpoints. Between runs it is free.
- Any number of containers may mount one `ephemeral` or `read_only` volume at once. A `persistent` volume has
  one holder at a time: a second agent that mounts it fails at its start while the first runs.
- What the create refuses: a provider the daemon does not know, a FUSE mount whose volume or volume path
  does not exist or is the wrong kind, `overlay_disk` present or absent the wrong way round, overlapping
  container paths. What only a start reveals (kept in the agent's log as an `error`, with the message
  answered `{"error":…}`): a mode mismatch, a persistent volume already held, a provider that cannot serve
  the volume, and everything about a volume on another daemon. A create that succeeds is therefore not
  proof that the mounts work: send a message and read the log.
- **A FUSE mount that loses its serve ends the run.** If the volume's provider goes, or the connection to
  the volume's daemon drops, the container is stopped and the run ends `undeployed` with reason
  `mount_lost`.

## Editing mounts

The editable document holds only the agent's own. What its template names is not in it:

```json
{"name": "echo", "provider": null, "volume_mounts": [], "fuse_file_mounts": [], "fuse_directory_mounts": []}
```

```bash
# append a FUSE directory mount (the one change a running agent accepts)
diverge run agents edit '{"agent":{"name":"echo"},"patch":[
  {"op":"add","path":"/fuse_directory_mounts/-","value":{
    "provider":{"issuer":"https://identity.diverge.network","subject":"ronald.provider"},
    "volume_name":"shared","volume_relative_path":[],"volume_mode":"read_only","container_path":["shared"]}}
]}'

# replace the agent's own volume mounts (agent must be stopped, and a provider must be in effect)
diverge run agents edit '{"agent":{"name":"echo"},"patch":[
  {"op":"replace","path":"/volume_mounts","value":[
    {"volume_name":"notes","volume_relative_path":[],"volume_mode":"persistent","container_path":["data"]}]}
]}'

# set the agent's own provider (agent must be stopped; only when the template names none)
diverge run agents edit '{"agent":{"name":"echo"},"patch":[
  {"op":"replace","path":"/provider","value":{"issuer":"https://identity.diverge.network","subject":"ronald.provider"}}
]}'

# remove the agent's first own FUSE file mount; drop the name
diverge run agents edit '{"agent":{"name":"echo"},"patch":[
  {"op":"remove","path":"/fuse_file_mounts/0"},
  {"op":"replace","path":"/name","value":null}
]}'
```

- Operations: `add`, `remove`, `replace`, `move`, `copy`, `test`, each with a JSON Pointer `path`
  (`/list/-` appends; `~1` escapes `/`). The first failing operation fails the whole patch.
- A running container accepts only FUSE mounts appended; the edit answers once the provider has mounted
  them. Anything else answers `"active"`.
- The agent's own `provider` can be set, changed or cleared (`null`) while it is stopped, when its template
  names none. After a change, its own `volume_mounts` must be volumes of the new provider, or the edit is
  refused; replace them in the same patch.
- A template's provider and mounts cannot be changed or removed by any edit. For different ones, make a new
  template and a new agent.
- Indexes in a patch count the agent's own mounts only: `/fuse_file_mounts/0` is its first own mount, not
  the template's first.
- A mount named anew needs the `mount` grant over its volume, beside `edit` over the agent.
