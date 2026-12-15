---
summary: 'The server sends the id, with the name the container’s MCP server gives itself, one of six refusals, the failed nonce check, or an error, as the first response; after the id it sends active whenever an exchange is in flight where none was and inactive whenever the last in flight is answered, and nothing else until the finish; the finish carries no error.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/frame.rs
  id: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/id.rs
  source: diverge-sdk-rs/src/shared/containers/response/source.rs
  volume_held: diverge-sdk-rs/src/shared/containers/response/volume_held.rs
  volume_mounted: diverge-sdk-rs/src/shared/containers/response/volume_mounted.rs
  volume_fuse_served: diverge-sdk-rs/src/shared/containers/response/volume_fuse_served.rs
  volume_mount_unsupported: diverge-sdk-rs/src/shared/containers/response/volume_mount_unsupported.rs
  volume_mode: diverge-sdk-rs/src/shared/containers/response/volume_mode.rs
---

The server sends the id, with the name the container's MCP server
gives itself; or one of six refusals — the server's
refusal to run containers, or the volume that refused the run,
named, and why; or the word that the nonce check failed; or an error; and, after the id,
zero or more periods of activity: for each, the word that an MCP
exchange is in flight where none was, and the word that the last in
flight was answered, for the life of the run. The response finish ends the
scope. No frame bearing the scope follows the finish.

```text
[0][id JSON …]                          once, when the container is running: the id, the source and the name
[1][volume-held JSON …]                 once, when an operation holds a named volume
[2][volume-mounted JSON …]              once, when a running container holds a named volume and the server mounts a volume of its mode once
[3][volume-fuse-served JSON …]          once, when a FUSE serve holds a named volume and the server does not mount a volume of its mode beside one
[4][volume-mount-unsupported JSON …]    once, when the server does not mount a volume of a named volume's mode
[5][volume-mode JSON …]                 once, when a named volume is not in the mode its mount names
[6][error JSON …]                       once, when it is not running for another reason
[7]                                     active: an exchange is in flight where none was
[8]                                     inactive: the last exchange in flight was answered
[9]                                     unsupported: once, when the server runs no containers
[10]                                    proof failed: once, when the nonce check failed
```

- **The sequence.** Before the id, the server sends no response.
  The first response is the id, one of the six refusals,
  `ProofFailed`, or an error. A refusal, `ProofFailed` and an error
  before the id are each followed by the response finish, and the container is not running and will not
  be. After the id, the server sends zero or more periods of
  activity, and no other response until the finish. A
  period of activity is exactly one response whose payload is the
  byte `7` and nothing else, followed by exactly one response whose
  payload is the byte `8` and nothing else. The finish carries no error: a run
  that ended after its id ended by the client's cancel, by the
  container's own end, or by the client's
  connection ending. A response finish that no response precedes
  states that the request was not served, as
  [Endpoints](../../) provides, or that the run ended before the
  server had an id to send.
- **The id.** A payload whose first byte is `0` carries the id after
  that byte as JSON, an object of exactly three members: `id`, a
  string; `source`, the source from which the server obtained the
  image, as [Image sources](../../#image-sources) defines it:
  exactly the string `"store"`, exactly the string `"client"`, or an
  object with the one member `registry`, an object with the one
  member `reference`, a string; and `name`, a string. The server sends it after every FUSE mount is complete and after the
  container is registered, as [containers.tools.run](../)
  states.
- **The name.** `name` is the name the container's MCP server gives
  itself, exactly as the proxy stated it in the `Begun` of the
  [tools.begin](../../../08_Container%20Proxy%20Endpoints/02_tools.begin/02_Response/)
  scope. It is always present. The server carries it as the proxy
  sent it, does not fold it, and reads nothing of it. The id of an
  [agents run](../../01_containers.agents.run/02_Response/) has no
  such member: an agent container serves no MCP server of its own.
  A client that merges the container's tools into the list of an
  agent names them under this name, folded as the
  [tools.begin response](../../../08_Container%20Proxy%20Endpoints/02_tools.begin/02_Response/)
  states.
- **The refusals, and their order.** A server that does not hold
  out [`containers`](../../../06_Capabilities/#containers) sends the byte `9`
  before it decides anything else. Every other server decides
  the bytes `1` to `5` for each distinct `volume_name` the request
  names, in the order first named, in the order
  [Capabilities](../../../06_Capabilities/#the-hold) states, the first rule that
  applies deciding; a refusal of any volume gives back every volume
  held for the request before it. Every refusal is sent before the
  server fetches or deploys anything, the finish follows it, and the
  container was not started.
- **Volume held.** A payload whose first byte is `1` carries, after
  that byte as JSON, an object with the member `name`, a string: the
  `volume_name` of a volume the request named that is under a
  [volumes.stat](../../05_volumes.stat/),
  [volumes.read](../../06_volumes.read/),
  [volumes.write](../../07_volumes.write/),
  [volumes.filetree](../../08_volumes.filetree/),
  [volumes.edit](../../13_volumes.edit/) or
  [volumes.delete](../../14_volumes.delete/) at the time of the
  request.
- **Volume mounted.** A payload whose first byte is `2` carries, after
  that byte as JSON, an object with the member `name`, a string: the
  `volume_name` of a volume the request named that a running
  container of the client holds at the time of the request, on a
  server whose [mode object](../../../06_Capabilities/#the-mode-object) for the
  volume's mode has `mount_many` `false`. A volume a running
  container holds does not refuse a run where `mount_many` is `true`.
- **Volume FUSE served.** A payload whose first byte is `3` carries,
  after that byte as JSON, an object with the member `name`, a
  string: the `volume_name` of a volume the request named that a
  [volumes.fuse_serve](../../09_volumes.fuse_serve/) of the
  client holds at the time of the request, on a server whose mode
  object for the volume's mode has `mount_and_fuse_serve` `false`. A
  volume a FUSE serve holds does not refuse a run where
  `mount_and_fuse_serve` is `true`.
- **Volume mount unsupported.** A payload whose first byte is `4`
  carries, after that byte as JSON, an object with the member `name`,
  a string: the `volume_name` of a volume the request named whose
  `mode` the server holds out no mode object for, or whose mode
  object has `mount` `false`. The volume is as it was.
- **Volume mode.** A payload whose first byte is `5` carries, after
  that byte as JSON, an object with the members `name`, a string, and
  `mode`, a string: the `volume_name` of a volume the request named
  under a `mode` the volume is not in, and the mode the volume is in,
  as the client's listing reports it, one of `persistent`,
  `ephemeral` and `read_only`. The volume is as it was. A request
  naming one volume under two modes is answered the same way, with
  the mode the volume is in.
- **Unsupported.** A payload that is the byte `9` and nothing else
  states that the server runs no containers: the member
  [`containers`](../../../06_Capabilities/#containers) of its `capabilities`
  object is `false` or absent. The server sends it as the first and only
  response, for every request whose payload decodes, before it
  checks the request, holds any volume, fetches anything or deploys
  anything, and the response finish follows it.
- **Proof failed.** A payload that is the byte `10` and nothing else
  states that the server consulted the client for the image and that
  the nonce check that [Possession](../../../10_Shared/01_Possession/) defines
  failed. The server sends it as the first and only response, after
  the [oci-prove](../04_Server%20Channels/17_OCI%20prove/) channel of the check has
  ended and before it deploys anything, and the response finish
  follows it. The container was not started, and the server has
  removed what [Image sources](../../#image-sources) states.
- **The error.** A payload whose first byte is `6` carries an error
  after that byte, exactly one JSON value in the form defined on the
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  The server sends it only before the id, and this revision
  prescribes nothing about its content.
- **Active and inactive.** A payload that is the byte `7` and
  nothing else states that an MCP exchange is in flight where none
  was: one of the four exchanges the client opens into the
  container's own MCP server — on an
  [mcp-list-tools](../03_Client%20Channels/08_MCP%20list%20tools/),
  [mcp-list-resources](../03_Client%20Channels/09_MCP%20list%20resources/),
  [mcp-call-tool](../03_Client%20Channels/10_MCP%20call%20tool/) or
  [mcp-read-resource](../03_Client%20Channels/11_MCP%20read%20resource/)
  channel; an
  [mcp-notifications](../03_Client%20Channels/12_MCP%20notifications/)
  channel is no exchange — is about to be delivered, and none was in
  flight. A payload that is the byte `8` and nothing else states that the last
  exchange in flight was answered. The server sends each exactly as the proxy sent
  it on the
  [begin response](../../../08_Container%20Proxy%20Endpoints/02_tools.begin/02_Response/),
  where the proxy produces both and relays neither from the program.
  The server sends no byte `7` before the id, none while a period of
  activity is open, and no byte `8` while none is.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` to `10`, a payload whose bytes after `0` do not parse
  as the id, a payload whose bytes after `1`, `2`, `3`, `4` or `5` do
  not parse as that refusal, and a payload whose bytes after `6` are not
  one JSON value are malformed. A payload whose first byte is `7` is
  read by that byte alone; bytes after it are not read. A payload
  whose first byte is `8`, `9` or `10` is read the same way.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/id.rs`:

```rust
{{ id }}
```

and by `diverge-sdk-rs/src/shared/containers/response/source.rs`:

```rust
{{ source }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_held.rs`:

```rust
{{ volume_held }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mounted.rs`:

```rust
{{ volume_mounted }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_fuse_served.rs`:

```rust
{{ volume_fuse_served }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mount_unsupported.rs`:

```rust
{{ volume_mount_unsupported }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mode.rs`:

```rust
{{ volume_mode }}
```
