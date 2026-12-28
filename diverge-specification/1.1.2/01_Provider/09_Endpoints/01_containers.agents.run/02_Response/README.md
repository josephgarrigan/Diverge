---
summary: 'The server sends the id, one of six refusals, the failed nonce check, or an error, as the first response; after the id it sends active before each loop, the agent’s chunks as they come, and inactive after the loop, and nothing else until the finish; the finish carries no error.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/frame.rs
  id: diverge-sdk-rs/src/shared/containers/response/id.rs
  source: diverge-sdk-rs/src/shared/containers/response/source.rs
  volume_held: diverge-sdk-rs/src/shared/containers/response/volume_held.rs
  volume_mounted: diverge-sdk-rs/src/shared/containers/response/volume_mounted.rs
  volume_fuse_served: diverge-sdk-rs/src/shared/containers/response/volume_fuse_served.rs
  volume_mount_unsupported: diverge-sdk-rs/src/shared/containers/response/volume_mount_unsupported.rs
  volume_mode: diverge-sdk-rs/src/shared/containers/response/volume_mode.rs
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

The server sends the id; or one of six refusals — the server's
refusal to run containers, or the volume that refused the run,
named, and why; or the word that the nonce check failed; or an error; and, after the
id, zero or more loops: for each, the word that it began, the chunks
the agent says in it, and the word that it ended, for the life of the run.
The response finish ends the scope. No frame bearing the scope
follows the finish.

```text
[0][id JSON …]                          once, when the container is running
[1][volume-held JSON …]                 once, when an operation holds a named volume
[2][volume-mounted JSON …]              once, when a running container holds a named volume and the server mounts a volume of its mode once
[3][volume-fuse-served JSON …]          once, when a FUSE serve holds a named volume and the server does not mount a volume of its mode beside one
[4][volume-mount-unsupported JSON …]    once, when the server does not mount a volume of a named volume's mode
[5][volume-mode JSON …]                 once, when a named volume is not in the mode its mount names
[6][error JSON …]                       once, when it is not running for another reason
[7][chunk JSON …]                       zero or more, within a loop, for the life of the run
[8]                                     active: a loop began
[9]                                     inactive: that loop ended
[10]                                    unsupported: once, when the server runs no containers
[11]                                    proof failed: once, when the nonce check failed
```

- **The sequence.** Before the id, the server sends no response.
  The first response is the id, one of the six refusals,
  `ProofFailed`, or an error. A refusal, `ProofFailed` and an error
  before the id are each followed by the response finish, and the container is not running and will not
  be. After the id, the server sends zero or more loops, and no other
  response until the finish. A loop is exactly one response whose
  payload is the byte `8` and nothing else, followed by zero or more
  chunks, each as one response, in the order the proxy sent them,
  followed by exactly one response whose payload is the byte `9` and
  nothing else. The finish carries no error: a run that ended after its id
  ended by the client's cancel, by the container's own end,
  or by the client's connection ending. A response
  finish that no response precedes states that the request was not
  served, as [Endpoints](../../) provides, or that the run ended
  before the server had an id to send.
- **The id.** A payload whose first byte is `0` carries the id after
  that byte as JSON, an object with the member `id`, a string, and
  the member `source`, the source from which the server obtained the
  image, as [Image sources](../../#image-sources) defines it:
  exactly the string `"store"`, exactly the string `"client"`, or an
  object with the one member `registry`, an object with the one
  member `reference`, a string. The server sends it after every FUSE mount is complete and after the
  container is registered, as [containers.agents.run](../)
  states.
- **The refusals, and their order.** A server that does not hold
  out [`containers`](../../../06_Capabilities/#containers) sends the byte `10`
  before it decides anything else. Every other server decides
  the bytes `1` to `5` for each distinct `volume_name` the request
  names, in the order first named, in the order
  [Capabilities](../../../06_Capabilities/#the-hold) states, the first rule that
  applies deciding; a refusal of any volume gives back every volume
  held for the request before it. Every refusal is sent before the
  server fetches or deploys anything, the finish follows it, and the
  container was not started.
- **Volume held.** A payload whose first byte is `1` carries, after
  that byte as JSON, an object with the member `name`, a string: the
  `volume_name` of a volume the request named that is under a
  [volumes.stat](../../05_volumes.stat/),
  [volumes.read](../../06_volumes.read/),
  [volumes.write](../../07_volumes.write/),
  [volumes.filetree](../../08_volumes.filetree/),
  [volumes.edit](../../13_volumes.edit/) or
  [volumes.delete](../../14_volumes.delete/) at the time of the
  request.
- **Volume mounted.** A payload whose first byte is `2` carries, after
  that byte as JSON, an object with the member `name`, a string: the
  `volume_name` of a volume the request named that a running
  container of the client holds at the time of the request, on a
  server whose [mode object](../../../06_Capabilities/#the-mode-object) for the
  volume's mode has `mount_many` `false`. A volume a running
  container holds does not refuse a run where `mount_many` is `true`.
- **Volume FUSE served.** A payload whose first byte is `3` carries,
  after that byte as JSON, an object with the member `name`, a
  string: the `volume_name` of a volume the request named that a
  [volumes.fuse_serve](../../09_volumes.fuse_serve/) of the
  client holds at the time of the request, on a server whose mode
  object for the volume's mode has `mount_and_fuse_serve` `false`. A
  volume a FUSE serve holds does not refuse a run where
  `mount_and_fuse_serve` is `true`.
- **Volume mount unsupported.** A payload whose first byte is `4`
  carries, after that byte as JSON, an object with the member `name`,
  a string: the `volume_name` of a volume the request named whose
  `mode` the server holds out no mode object for, or whose mode
  object has `mount` `false`. The volume is as it was.
- **Volume mode.** A payload whose first byte is `5` carries, after
  that byte as JSON, an object with the members `name`, a string, and
  `mode`, a string: the `volume_name` of a volume the request named
  under a `mode` the volume is not in, and the mode the volume is in,
  as the client's listing reports it, one of `persistent`,
  `ephemeral` and `read_only`. The volume is as it was. A request
  naming one volume under two modes is answered the same way, with
  the mode the volume is in.
- **Unsupported.** A payload that is the byte `10` and nothing else
  states that the server runs no containers: the member
  [`containers`](../../../06_Capabilities/#containers) of its `capabilities`
  object is absent. The server sends it as the first and only
  response, for every request whose payload decodes, before it
  checks the request, holds any volume, fetches anything or deploys
  anything, and the response finish follows it.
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
  [volumes.list response](../../04_volumes.list/02_Response/) page.
  The server sends it only before the id, and this revision
  prescribes nothing about its content.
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
  chunk with no `key` answers no decision. The server relays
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
  is none of `0` to `11`, a payload whose bytes after `0` do not
  parse as the id, a payload whose bytes after `1`, `2`, `3`, `4` or
  `5` do not parse as that refusal, a payload whose bytes after `7`
  do not parse as a chunk, and a payload whose bytes after `6` are not
  one JSON value are malformed. A payload whose first byte is `8` is
  read by that byte alone; bytes after it are not read. A payload
  whose first byte is `9`, `10` or `11` is read the same way.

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

and by `diverge-sdk-rs/src/shared/containers/response/volume_held.rs`:

```rust
{{ volume_held }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mounted.rs`:

```rust
{{ volume_mounted }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_fuse_served.rs`:

```rust
{{ volume_fuse_served }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mount_unsupported.rs`:

```rust
{{ volume_mount_unsupported }}
```

and by `diverge-sdk-rs/src/shared/containers/response/volume_mode.rs`:

```rust
{{ volume_mode }}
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
