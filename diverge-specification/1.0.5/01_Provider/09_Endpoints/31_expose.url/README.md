---
summary: 'Tag 30: a client asks for the base URL of its identity; the server sends exactly one response, the base URL beneath which every exposure of that identity is reached, or the unsupported response, and the scope finishes.'
---

A client opens the scope with a request whose payload is the tag byte
`30` and nothing more. The server sends exactly one response: the
base URL of the identity of the connection, or the unsupported
response when the server does not hold out
[`expose`](../../06_Capabilities/#expose). The response finish
follows the response, and no frame follows the finish.

- **The request.** The request carries no parameter; the tag is the
  whole of it. [Request](01_Request/) states its form.
- **The response.** The base URL, or the unsupported response.
  [Response](02_Response/) states its form.
- **The identity.** The base URL is the base URL of the identity of
  the connection on which the scope was opened, as the
  [authorization](../../04_Authorization/) established it. The
  request names no identity.
- **Answered whatever is exposed.** The server answers the base URL
  whether or not the identity has an exposure open.
- **The same for the identity.** Every base URL the server answers
  one identity is the same string, on every connection, for as long
  as the server runs.
- **Distinct between identities.** The base URLs the server answers
  two identities differ. This revision prescribes nothing about how a
  server makes them differ.
- **The URL of an exposure.** The URL of an exposure is the base URL
  of the identity that opened it, followed by `/`, followed by the
  exposure's path, as [expose.run](../32_expose.run/) states. The
  base URL does not end with `/`.
