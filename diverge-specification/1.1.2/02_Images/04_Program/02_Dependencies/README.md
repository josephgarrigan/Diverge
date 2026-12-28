---
summary: 'An agent’s program declares, in the answer to its registration, zero or more tool templates: each one tool the caller deploys for it, stated as an image, what it is given beyond what the image needs, its arguments, its mounts and its exposures, and named by the SHA-256 of its canonical bytes; a tool template that a program declares and a tool template that a caller makes by a request are one template, and a registration states the whole of what its agent declares.'
files:
  dependencies: diverge-sdk-rs/src/shared/containers/dependencies/mod.rs
  template: diverge-sdk-rs/src/shared/containers/dependencies/template.rs
  mount: diverge-sdk-rs/src/shared/containers/dependencies/mount.rs
  provider: diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/provider.rs
  volume_mount: diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/volume_mount.rs
  fuse_mount: diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/fuse_mount.rs
  expose: diverge-sdk-rs/src/civilization/expose/expose.rs
  door: diverge-sdk-rs/src/civilization/expose/door.rs
---

A **dependency** is one tool that the caller deploys for an agent
container because the agent's program declared it. The program
declares a dependency by a **tool template**, in the member
`dependencies` of the answer to its
[registration](../01_Registration/#the-answer). This section states
who declares, the form of a tool template, its id, the rules a
declaration is held to, and what a registration does to the tools an
agent declares.

## Who declares

- **An agent's program.** Only the program of an agent container has
  dependencies.
- **A tool's program has none.** The proxy of a tool container does
  not carry on a `dependencies` its program answered with. A tool
  container depends on nothing.
- **A dependency is a tool.** The image a tool template names is a
  tool image. A declaration of a template that names an agent image
  is the error of the registration.
- **Registered as every tool container is.** The container of a
  dependency is registered as [Registration](../01_Registration/)
  states, with the `arguments` its template states, the id of its
  template, and its `owner`.

## The tool template

A tool template is one JSON object.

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

- **One kind of template.** There is exactly one kind of tool
  template. The tool template that a program declares and the tool
  template that a caller makes by a request of its own have the same
  members, the same canonical bytes and the same id, and they are one
  template.
- **A declaration makes the template.** A caller that holds no
  template of the id a program declares makes the template from the
  declaration. A caller that holds a template of that id leaves it as
  it is.
- **`image`.** The tool image the tool is a container of.
- **`extra_memory`.** What the container has beyond the `memory` the
  image's document states. The limit of the container is the sum of
  the two. The value `0` gives the container what the image states
  and no more. A sum greater than `18446744073709551615` is the error
  of the registration.
- **`extra_disk`.** What the container may write beyond the `disk`
  the image's document states, summed as `extra_memory` is.
- **`arguments`.** The arguments the tool's container is registered
  with, verbatim.
- **`provider`.** Named only with at least one volume mount. A
  container whose template names a provider runs on that provider and
  on no other. A container whose template names none runs where the
  caller chooses.
- **An absent array is an empty array.** Each of the five arrays is
  absent when it is empty.
- **What the template does not state.** How the container is kept
  running, how far it is shared, and the memory and the disk it
  needs, are stated by the document of the image the template names,
  in its `mode`, its `scope`, its `memory` and its `disk`. No tool
  template states any of them. What the tool's own program may ask of
  the civilization is stated by that program, in the answer to its own
  registration.
- **No name and no instructions.** A tool template has no member that
  names it and none that describes it.

### An agent mount

An agent mount is an object of exactly two members.

- **`agent_path`.** An array of strings: a path in the agent
  container, as components from the root of that container. No
  component is empty, is `.` or is `..`. The array is not empty.
- **`tool_path`.** An array of strings: where the path appears in the
  tool container, as components from the root of that container. The
  path is not the root, is not the path of another mount of the
  container, is not inside the path of another mount, and has no
  other mount inside it.
- **File or directory.** An agent mount on `agent_fuse_file_mounts`
  is of a file. An agent mount on `agent_fuse_directory_mounts` is of
  a directory, whose whole tree the tool container sees.
- **Live, and not copied.** The two containers share the path for as
  long as both run. Every read, write, listing, removal, rename and
  new directory the tool container makes at the path is answered from
  the filesystem of the agent container.
- **Only a lazy tool of one agent.** A tool template states an agent
  mount only where the document of its image states the `mode` `lazy`
  and the `scope` `instance`. A declaration of a tool template that
  states an agent mount of an image of any other `mode` or `scope` is
  the error of the registration.

## The id

- **The hash.** The id of a tool template is the lowercase
  hexadecimal SHA-256 of its canonical bytes: sixty-four characters.
- **The canonical bytes.** The canonical bytes are the template as
  compact JSON, with every absent member omitted, the `references` of
  its `image` omitted, and the keys of every object, at every depth,
  sorted. The `arguments`, every mount and every exposure are
  included.
- **One id, one template.** Two tool templates of one id are one
  template, whether a program declared them or a caller made them. An
  answer that declares one id twice is the error of the registration.
- **A member that differs makes another template.** A template that
  differs from another in its `arguments`, or in any other member its
  canonical bytes include, has another id and is another template.
- **The template and the owner name the tool.** A **tool** is exactly
  one tool template under exactly one owner. The owner is the one
  agent the tool is for, where the document of the template's image
  states the `scope` `instance`, and is no agent, where it states the
  `scope` `template`, as
  [Mode and Scope](../../07_Tool/04_Mode%20and%20Scope/#the-scope)
  states. The same template under the same owner is the same tool,
  whichever agent declares it. It is joined, and it is not deployed
  again.
- **No name and no index.** A tool has no name and no index. Its
  template's id and its owner are the whole of what names it.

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
   volume it names, and every record of another civilization it names, is
   one the caller has when the agent registers.

- **No permission is asked.** A declared template that names a
  volume, a provider or another civilization's record is deployed as
  declared. No permission of the declaring program is consulted for
  it.

## What a registration does

An agent **has** a tool in exactly two ways. The agent **declares**
the tool where the answer to the latest registration of that agent
declares the tool's template. The agent's record **lists** the tool
where the caller's record of that agent names the tool's template. No
answer to a registration lists a tool. The caller changes what a
record lists by a request of the civilization protocol, which this part
does not define.

- **A registration states the whole of what an agent declares.** The
  tools an agent declares are exactly the tools of the templates that
  the answer to its latest registration declares, each under the
  owner its image's `scope` gives it. No earlier answer adds to them.
- **Declared no more.** A tool whose template an earlier registration
  of the agent declared, and whose template the latest registration
  does not declare, is declared by that agent no more.
- **What a record lists stays.** A registration changes nothing of
  what the record of an agent lists. A tool that the agent declares
  no more and that its record lists remains the agent's, and the
  agent is served it as before.
- **Both ways is once.** An agent that declares a tool and whose
  record lists the same tool has that tool exactly once.
- **A tool exists while something has it.** A tool exists while at
  least one of the following holds: an agent declares it; the record
  of an agent lists it; a party holds a connection open to its MCP
  server through the caller. The first declaration or listing of a
  template under an owner makes the tool, and nothing else makes one.
  No request names a tool to make it, and no request names a tool to
  delete it.
- **A tool nothing has is deleted.** The caller deletes a tool at
  once when none of the three holds. With a tool whose owner is an
  agent, the caller deletes the tool's compartment of the scope
  `instance`, and the database of that compartment, as
  [Postgres](../../05_Proxy/03_Postgres/#the-three-scopes) states the
  compartment. A tool that an agent declares no more, whose owner is
  that agent, and that nothing else has, is deleted with everything
  its program kept in that compartment.
- **The template stays.** The deletion of the last tool of a template
  deletes nothing of the template. A tool template is deleted only by
  a request that names it, and the caller refuses that request while
  a tool of the template exists. The compartment of the scope
  `template` of a tool template is deleted with the template, and by
  nothing else.
- **The deletion of an agent.** The caller deletes, with an agent,
  every tool whose owner is that agent. A tool the agent shared is
  left to whatever else has it.

The exchange is stated by `diverge-sdk-rs/src/shared/containers/dependencies/mod.rs`:

```rust
{{ dependencies }}
```

A tool template is defined by `diverge-sdk-rs/src/shared/containers/dependencies/template.rs`:

```rust
{{ template }}
```

An agent mount is defined by `diverge-sdk-rs/src/shared/containers/dependencies/mount.rs`:

```rust
{{ mount }}
```

The `provider` is defined by `diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/provider.rs`:

```rust
{{ provider }}
```

A volume mount of it is defined by `diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/volume_mount.rs`:

```rust
{{ volume_mount }}
```

A mount of a provider's volume over FUSE is defined by `diverge-sdk-rs/src/civilization/endpoints/agents/create/client/request/fuse_mount.rs`:

```rust
{{ fuse_mount }}
```

An exposure is defined by `diverge-sdk-rs/src/civilization/expose/expose.rs`:

```rust
{{ expose }}
```

and by `diverge-sdk-rs/src/civilization/expose/door.rs`:

```rust
{{ door }}
```
