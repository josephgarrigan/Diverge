---
summary: 'The server sends the snapshot, one response, and one response per change, until the finish that answers the cancel; or one error, or that a frame is too large, and the finish.'
files:
  server_response_frame: diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/server/response/frame.rs
  filetree_response_frame: diverge-sdk-rs/src/shared/filetree/response/frame.rs
  node: diverge-sdk-rs/src/shared/filetree/response/node.rs
---

```text
[0][filetree frame, postcard …]    the snapshot, or one change
[1][error JSON …]                  the tree cannot be watched
[2]                                the snapshot, or one change, is too large
```

- **The sequence.** Zero or more responses whose first byte is `0` —
  the first a snapshot, a snapshot again after lost events, and one
  per change otherwise — followed by the response finish when the
  client has sent the cancel or the server ends; or the responses sent
  so far, exactly one response whose first byte is `1` or `2`, and the
  response finish.
- **The frame.** The bytes after the byte `0` are one frame of the
  [filetree](../../../09_Endpoints/01_containers.agents.run/03_Client%20Channels/02_Filetree/)
  stream, in the postcard encoding that channel states.
- **A finish with nothing.** A response finish that no response
  precedes states that the server could not read the request.
- **Too large.** The payload is the byte `2` and nothing else. It
  stands in the place of a filetree frame of more than 67108864 bytes,
  a snapshot or one change, no part of which is sent. It is the last
  response, and the response finish follows it: the tree without that
  frame is not the tree of the container.

The response is defined by `diverge-sdk-rs/src/container_proxy/outside/endpoints/filesystem/tree/server/response/frame.rs`:

```rust
{{ server_response_frame }}
```

and by `diverge-sdk-rs/src/shared/filetree/response/frame.rs`:

```rust
{{ filetree_response_frame }}
```

and by `diverge-sdk-rs/src/shared/filetree/response/node.rs`:

```rust
{{ node }}
```
