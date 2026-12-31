---
summary: 'A structured decision is content and one or more questions, each a choice, a score or a noul; a loop that one starts sends each decision back as a chunk as it takes it, takes further decisions by POST /enqueue and no chat message, answers each decision in exactly one structured_decisions_response chunk that carries its key, each answer a number or probabilities and nothing made of them, and ends when no decision is left.'
files:
  structured_decisions: diverge-sdk-rs/src/shared/containers/structured_decisions/mod.rs
  decision: diverge-sdk-rs/src/shared/containers/structured_decisions/decision.rs
  question: diverge-sdk-rs/src/shared/containers/structured_decisions/question.rs
  choice_option: diverge-sdk-rs/src/shared/containers/structured_decisions/choice_option.rs
  answer: diverge-sdk-rs/src/shared/containers/structured_decisions/answer.rs
  validate: diverge-sdk-rs/src/shared/containers/structured_decisions/validate.rs
  user_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_structured_decisions_chunk.rs
  response_chunk: diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/structured_decisions_response_chunk.rs
---

A **structured decision** is the second thing an agent is asked,
beside chat: a prompt and one or more typed questions, which the
program answers with numbers. This section states which programs are
asked one, the form of a decision, the loop one starts, and the form
of the answers.

## Which programs

- **By the document.** A program whose
  [document](../../02_Document/#the-members-of-an-agents) states
  `structured_decisions` as an object makes structured decisions. A
  program whose document states it as `false`, or does not state it,
  makes none.
- **A program that makes none refuses one.** A program that makes
  none and is handed a decision refuses the
  [`POST /run`](../01_Run/#the-status) or the
  [`POST /enqueue`](../02_Enqueue/#the-status) that carries it, with a
  status in the range `400` to `499`.

## The decision

A decision is the body of a `POST /run` or of a `POST /enqueue` whose
`type` is `structured_decisions`. Besides `type` it has exactly three
members.

| Member | Value | States |
|--------|-------|--------|
| `key` | a string | the caller's handle on the decision |
| `content` | an array of MCP content blocks | the prompt, in order, as the content of a chat message is |
| `questions` | an array of one or more questions | what is asked, in order |

### A question

A question is one JSON object whose member `type` is exactly `noul`,
exactly `choice` or exactly `score`.

| `type` | Members besides `type` | Asks for |
|--------|------------------------|----------|
| `noul` | `id`, `instructions` | exactly one number |
| `choice` | `id`, `instructions`, `options` | one among the options |
| `score` | `id`, `instructions`, `levels` | a place along the levels |

- **`id`.** A string: the caller's name for the question, and the
  member its answer is stated under.
- **`instructions`.** An array of MCP content blocks, in order: what
  is asked.
- **`options`.** An array of two or more options, in order. An option
  is an object of the member `value`, a string, and optionally the
  member `description`, an array of MCP content blocks. It has no
  other member.
- **`levels`.** An array of two or more levels, in order. A level is
  an array of MCP content blocks that describes it.
- **No other member.** A question has no member that its `type` does
  not state.

### What a caller's questions are held to

**Remark.** A caller that is the reference civilization hands a program no
decision whose questions break any of the following, so a program is
entitled to rely on them of that caller.

1. There is at least one question.
2. No `id` is the empty string, and no two questions have the same
   `id`.
3. The `instructions` of every question hold at least one content
   block that is not a text block whose text is the empty string.
4. A choice has at least two options. No `value` is the empty string,
   and no two options of one question have the same `value`. A
   `description` that is present holds at least one content block
   that is not a text block whose text is the empty string.
5. A score has at least two levels, and every level holds at least
   one content block that is not a text block whose text is the empty
   string.

## The loop a decision starts

A loop that a structured decision starts is not a turn of a
conversation. It is questions and their answers: the decision that
started it, and every decision the proxy hands it after.

1. **The decision, back.** The first chunk of the stream is exactly
   one chunk whose `type` is `user_structured_decisions`, with the
   `key`, the `content` and the `questions` of the decision as the
   request stated them.
2. **Further decisions.** The proxy hands the loop further decisions
   by [`POST /enqueue`](../02_Enqueue/), one decision to each request.
   The program sends exactly one chunk whose `type` is
   `user_structured_decisions` for each when it takes it, as for the
   first.
3. **Whatever else the program says.** The program may send
   reasoning and notifications, as in any other loop.
4. **The answers.** The program sends exactly one chunk whose `type`
   is `structured_decisions_response` for each decision it takes,
   carrying that decision's `key`. The program may answer several
   decisions at once, and may answer them in any order.
5. **The end.** The last look of the loop, as
   [Enqueue](../02_Enqueue/#the-queue) states it, closes the loop once
   every decision taken is answered and none is queued, and the
   program ends the stream.

- **Only decisions join it.** The proxy sends such a loop no chat
  message. A chat message waits for the loop to end, and everything
  the proxy holds after it waits with it.
- **It waits for any other loop to end.** The proxy starts such a
  loop only when no loop runs, and hands a decision by
  `POST /enqueue` only to such a loop. A loop that chat messages
  started, or that the program asked for by
  [`POST /autonomous`](../06_Autonomous/), is a loop that runs, and the
  decision waits for its end.
- **One at a time, where the program chooses.** A program that
  answers one decision at a time answers the `POST /enqueue` that
  carries the next decision once it has answered the decision before
  it, as [Enqueue](../02_Enqueue/#the-status) states. The proxy sends
  nothing further while a request is unanswered.
- **It goes before a run of the program's own.** Where no loop runs,
  the proxy holds a decision, and the program has asked for a run of
  its own, the proxy starts the loop on the decision first. The run
  of the program's own begins after that loop ends.
- **A loop that fails.** A loop that cannot answer says so in a
  [notification chunk](../03_Chunks/#the-run) whose `is_fatal` is
  `true`, sends no `structured_decisions_response` for a decision it
  has not answered, and ends the stream.

## The answers

The chunk whose `type` is `structured_decisions_response` has the
member `key` and the member `decisions`.

- **`key`.** A string: the `key` of the decision the chunk answers,
  as the decision carried it. The member is what ties the answers to
  their decision. A chunk with no `key`, or with a `key` that no
  decision the loop has taken and not yet answered carried, answers no
  decision.
- **In the loop of the decision.** The program answers a decision in
  the loop that took it, and never in a later loop. A caller may treat
  the answers of a later loop as the answers to no decision, whatever
  their `key` is.
- **`decisions`.** One JSON object, with exactly one member for each
  question of the decision. The name of each member is the `id` of a
  question. The value of each member is the answer to that question,
  in the form of the question's `type`.

| The question's `type` | The answer |
|-----------------------|------------|
| `noul` | `{"noul": <number>}` |
| `choice` | `{"probabilities": {"<value>": <number>, …}}`: one member for each option, named by the option's `value` |
| `score` | `{"probabilities": [<number>, …]}`: one number for each level, in the order of the levels |

- **Every question, at once.** The program answers every question of
  the decision in the one chunk. It does not answer some and leave
  others.
- **Numbers.** Every number is written as a JSON number, and never as
  a string.
- **Probabilities, and nothing made of them.** The answer to a choice
  names no winning option. The answer to a score states no score.
  Neither has any member besides `probabilities`, and an answer that
  has one is not an answer.
- **No member besides its own.** Each of the three forms has exactly
  the one member stated. An answer that has any other member is not
  an answer.

The structured decision is stated by `diverge-sdk-rs/src/shared/containers/structured_decisions/mod.rs`:

```rust
{{ structured_decisions }}
```

A decision is defined by `diverge-sdk-rs/src/shared/containers/structured_decisions/decision.rs`:

```rust
{{ decision }}
```

A question is defined by `diverge-sdk-rs/src/shared/containers/structured_decisions/question.rs`:

```rust
{{ question }}
```

An option is defined by `diverge-sdk-rs/src/shared/containers/structured_decisions/choice_option.rs`:

```rust
{{ choice_option }}
```

An answer is defined by `diverge-sdk-rs/src/shared/containers/structured_decisions/answer.rs`:

```rust
{{ answer }}
```

What a caller's questions are held to is defined by `diverge-sdk-rs/src/shared/containers/structured_decisions/validate.rs`:

```rust
{{ validate }}
```

The chunk that carries the decision back is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/user_structured_decisions_chunk.rs`:

```rust
{{ user_chunk }}
```

The chunk that carries the answers is defined by `diverge-sdk-rs/src/provider/endpoints/containers/agents/run/server/response/structured_decisions_response_chunk.rs`:

```rust
{{ response_chunk }}
```
