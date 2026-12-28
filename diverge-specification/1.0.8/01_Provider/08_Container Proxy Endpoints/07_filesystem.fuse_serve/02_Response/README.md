---
summary: 'The server sends exactly one response: the byte 0 alone, Serving, after which the scope stays open until the client cancels it; or the byte 1 followed by an error as one JSON value, and the finish.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/server/response/frame.rs
---

The server sends exactly one response on the scope, and sends it
before it serves any channel.

```text
[0]                  serving: the directory is served, and the asks are answered
[1][error JSON …]    not served
```

- **The sequence.** Exactly one response, first. After a response
  whose payload is exactly the one byte `0`, the scope stays open:
  the server sends no other response on the scope, answers every
  channel the client opens as [Client Channels](../03_Client%20Channels/)
  states, and sends the response finish after the last answer when
  the client cancels. After a response whose first byte is `1`, the
  response finish follows the response, and no frame follows the
  finish.
- **The error.** A payload whose first byte is `1` carries an error
  after that byte, running to the end of the payload. The error is
  exactly one JSON value, in the form defined on the
  [volumes.list response](../../../09_Endpoints/04_volumes.list/02_Response/) page.
  This revision prescribes nothing about its content.
- **A finish with nothing.** A response finish that no response
  precedes states that the server could not read the request.

The response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/fuse_serve/server/response/frame.rs`:

```rust
{{ frame }}
```
