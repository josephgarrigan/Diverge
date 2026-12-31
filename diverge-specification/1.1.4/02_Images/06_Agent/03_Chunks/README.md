---
summary: 'A chunk is one JSON object, one event of a loop, told from every other kind by its member type, which is exactly one of fifteen strings: six that the assistant says, one a tool answers, five that are the parts of a message, two of a structured decision, and one of the run itself.'
files:
  chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/chunk.rs
  user_parts: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_parts.rs
  assistant_text: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_text_content_chunk.rs
  assistant_tool_call: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_tool_call_chunk.rs
  tool_response: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/tool_response_chunk.rs
  user_text: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_text_content_chunk.rs
  notification: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/notification_chunk.rs
---

A **chunk** is one event of a [loop](../#the-loop): exactly one JSON
object. The stream that answers a [`POST /run`](../01_Run/) is chunks
and nothing else. This section states the form every chunk has, the
fifteen kinds, the order of a stream, and what a chunk carries under
`_meta`.

## The form

- **One JSON object.** A chunk is exactly one JSON object.
- **`type`.** Every chunk has the member `type`, a string. Its value
  is exactly one of the fifteen strings this section states, and it
  states which kind the chunk is. An object whose `type` is none of
  them is not a chunk.
- **No wrapper.** The object is the event itself. No member wraps it,
  and no member besides `type` states its kind.
- **`_meta`.** Every chunk may have the member `_meta`, a JSON
  object. [Who spoke](#who-spoke) states what it carries.

## The fifteen kinds

### What the assistant says

| `type` | The chunk is | Members besides `type` |
|--------|--------------|------------------------|
| `assistant_reasoning` | reasoning of the model | the members of an MCP text content block |
| `assistant_text_content` | text from the model | the members of an MCP text content block |
| `assistant_refusal` | the model declining | the members of an MCP text content block |
| `assistant_image_content` | an image from the model | the members of an MCP image content block |
| `assistant_audio_content` | audio from the model | the members of an MCP audio content block |
| `assistant_tool_call` | the model calling a tool | `id`, a string; `name`, a string; `arguments`, a string, optional |
| `tool_response` | the result of a tool | `id`, a string, and the members of an MCP result of `tools/call` |

- **A delta.** A chunk whose `type` is `assistant_reasoning`,
  `assistant_text_content` or `assistant_refusal` carries a piece of
  text. Consecutive chunks of one kind on one thread are one text:
  their `text` members, joined in order.
- **A tool call in pieces.** The `arguments` of a tool call may be
  sent in pieces. Chunks whose `type` is `assistant_tool_call` and
  whose `id` is the same are one call: their `arguments`, joined in
  order, are the arguments of the call, as JSON text.
- **`id`.** The `id` of a `tool_response` is the `id` of the
  `assistant_tool_call` it answers.
- **In the loop of the call.** The program sends a `tool_response` in
  the stream that carried the `assistant_tool_call` it answers, and
  never in the stream of a later loop. A caller may treat a
  `tool_response` of a later loop as the answer to no call, whatever
  its `id` is.
- **`logprobs`.** A chunk whose `type` is `assistant_reasoning`,
  `assistant_text_content` or `assistant_refusal` may have the member
  `logprobs`, an array.
- **`parent_tool_call_id`.** Each of the seven kinds of this table
  may have the member `parent_tool_call_id`, a string. A chunk
  without it is of the main thread of the loop. A chunk with it was
  produced by a sub-agent, and the value is the `id` of the tool call
  whose sub-agent produced it. A sub-agent of a sub-agent states the
  `id` of the call that started it, and not that of an earlier one.

### The user parts

| `type` | The chunk is | Members besides `type` |
|--------|--------------|------------------------|
| `user_text_content` | a text block of a message | `key`, where the chunk has it, and the members of an MCP text content block |
| `user_image_content` | an image block of a message | `key`, where the chunk has it, and the members of an MCP image content block |
| `user_audio_content` | an audio block of a message | `key`, where the chunk has it, and the members of an MCP audio content block |
| `user_resource` | an embedded resource of a message | `key`, where the chunk has it, and the members of an MCP embedded resource |
| `user_resource_link` | a resource link of a message | `key`, where the chunk has it, and the members of an MCP resource link |

- **One chunk for each block.** The program reports a message it has
  taken as one chunk for each content block of the message, in the
  order of the message's `content`.
- **`key`.** Each of those chunks may have the member `key`, a
  string. A chunk that has it states the `key` of the message it is a
  part of, exactly as the request that carried the message stated it.
  A chunk without it is a part of no message the run was handed: the
  program omits `key` from the parts of a message that it reports in a
  run other than the run the message was taken into.
- **Whole, and not a delta.** A user part is the whole block. It is
  not sent in pieces.
- **A message is its run of parts.** The parts of one message are
  consecutive. The parts of two messages taken together are sent in
  the order of the messages.
- **Every message taken is reported.** The program reports every
  message it takes: those a `POST /run` carried, and those the loop
  takes from its [queue](../02_Enqueue/#the-queue).

### A structured decision

| `type` | The chunk is | Members besides `type` |
|--------|--------------|------------------------|
| `user_structured_decisions` | a decision the loop takes: the one it started on, or one handed to it later | `key`, `content` and `questions`, as the decision stated them |
| `structured_decisions_response` | the answers to one decision | `key`, the key of the decision answered, and `decisions`, a JSON object |

[Structured Decisions](../04_Structured%20Decisions/) states both.

### The run

| `type` | The chunk is | Members besides `type` |
|--------|--------------|------------------------|
| `notification` | something about the loop itself | `is_fatal`, a boolean, and `message`, any JSON value |

- **A fatal notification.** A `notification` whose `is_fatal` is
  `true` states that the loop has failed. The program sends no chunk
  after it, and ends the stream.
- **A notification that is not fatal.** A `notification` whose
  `is_fatal` is `false` states something of the loop, and the loop
  goes on.
- **Not of a thread.** A `notification`, and a chunk of a structured
  decision, has no `parent_tool_call_id`.

## The order

- **What the request carried, first.** The first chunks of a stream
  report what the `POST /run` carried, before any other chunk: the
  user parts of each of its messages, or the one
  `user_structured_decisions`. A `POST /run` whose `type` is
  `autonomous` carried nothing, and no chunk reports it.
- **In the order produced.** The program sends every other chunk in
  the order in which the event it reports occurred.
- **Messages taken later.** The user parts of the messages a loop
  takes from its queue are sent at the point in the stream at which
  the loop took them.
- **Decisions taken later.** The `user_structured_decisions` chunk of
  a decision a loop takes from its queue is sent at the point in the
  stream at which the loop took it. The answers to a decision follow
  its `user_structured_decisions` chunk in the same stream, and the answers to several
  decisions may come in any order.
- **Nothing after the end.** The program sends no chunk after it has
  ended the stream.

## Who spoke

- **The key.** A caller states which agent said a chunk under the
  `_meta` member `diverge.network`. The value is one JSON object
  whose member `kind` is exactly `agent`, with the `image`, the
  `template` and the `index` of the agent, and its `name` where it
  has one.
- **The caller sets it.** The caller sets the key on each chunk as it
  keeps the chunk. The proxy and the provider's server relay each
  chunk as the program wrote it and set nothing in it.
- **The program need not set it.** A value the program writes under
  the key is replaced by the caller. Every other member of `_meta` is
  kept as the program wrote it.

A chunk is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/chunk.rs`:

```rust
{{ chunk }}
```

The parts of a message are defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_parts.rs`:

```rust
{{ user_parts }}
```

Text of the assistant is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_text_content_chunk.rs`:

```rust
{{ assistant_text }}
```

A tool call is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/assistant_tool_call_chunk.rs`:

```rust
{{ assistant_tool_call }}
```

A tool's result is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/tool_response_chunk.rs`:

```rust
{{ tool_response }}
```

A text part of a message is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_text_content_chunk.rs`:

```rust
{{ user_text }}
```

A notification is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/notification_chunk.rs`:

```rust
{{ notification }}
```
