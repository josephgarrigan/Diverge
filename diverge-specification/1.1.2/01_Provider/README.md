---
summary: 'What a provider implements at revision 1.1.2: the Diverge Provider Protocol, which its server speaks with a caller, and the external interface of the container proxy, which its server speaks with the proxy inside every container it runs.'
---

This part of the specification defines what a provider implements. A
provider's server is a party to two connections, and this part
defines the protocol spoken on each. Every section of this part
defines a layer of one of the two protocols, or the forms that the
layers carry, and no section of this part defines anything else.

- **The Diverge Provider Protocol** is spoken on a connection between
  a caller and a provider's server. The caller is the client and the
  provider's server is the server.
- **The external interface of the container proxy** is spoken on the
  connection a provider's server opens to the proxy inside a
  container it runs. The provider's server is the client and the
  proxy is the server.

The two protocols share the WebSocket layer and the Frames layer.
The Shared layer defines what endpoints of either protocol link.
Every other layer but the Overview governs exactly one of the two,
as the table states.

| Section | Governs |
|---------|---------|
| [Overview](01_Overview/) | this part: its subject, its layers, and what binds |
| [WebSocket](02_WebSocket/) | both protocols |
| [Frames](03_Frames/) | both protocols |
| [Authorization](04_Authorization/) | the Diverge Provider Protocol |
| [Sealing](05_Sealing/) | the Diverge Provider Protocol |
| [Capabilities](06_Capabilities/) | the Diverge Provider Protocol |
| [Container Proxy](07_Container%20Proxy/) | the external interface of the container proxy |
| [Container Proxy Endpoints](08_Container%20Proxy%20Endpoints/) | the external interface of the container proxy |
| [Endpoints](09_Endpoints/) | the Diverge Provider Protocol |
| [Shared](10_Shared/) | the endpoints of either protocol that link a section of it |
