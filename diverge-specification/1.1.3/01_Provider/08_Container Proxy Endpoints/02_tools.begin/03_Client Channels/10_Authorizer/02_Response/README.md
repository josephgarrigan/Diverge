---
summary: 'The one channel response the server sends: the program’s answer, an error, or that the answer is too large; the channel response finish follows it.'
files:
  frame: diverge-sdk-rs/src/shared/containers/authorizer/response/frame.rs
  answer: diverge-sdk-rs/src/shared/containers/authorizer/response/answer.rs
---

```text
[0][answer JSON …]    the program's answer
[1][error JSON …]     the program gave no answer
[2]                   the program's answer is too large
```

```json
{"authorized":true}
```

```json
{"authorized":false,"message":"Only the agents tagged crew may be listed."}
```

The server sends exactly one channel response, followed by the channel
response finish. No channel response follows it.

- **The answer.** After the byte `0`, exactly one JSON object that has
  the member `authorized`, a boolean, running to the end of the frame:
  whether the program authorizes the request. The object has the
  member `message`, a string, where the program answered with one.
- **The error.** After the byte `1`, exactly one JSON value in the
  form defined on the [images.list response](../../../../../09_Endpoints/15_images.list/02_Response/)
  page. The program answered with a status outside the range `200` to
  `299`, answered with a body that is no answer, or was not reached.
- **Too large.** The payload is the byte `2` and nothing else. The
  program answered with a body, or the server has an error, of more
  than 67108864 bytes. No part of it is sent. The program gave no
  answer that authorizes the request.
- **Nothing before the finish.** A channel response finish that no
  channel response precedes states that the server did not serve the
  question.

The channel response is defined by `diverge-sdk-rs/src/shared/containers/authorizer/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/authorizer/response/answer.rs`:

```rust
{{ answer }}
```
