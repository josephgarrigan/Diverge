---
summary: 'The server sends the id, with the name the container’s MCP server gives itself, the refusal to run containers, the failed nonce check, an error, or that the name or the error is too large, as the first response; after the id it sends active whenever an exchange is in flight where none was and inactive whenever the last in flight is answered, and nothing else until the finish; the finish carries no error.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/frame.rs
  id: diverge-sdk-rs/src/provider/endpoints/containers/tools/run/server/response/id.rs
  source: diverge-sdk-rs/src/shared/containers/response/source.rs
---

The server sends the id, with the name the container's MCP server gives
itself; or its refusal to run containers; or the word that the nonce
check failed; or an error; and, after the id, zero or more periods of
activity: for each, the word that an MCP exchange is in flight where
none was, and the word that the last in flight was answered, for the
life of the run. The response finish ends the scope. No frame bearing
the scope follows the finish.

```text
[0][id JSON …]                          once, when the container is running: the id, the source and the name
[6][error JSON …]                       once, when it is not running for another reason
[7]                                     active: an exchange is in flight where none was
[8]                                     inactive: the last exchange in flight was answered
[9]                                     unsupported: once, when the server runs no containers
[10]                                    proof failed: once, when the nonce check failed
[11]                                    too large: the name or the error is not sent
```

- **The sequence.** Before the id, the server sends no response. The
  first response is the id, `Unsupported`, `ProofFailed`, an error, or
  `TooLarge`. `Unsupported`, `ProofFailed`, an error and `TooLarge`
  before the id are each followed by the response finish, and the
  container is not running and will not be. After the id, the server
  sends zero or more periods of activity, and no other response until
  the finish. A period of activity is exactly one response whose
  payload is the byte `7` and nothing else, followed by exactly one
  response whose payload is the byte `8` and nothing else. The finish
  carries no error: a run that ended after its id ended by the
  client's cancel, by the container's own end, or by the client's
  connection ending. A response finish that no response precedes
  states that the request was not served, as [Endpoints](../../)
  provides, or that the run ended before the server had an id to send.
- **The id.** A payload whose first byte is `0` carries the id after
  that byte as JSON, an object of exactly three members: `id`, a
  string; `source`, the source from which the server obtained the
  image, as [Image sources](../../#image-sources) defines it:
  exactly the string `"store"`, exactly the string `"client"`, or an
  object with the one member `registry`, an object with the one
  member `reference`, a string; and `name`, a string. The server sends it after
  the container is registered, as [containers.tools.run](../)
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
- **The unused values.** The byte values `1` to `5` designate no
  response, and the server sends no response whose first byte is one
  of the five.
- **Unsupported.** A payload that is the byte `9` and nothing else
  states that the server runs no containers: the member
  [`containers`](../../../06_Capabilities/#containers) of its `capabilities`
  object is absent. The server sends it as the first and only
  response, for every request whose payload decodes, before it
  checks the request, fetches anything or deploys anything, and the
  response finish follows it. The container was not started.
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
  [images.list response](../../15_images.list/02_Response/) page.
  The server sends it only before the id, and this revision
  prescribes nothing about its content.
- **Too large.** A payload that is the byte `11` and nothing else
  states that the name the container's MCP server gives itself, or the
  error with which the container did not begin, is more than 67108864
  bytes, and no part of it is sent. The server sends it as the first
  and only response, where the proxy sent its own. The response finish
  follows it, and the container is not running.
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
  is none of `0` and `6` to `11`, a payload whose bytes after `0` do
  not parse as the id, and a payload whose bytes after `6` are not
  one JSON value are malformed. A payload whose first byte is `7` is
  read by that byte alone; bytes after it are not read. A payload
  whose first byte is `8`, `9`, `10` or `11` is read the same way.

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
