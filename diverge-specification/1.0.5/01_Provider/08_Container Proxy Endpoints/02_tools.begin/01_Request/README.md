---
summary: 'The payload is the tag byte 1 followed by the request as JSON: the arguments, as the image defines them, the id of the template the container is made from, which record of that template the container is, and the image the container runs, which the client supplies from the run request that made the container.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/request/frame.rs
---

```text
[1][request JSON …]
```

- **`arguments`.** A JSON value: the `arguments` of the
  [containers.tools.run](../../../09_Endpoints/02_containers.tools.run/01_Request/)
  request that made the container, verbatim. What the value may be,
  the image's `/.diverge/DIVERGE.md` defines, as
  [Document](../../../10_Shared/02_Document/) states.
- **`template`.** A string: the `template` of the
  [containers.tools.run](../../../09_Endpoints/02_containers.tools.run/01_Request/)
  request that made the container, verbatim: the id of the template
  the container is made from, which the server hands to the
  container's program with the arguments and reads for nothing
  else.
- **`index`, `owner`.** Exactly one of the two members, beside
  `template`: the member of that name of the
  [containers.tools.run](../../../09_Endpoints/02_containers.tools.run/01_Request/)
  request that made the container, verbatim. A tool is named by its
  template and its owner and has no index, so the request of a tool
  container carries `owner`. The server hands the member to the
  container's program with the template, and with the `kind` `tool`,
  which the server supplies itself, and reads the member for nothing
  else.
- **`image`.** An object of two fields: `{"digest":…,"references":…}`,
  the `image` of the
  [containers.tools.run](../../../09_Endpoints/02_containers.tools.run/01_Request/)
  request that made the container, verbatim: the image the container
  runs. `digest` is the manifest digest; `references` is absent when
  empty. The client supplies the value. The client is the provider's
  server that served that request and deployed the container from
  that image, and it sends the `image` of that request and no other
  value. No other party supplies the value, and no other request
  carries it to the server. The server hands it to the container's
  program with the arguments and the template, and reads it for
  nothing else.
- **Once, and first.** The client sends this request before any other
  request on the connection, and never again on it.
- **Malformed.** A payload that does not decode as stated is answered
  by a response finish that no response precedes.

The request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/request/frame.rs`:

```rust
{{ frame }}
```
