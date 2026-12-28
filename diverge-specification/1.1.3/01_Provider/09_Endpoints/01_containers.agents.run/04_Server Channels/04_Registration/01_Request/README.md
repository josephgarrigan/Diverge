---
summary: 'The payload of the channel request the server sends: the tag byte 3 and the ask, the run’s id, the tool templates the program declared as its dependencies and the permissions as JSON.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/registration/request/request.rs
  template: diverge-sdk-rs/src/shared/containers/dependencies/template.rs
  expose: diverge-sdk-rs/src/civilization/expose/expose.rs
  door: diverge-sdk-rs/src/civilization/expose/door.rs
---

```text
[3][request JSON …]
```

- **`id`.** A string: the id of the run the container is registered
  for, as the server minted it and as the response carries it after
  the channel has ended. The server has
  entered the container among those it runs when it sends this.
- **`dependencies`.** An array of tool templates, in the
  order the program declared them; absent when empty. Each is an
  object of exactly four members, and one further that may be
  absent: `image`, an object of `digest` and `references` as the
  [request](../../../../02_containers.tools.run/01_Request/) of a tools run
  names one; `extra_memory` and `extra_disk`, each a whole number of
  bytes; `arguments`, any JSON value, the `arguments` of that
  request; and `expose`, an array of exposures, absent when empty.
  A template carries no permissions: the tool's own program declares
  them at the tool's own registration. The server relays every member
  and reads none.
- **The image of a template.** The image a template names is a
  tool's: the `type` of its
  [document](../../../../../10_Shared/02_Document/) is `tool`. The document
  states the tool's `mode`, its `scope`, its `memory` and its `disk`. A template states none of
  those.
- **`extra_memory`, `extra_disk`.** What the tool container is given
  beyond what its image's document states.
- **`permissions`.** An array of grants, in the order the program
  declared them; absent when empty. Each grant has the form the
  [registration request](../../../../02_containers.tools.run/04_Server%20Channels/16_Registration/01_Request/)
  of a tools run states. The server relays the array as the proxy
  sent it and reads none of it.
- **The exposures.** Each member of `expose` is an object of `door`,
  exactly the string `frontend` or exactly the string `api`; of
  `provider`, an identity, absent where the template names none; and
  of `path`, a string, absent where the template names none. Each
  names a door of the tool that the client is to make reachable at a
  URL. The server does nothing for a template's exposures: a client
  that exposes opens an [expose.run](../../../../32_expose.run/) scope
  of its own, on whichever server it chooses.
- **What the server does with them.** The server reads no document
  for a template, and refuses no template for its exposures. Whether
  the client deploys a template is the client's to decide, and the
  client's refusal is the registration's [error](../02_Response/).
- **Where the tool runs.** A template names no provider for the tool
  container. The client chooses the provider at each start. The
  `provider` of an exposure is the provider that serves the URL.
- **The id of a template.** A template has no name. The client names a
  tool template by its id: the lowercase hexadecimal SHA-256 of the
  template as compact JSON with absent members omitted, the image's
  `references` absent too, the keys of every object sorted bytewise at
  every depth, the `arguments` and every object inside them included,
  and every exposure included. One image under different names is one
  template. Two templates with one id are one template, and a template
  that a program declares has the id of the same template made by any
  other means.

The channel request is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/registration/request/request.rs`:

```rust
{{ request }}
```

and by `diverge-sdk-rs/src/shared/containers/dependencies/template.rs`:

```rust
{{ template }}
```

and by `diverge-sdk-rs/src/civilization/expose/expose.rs`:

```rust
{{ expose }}
```

and by `diverge-sdk-rs/src/civilization/expose/door.rs`:

```rust
{{ door }}
```
