---
summary: 'The server sends Begun once, carrying the name the container’s MCP server gives itself and the permissions the container holds, or an error and the finish; after Begun it sends Active whenever an exchange is in flight where none was and Inactive whenever the last in flight is answered, and the finish when the server ends.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/frame.rs
  registered: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/registered.rs
---

```text
[0][registration JSON …]    begun: the container holds its arguments, and these are its server's name and its permissions
[1][error JSON …]           not begun: the connection had begun, the arguments were refused, or the server gave no name
[2]                         active: an exchange is in flight where none was
[3]                         inactive: the last exchange in flight was answered
```

- **The sequence.** Exactly one response whose first byte is `0`,
  followed by zero or more periods of activity, followed by the
  response finish when the server ends; or exactly one response
  whose first byte is `1`, followed by the response finish. A period
  of activity is exactly one response whose payload is the byte `2`
  and nothing else, followed by exactly one response whose payload
  is the byte `3` and nothing else. The server sends no response
  whose first byte is `1` after `Begun`, no response whose first byte is
  `2` or `3` before `Begun`, no byte `2` while a period is open, no
  byte `3` while none is, and none after the finish.
- **Active and inactive.** An exchange is one
  [mcp-list-tools](../03_Client%20Channels/03_MCP%20list%20tools/),
  [mcp-list-resources](../03_Client%20Channels/04_MCP%20list%20resources/),
  [mcp-call-tool](../03_Client%20Channels/05_MCP%20call%20tool/) or
  [mcp-read-resource](../03_Client%20Channels/06_MCP%20read%20resource/)
  channel, from its request to its answer; an
  [mcp-notifications](../03_Client%20Channels/07_MCP%20notifications/)
  channel is no exchange. The server sends the byte `2` when the
  number of exchanges in flight goes from none to one, before that
  exchange is delivered to the program, and the byte `3` when the
  number goes from one to none, after the last exchange is answered. The
  server produces both itself and relays neither from the program.
  Neither byte carries anything after it.
- **The registration.** The bytes after the byte `0` are a JSON
  object of exactly two members. `name` is a string, and is always
  present. `permissions` is an array of grants, absent when empty, in
  the order the program declared them, in the form the
  [registration request](../../../09_Endpoints/02_containers.tools.run/04_Server%20Channels/16_Registration/01_Request/)
  states. A tool container declares no dependencies: a list its
  program answers its registration with is not carried, and the
  object has no `dependencies` member. The server sends the
  permissions exactly as the program produced
  them and reads none of them.
- **The name.** `name` is the name the container's MCP server gives
  itself: the member `name` of the server information of that
  server's answer to `server/discover`, or else the member `name` of
  the `serverInfo` of its answer to `initialize`. When the
  container's program has answered its registration, and before the
  server sends the byte `0`, the server opens exactly one MCP session
  to the container's MCP server on the protocol version `2026-07-28`
  and sends `server/discover` on it. A server that does not answer
  that `server/discover`, or whose answer carries no name, is sent
  exactly one `initialize` on the protocol version `2025-11-25`, on
  exactly one further MCP session. Neither request carries anything
  under `_meta`, and neither states a caller. The server reads the
  name from the answer, closes each session it opened, and sends no
  exchange on either. Neither session is a caller's: the session of
  each caller is opened on that caller's first channel request, as
  the [MCP channels](../03_Client%20Channels/) state.
- **The name, as the server said it.** The server carries the name
  exactly as the container's MCP server gave it, and does not fold
  it. A client that merges the container's tools into the list of an
  agent folds it: every ASCII letter made lowercase, every character
  that is not one of `a` to `z` and `0` to `9` replaced by `-`, every
  run of `-` made exactly one `-`, and every `-` at the beginning and
  at the end removed.
- **A name is required.** A connection to the container's MCP server
  that fails, an `initialize` that is not answered or is answered
  with an error, an answer to `initialize` that carries no
  `serverInfo`, and a name that folds to the empty string, are each
  answered by exactly one response whose first byte is `1`, and the
  finish. The connection has not begun. The server sends the
  `server/discover` exactly once and the `initialize` at most once,
  and no name stands in for the one the container's MCP server did
  not give.
- **Asked once.** The server reads the name once for a container. A
  container's MCP server that names itself otherwise later is not
  asked again, and no later response carries another name.
- **The error.** After the byte `1`, exactly one JSON value in the
  form defined on the [volumes.list response](../../../09_Endpoints/04_volumes.list/02_Response/)
  page. Refused arguments carry the container's own words. A name
  that could not be read is the object
  `{"kind":"program","error":<reason>}`, in which `<reason>` is a
  string that states why. The finish follows the error.
- **A finish with nothing.** A response finish that no response
  precedes states that the server could not read the request.

The response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/server/response/registered.rs`:

```rust
{{ registered }}
```
