---
summary: 'The payload of the channel request: the tag byte 11 and the question as JSON: who makes the request, the path of the request and its body.'
files:
  frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs
  request: diverge-sdk-rs/src/shared/containers/authorizer/request/request.rs
  creator: diverge-sdk-rs/src/civilization/creator/creator.rs
---

```text
[11][question JSON …]
```

After the tag, exactly one JSON object of exactly three members,
running to the end of the frame.

- **`caller`.** An object: who makes the request, in the form the
  [Authorizer](../../../../../../02_Images/07_Tool/05_Authorizer/#the-caller) page
  of the Images part states.
- **`path`.** A string: the path of the request.
- **`request`.** Any JSON value: the body of the request, whole.
- **Not read.** The server puts the three members as the client sent them,
  and decides nothing by any of them.
- **Malformed.** A channel request whose payload does not decode as
  stated is answered by a channel response finish that no channel
  response precedes, and the server does nothing else for it.

The channel request is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/tools/begin/client/channel_request/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/authorizer/request/request.rs`:

```rust
{{ request }}
```

and by `diverge-sdk-rs/src/civilization/creator/creator.rs`:

```rust
{{ creator }}
```
