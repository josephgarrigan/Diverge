---
summary: 'A request on the container proxy connection opens a scope for exactly one of nine endpoints, designated by the tag byte that begins its payload; a request the server cannot read is answered by a bare response finish.'
files:
  client_request: diverge-sdk-rs/src/container_proxy/outside/endpoints/client_request.rs
---

A [request](../03_Frames/03_Scopes/) the client sends on the connection of
the [Container Proxy](../07_Container%20Proxy/) opens a scope for exactly one
**endpoint**. The request's payload begins with a single tag byte
designating the endpoint; the remainder of the payload is the
endpoint's request content, in the form the endpoint defines.

| Tag | Endpoint |
|-----|----------|
| `0` | [agents.begin](01_agents.begin/) |
| `1` | [tools.begin](02_tools.begin/) |
| `2` | unused |
| `3` | [filesystem.tree](04_filesystem.tree/) |
| `4` | [filesystem.read](05_filesystem.read/) |
| `5` | [filesystem.write](06_filesystem.write/) |
| `6` | unused |
| `7` | [exec](08_exec/) |
| `8` | [terminal](09_terminal/) |
| `9` | [frontend](10_frontend/) |
| `10` | [api](11_api/) |

The tag values are normative as tabulated. Each endpoint has its own
section. Every section of this layer states requirements of the server
— the proxy — only: a sentence describing what the client sends states
the input the server serves, and imposes no requirement on the client
beyond those the [Endpoints](../09_Endpoints/) layer states of the
provider's server.

- **The parties.** The provider's server is the **client** of the
  connection and the proxy is the **server**, in the sense of
  [Frames](../03_Frames/): the client sends the frame types that layer
  defines for a client, and the server sends the frame types that
  layer defines for a server. Every page of this layer uses the two
  words so, and the crate names the client's traffic `client` and the
  server's traffic `server` under every endpoint.
- **The channels.** The channels the client opens on a scope are
  listed under the endpoint's Client Channels section; the channels
  the server opens are listed under its Server Channels section, as
  the [Endpoints](../09_Endpoints/) layer lists them. Each
  channel is its own section, as [Channels](../03_Frames/04_Channels/)
  provides. The numbering of a channel is its opener's, per scope,
  and a channel number of one opener means nothing to the other.
- **An unreadable request is answered, not dropped.** A request whose
  payload the server cannot read — no tag, a tag this table does not
  list, or content that does not conform to the endpoint's form — is
  answered by a response finish that no response precedes. The server
  sends nothing else for it.
- **The unused values.** The tag values `2` and `6` designate no
  endpoint. A request whose payload begins with one of the two is a
  request whose tag this table does not list.
- **Growth is new tag values.** A future endpoint is a new tag value
  in this table. No tag value listed here changes its endpoint.
- **Notation.** The JSON forms and the byte layouts of this layer are
  read as [Notation](../09_Endpoints/#notation) provides.

The requests are defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/client_request.rs`:

```rust
{{ client_request }}
```
