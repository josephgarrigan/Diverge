---
summary: 'A structured decision is content and one or more questions, each a choice, a score or a noul; a loop that one starts sends the decision back as its first chunk, answers every question at once in exactly one structured_decisions_response chunk, each answer a number or probabilities and nothing made of them, and ends.'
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
  [`POST /run`](../01_Run/#the-status) that carries it, with a status
  in the range `400` to `499`.

## The decision

A decision is the body of a `POST /run` whose `type` is
`structured_decisions`. Besides `type` it has exactly three members.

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

**Remark.** A caller that is the reference daemon hands a program no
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
conversation. It is one question and its answer.

1. **The decision, back.** The first chunk of the stream is exactly
   one chunk whose `type` is `user_structured_decisions`, with the
   `key`, the `content` and the `questions` of the decision as the
   request stated them.
2. **Whatever else the program says.** The program may send
   reasoning and notifications, as in any other loop.
3. **The answers.** The program sends exactly one chunk whose `type`
   is `structured_decisions_response`.
4. **The end.** The program ends the stream.

- **Nothing joins it.** The proxy sends the program no
  [`POST /enqueue`](../02_Enqueue/) while such a loop runs, and hands
  the program nothing further until the stream has ended.
- **It waits for the program to be idle.** The proxy starts such a
  loop only when no loop runs. A loop that the program asked for by
  [`POST /autonomous`](../06_Autonomous/) is a loop that runs, and the
  decision waits for its end.
- **It goes before a run of the program's own.** Where no loop runs,
  the proxy holds a decision, and the program has asked for a run of
  its own, the proxy starts the loop on the decision first. The run
  of the program's own begins after that loop ends.
- **A loop that fails.** A loop that cannot answer says so in a
  [notification chunk](../03_Chunks/#the-run) whose `is_fatal` is
  `true`, sends no `structured_decisions_response`, and ends the
  stream.

## The answers

The chunk whose `type` is `structured_decisions_response` has the
member `decisions`: one JSON object, with exactly one member for each
question of the decision. The name of each member is the `id` of a
question. The value of each member is the answer to that question, in
the form of the question's `type`.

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
