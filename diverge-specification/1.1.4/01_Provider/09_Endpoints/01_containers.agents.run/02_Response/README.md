---
summary: 'The server sends the id, the refusal to run containers, the failed nonce check, an error, or that the error is too large, as the first response; after the id it sends active before each loop, the agent’s chunks as they come, and inactive after the loop, and nothing else until the finish; the finish carries no error.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/frame.rs
  id: diverge-sdk-rs/src/shared/containers/response/id.rs
  source: diverge-sdk-rs/src/shared/containers/response/source.rs
  chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/chunk.rs
  user_parts: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_parts.rs
  user_text_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_text_content_chunk.rs
  user_image_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_image_content_chunk.rs
  user_audio_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_audio_content_chunk.rs
  user_resource_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_resource_chunk.rs
  user_resource_link_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_resource_link_chunk.rs
  assistant_text_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_text_content_chunk.rs
  assistant_reasoning_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_reasoning_chunk.rs
  assistant_refusal_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_refusal_chunk.rs
  assistant_tool_call_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_tool_call_chunk.rs
  assistant_image_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_image_content_chunk.rs
  assistant_audio_content_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_audio_content_chunk.rs
  tool_response_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/tool_response_chunk.rs
  user_structured_decisions_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_structured_decisions_chunk.rs
  structured_decisions_response_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/structured_decisions_response_chunk.rs
  decision: diverge-sdk-rs/src/shared/containers/structured_decisions/decision.rs
  question: diverge-sdk-rs/src/shared/containers/structured_decisions/question.rs
  choice_option: diverge-sdk-rs/src/shared/containers/structured_decisions/choice_option.rs
  answer: diverge-sdk-rs/src/shared/containers/structured_decisions/answer.rs
  notification_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/notification_chunk.rs
  logprobs: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/logprobs.rs
---

The server sends the id; or its refusal to run containers; or the word
that the nonce check failed; or an error; and, after the id, zero or
more loops: for each, the word that it began, the chunks the agent says
in it, and the word that it ended, for the life of the run. The response
finish ends the scope. No frame bearing the scope follows the finish.

```text
[0][id JSON …]                          once, when the container is running
[6][error JSON …]                       once, when it is not running for another reason
[7][chunk JSON …]                       zero or more, within a loop, for the life of the run
[8]                                     active: a loop began
[9]                                     inactive: that loop ended
[10]                                    unsupported: once, when the server runs no containers
[11]                                    proof failed: once, when the nonce check failed
[12]                                    too large: one chunk, or the error, is not sent
```

- **The sequence.** Before the id, the server sends no response. The
  first response is the id, `Unsupported`, `ProofFailed`, an error, or
  `TooLarge`. `Unsupported`, `ProofFailed`, an error and `TooLarge`
  before the id are each followed by the response finish, and the
  container is not running and will not be. After the id, the server
  sends zero or more loops, and no other response until the finish. A
  loop is exactly one response whose payload is the byte `8` and
  nothing else, followed by zero or more chunks, each as one response,
  in the order the proxy sent them, a `TooLarge` in the place of each
  that is too large, followed by exactly one response whose payload is
  the byte `9` and nothing else. The finish carries no error: a run
  that ended after its id ended by the client's cancel, by the
  container's own end, or by the client's connection ending. A
  response finish that no response precedes states that the request
  was not served, as [Endpoints](../../) provides, or that the run
  ended before the server had an id to send.
- **The id.** A payload whose first byte is `0` carries the id after
  that byte as JSON, an object with the member `id`, a string, and
  the member `source`, the source from which the server obtained the
  image, as [Image sources](../../#image-sources) defines it:
  exactly the string `"store"`, exactly the string `"client"`, or an
  object with the one member `registry`, an object with the one
  member `reference`, a string. The server sends it after
  the container is registered, as [containers.agents.run](../)
  states.
- **The unused values.** The byte values `1` to `5` designate no
  response, and the server sends no response whose first byte is one
  of the five.
- **Unsupported.** A payload that is the byte `10` and nothing else
  states that the server runs no containers: the member
  [`containers`](../../../06_Capabilities/#containers) of its `capabilities`
  object is absent. The server sends it as the first and only
  response, for every request whose payload decodes, before it
  checks the request, fetches anything or deploys anything, and the
  response finish follows it. The container was not started.
- **Proof failed.** A payload that is the byte `11` and nothing else
  states that the server consulted the client for the image and that
  the nonce check that [Possession](../../../10_Shared/01_Possession/) defines
  failed. The server sends it as the first and only response, after
  the [oci-prove](../04_Server%20Channels/21_OCI%20prove/) channel of the check has
  ended and before it deploys anything, and the response finish
  follows it. The container was not started, and the server has
  removed what [Image sources](../../#image-sources) states.
- **The error.** A payload whose first byte is `6` carries an error
  after that byte, exactly one JSON value in the form defined on the
  [images.list response](../../15_images.list/02_Response/) page.
  The server sends it only before the id, and this revision
  prescribes nothing about its content.
- **Too large.** A payload that is the byte `12` and nothing else
  states that the container's program produced a value of more than
  67108864 bytes, no part of which is sent. After the id, it stands in
  the place of exactly one chunk, and the loop goes on. Before the id,
  it stands in the place of the error with which the program refused
  its registration: it is the only response, the response finish
  follows it, and the container is not running. The server sends it
  where the proxy sent its own.
- **The chunk.** A payload whose first byte is `7` carries, after
  that byte as JSON, one chunk of the agent's conversation, exactly as
  the proxy sent it; the server does not read it. The server sends a
  chunk only after the id. A chunk is one of the forms the included
  files below define, told apart by its `type` member. A message of
  the client's lands as its user parts: one chunk per content block,
  its `type` the block's kind — `user_text_content`,
  `user_image_content`, `user_audio_content`, `user_resource`,
  `user_resource_link` — each carrying the message's `key` as the
  enqueue gave it, where the chunk has the member `key`, consecutive
  in the message's order. The first
  chunks the server sends after the id are the user parts of the
  message the loop started on, or of every message it started on,
  in the order sent. A loop that the agent's program asked for
  itself, by
  [`POST /autonomous`](../../../../02_Images/06_Agent/06_Autonomous/),
  started on no message, and no user part begins it. A structured decision of the client's lands as
  exactly one chunk, of type `user_structured_decisions`, which
  carries the decision's `key`, `content` and `questions` as the
  enqueue gave them: the first chunk the server sends of the run that
  the decision started, or a chunk of that run sent where the program
  took a decision enqueued onto it. A chunk of type
  `structured_decisions_response` carries the agent's answers to one
  decision: in its member `key`, the key of the decision it answers,
  and in its member `decisions`, an object with one member for each
  question the program answered, named by the question's `id`. The
  answers to several decisions of one run may come in any order. A
  chunk with no `key` answers no decision. The answers to a decision
  precede the byte `9` that ends the loop which took it, and a chunk of
  type `tool_response` precedes the byte `9` that ends the loop of the
  `assistant_tool_call` it answers. The server relays
  both as the proxy sent them and reads neither. A message's user
  parts mark it landing, and a
  `notification` chunk whose `is_fatal` is `true` marks a loop that
  ended in failure. No chunk marks the end of a loop: the byte `9`
  does.
- **Active and inactive.** A payload that is the byte `8` and
  nothing else states that a loop began: the agent's server answered
  the loop's `POST /run` with `2xx`. A payload that is the byte
  `9` and nothing else states that the loop ended: the event stream of that answer
  ended, cleanly or by failing. The server sends each exactly as the proxy sent
  it on the
  [begin response](../../../08_Container%20Proxy%20Endpoints/01_agents.begin/02_Response/),
  where the proxy produces both and relays neither from the agent's
  server. The server sends no byte `8` before the id, none while a
  loop is open, and no byte `9` while none is. Between a `9` and the
  next `8` the agent is idle; between an `8` and its `9` it is
  working, whether or not a chunk is sent.
- **Malformed.** A payload with no byte, a payload whose first byte
  is none of `0` and `6` to `12`, a payload whose bytes after `0` do
  not parse as the id, a payload whose bytes after `7`
  do not parse as a chunk, and a payload whose bytes after `6` are not
  one JSON value are malformed. A payload whose first byte is `8` is
  read by that byte alone; bytes after it are not read. A payload
  whose first byte is `9`, `10`, `11` or `12` is read the same way.

The response is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/frame.rs`:

```rust
{{ frame }}
```

and by `diverge-sdk-rs/src/shared/containers/response/id.rs`:

```rust
{{ id }}
```

and by `diverge-sdk-rs/src/shared/containers/response/source.rs`:

```rust
{{ source }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/chunk.rs`:

```rust
{{ chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_parts.rs`:

```rust
{{ user_parts }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_text_content_chunk.rs`:

```rust
{{ user_text_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_image_content_chunk.rs`:

```rust
{{ user_image_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_audio_content_chunk.rs`:

```rust
{{ user_audio_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_resource_chunk.rs`:

```rust
{{ user_resource_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_resource_link_chunk.rs`:

```rust
{{ user_resource_link_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_text_content_chunk.rs`:

```rust
{{ assistant_text_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_reasoning_chunk.rs`:

```rust
{{ assistant_reasoning_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_refusal_chunk.rs`:

```rust
{{ assistant_refusal_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_tool_call_chunk.rs`:

```rust
{{ assistant_tool_call_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_image_content_chunk.rs`:

```rust
{{ assistant_image_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_audio_content_chunk.rs`:

```rust
{{ assistant_audio_content_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/tool_response_chunk.rs`:

```rust
{{ tool_response_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_structured_decisions_chunk.rs`:

```rust
{{ user_structured_decisions_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/structured_decisions_response_chunk.rs`:

```rust
{{ structured_decisions_response_chunk }}
```

and by `diverge-sdk-rs/src/shared/containers/structured_decisions/decision.rs`:

```rust
{{ decision }}
```

and by `diverge-sdk-rs/src/shared/containers/structured_decisions/question.rs`:

```rust
{{ question }}
```

and by `diverge-sdk-rs/src/shared/containers/structured_decisions/choice_option.rs`:

```rust
{{ choice_option }}
```

and by `diverge-sdk-rs/src/shared/containers/structured_decisions/answer.rs`:

```rust
{{ answer }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/notification_chunk.rs`:

```rust
{{ notification_chunk }}
```

and by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/logprobs.rs`:

```rust
{{ logprobs }}
```
