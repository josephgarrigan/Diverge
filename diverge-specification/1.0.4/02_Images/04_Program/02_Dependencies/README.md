---
summary: 'An agent’s program declares, in the answer to its registration, zero or more dependency templates: each one tool container the caller deploys for it, stated as an image, what it is given beyond what the image needs, its arguments and its mounts, and named by the SHA-256 of its canonical bytes.'
files:
  dependencies: diverge-sdk-rs/src/shared/containers/dependencies/mod.rs
  template: diverge-sdk-rs/src/shared/containers/dependencies/template.rs
  mount: diverge-sdk-rs/src/shared/containers/dependencies/mount.rs
  provider: diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/provider.rs
  volume_mount: diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/volume_mount.rs
  fuse_mount: diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/fuse_mount.rs
  expose: diverge-sdk-rs/src/daemon/expose/expose.rs
  door: diverge-sdk-rs/src/daemon/expose/door.rs
---

A **dependency** is one tool container that the caller deploys for an
agent container because the agent's program declared it. The program
declares a dependency by a **dependency template**, in the member
`dependencies` of the answer to its
[registration](../01_Registration/#the-answer). This section states
who declares, the form of a dependency template, its id, and the
rules a declaration is held to.

## Who declares

- **An agent's program.** Only the program of an agent container has
  dependencies.
- **A tool's program has none.** The proxy of a tool container does
  not carry on a `dependencies` its program answered with. A tool
  container depends on nothing.
- **A dependency is a tool container.** The image a dependency
  template names is a tool image. A dependency template that names an
  agent image is the error of the registration.
- **Registered as any tool container is.** The container of a
  dependency is registered as [Registration](../01_Registration/)
  states, with the `arguments` its template states, the id of its
  template, and its `owner`.

## The dependency template

A dependency template is one JSON object.

| Member | Value | Required |
|--------|-------|----------|
| `image` | the image, as [The image](../01_Registration/#the-image) states one | yes |
| `extra_memory` | a whole number of bytes, at least `0` and at most `18446744073709551615` | yes |
| `extra_disk` | a whole number of bytes, at least `0` and at most `18446744073709551615` | yes |
| `arguments` | any JSON value | yes |
| `provider` | an object: the one provider the container runs on, and the volumes of it the container mounts | no |
| `fuse_file_mounts` | an array of mounts of files of providers' volumes | no |
| `fuse_directory_mounts` | an array of mounts of directories of providers' volumes | no |
| `agent_fuse_file_mounts` | an array of [agent mounts](#an-agent-mount), each of a file | no |
| `agent_fuse_directory_mounts` | an array of [agent mounts](#an-agent-mount), each of a directory | no |
| `expose` | an array of exposures | no |

- **`image`.** The tool image the dependency is a container of.
- **`extra_memory`.** What the container has beyond the `memory` the
  image's document states. The limit of the container is the sum of
  the two. The value `0` gives the container what the image states
  and no more. A sum greater than `18446744073709551615` is the error
  of the registration.
- **`extra_disk`.** What the container may write beyond the `disk`
  the image's document states, summed as `extra_memory` is.
- **`arguments`.** The arguments the dependency's container is
  registered with, verbatim.
- **`provider`.** Named only with at least one volume mount. A
  container whose template names a provider runs on that provider and
  on no other. A container whose template names none runs where the
  caller chooses.
- **An absent array is an empty array.** Each of the five arrays is
  absent when it is empty.
- **What the template does not state.** How the container is kept
  running, how far it is shared, and the memory and the disk it
  needs, are stated by the document of the image the template names,
  in its `mode`, its `scope`, its `memory` and its `disk`. No
  dependency template states any of them. What the dependency's own
  program may ask of the daemon is stated by that program, in the
  answer to its own registration.
- **No name and no instructions.** A dependency template has no
  member that names it and none that describes it.

### An agent mount

An agent mount is an object of exactly two members.

- **`agent_path`.** An array of strings: a path in the agent
  container, as components from the root of that container. No
  component is empty, is `.` or is `..`. The array is not empty.
- **`tool_path`.** An array of strings: where the path appears in the
  dependency's container, as components from the root of that
  container. The path is not the root, is not the path of another
  mount of the container, is not inside the path of another mount,
  and has no other mount inside it.
- **File or directory.** An agent mount on `agent_fuse_file_mounts`
  is of a file. An agent mount on `agent_fuse_directory_mounts` is of
  a directory, whose whole tree the dependency's container sees.
- **Live, and not copied.** The two containers share the path for as
  long as both run. Every read, write, listing, removal, rename and
  new directory the dependency's container makes at the path is
  answered from the filesystem of the agent container.
- **Only a lazy tool of one agent.** A dependency template states an
  agent mount only where the document of its image states the `mode`
  `lazy` and the `scope` `instance`. A dependency template that
  states an agent mount of an image of any other `mode` or `scope` is
  the error of the registration.

## The id

- **The hash.** The id of a dependency template is the lowercase
  hexadecimal SHA-256 of its canonical bytes: sixty-four characters.
- **The canonical bytes.** The canonical bytes are the template as
  compact JSON, with every absent member omitted, the `references` of
  its `image` omitted, and the keys of every object, at every depth,
  sorted. The `arguments` and every mount are included.
- **One id, one dependency.** Two dependency templates of one id are
  one dependency. An answer that declares one id twice is the error
  of the registration.
- **The id names the tool.** The same template, declared under the
  same owner by whatever agent, is the same tool. It is joined, and
  it is not deployed again.

## The rules

Each of the following is the error of the registration where it is
not kept, and the container does not begin.

1. **A tool image.** The image a template names is a tool image, and
   its document is one the caller can read.
2. **Not twice.** No id is declared twice in one answer.
3. **An agent mount only of a lazy tool of one agent**, as
   [An agent mount](#an-agent-mount) states.
4. **The sums are within the limit.** Neither the sum of the image's
   `memory` and `extra_memory`, nor the sum of the image's `disk` and
   `extra_disk`, exceeds `18446744073709551615`.
5. **A provider only with volume mounts.** A `provider` whose
   `volume_mounts` is empty or absent is refused.
6. **What is named exists.** Every provider a template names, every
   volume it names, and every record of another daemon it names, is
   one the caller has when the agent registers.

- **No permission is asked.** A dependency template that names a
  volume, a provider or another daemon's record is deployed as
  declared. No permission of the declaring program is consulted for
  it.
- **Held while declared.** A dependency is the agent's for as long as
  the answer to the latest registration of that agent declares its
  template. An agent whose later registration does not declare a
  template declares it no longer.

The exchange is stated by `diverge-sdk-rs/src/shared/containers/dependencies/mod.rs`:

```rust
{{ dependencies }}
```

A dependency template is defined by `diverge-sdk-rs/src/shared/containers/dependencies/template.rs`:

```rust
{{ template }}
```

An agent mount is defined by `diverge-sdk-rs/src/shared/containers/dependencies/mount.rs`:

```rust
{{ mount }}
```

The `provider` is defined by `diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/provider.rs`:

```rust
{{ provider }}
```

A volume mount of it is defined by `diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/volume_mount.rs`:

```rust
{{ volume_mount }}
```

A mount of a provider's volume over FUSE is defined by `diverge-sdk-rs/src/daemon/endpoints/agents/create/client/request/fuse_mount.rs`:

```rust
{{ fuse_mount }}
```

An exposure is defined by `diverge-sdk-rs/src/daemon/expose/expose.rs`:

```rust
{{ expose }}
```

and by `diverge-sdk-rs/src/daemon/expose/door.rs`:

```rust
{{ door }}
```
