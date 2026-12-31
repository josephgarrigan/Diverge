---
summary: 'A tool’s program whose document states authorizer as true answers POST /authorizer: the body of the request is one JSON object of who makes a request of the civilization, the path of that request and its whole body; the program answers 2xx with exactly one JSON object whose member authorized is a boolean, and whose member message, where it has one, is what the party that made the request is told with a refusal.'
files:
  authorizer: diverge-sdk-rs/src/shared/containers/authorizer/mod.rs
  request: diverge-sdk-rs/src/shared/containers/authorizer/request/request.rs
  answer: diverge-sdk-rs/src/shared/containers/authorizer/response/answer.rs
  creator: diverge-sdk-rs/src/civilization/creator/creator.rs
---

A tool's program is an **authorizer** where an account or a template
names a tool of the image as one, as
[Authorizers](../../04_Program/03_Authorizers/) states. The proxy
sends the program one `POST /authorizer` for each request that is put
to it, and the program answers whether that request is authorized.
This section states which programs are asked, the question, the answer,
and what is not an answer.

## Which programs

- **By the document.** A program answers `POST /authorizer` where its
  [document](../../02_Document/#the-members-of-a-tools) states
  `authorizer` as `true`. No tool of an image whose document does not
  state it is named as an authorizer, and the caller puts no question
  to the program of such a tool.
- **An agent's program has none.** An agent's document does not state
  `authorizer`.
- **Of either scope and either mode.** An image of any `scope` and any
  `mode` may state `authorizer` as `true`.
- **A tool besides.** The program is an MCP server at `/mcp`, as every
  tool's program is.

## The question

The proxy sends `POST /authorizer` with the header
`Content-Type: application/json`. The body is exactly one JSON object
of exactly three members.

| Member | Value | States |
|--------|-------|--------|
| `caller` | a JSON object, as [The caller](#the-caller) states | who makes the request |
| `path` | a string | the path of the request, as the civilization names it: `agents/message`, `agents/templates/create`, `logs/list` |
| `request` | any JSON value | the body of the request, whole |

- **The body is whole.** `request` carries every member of the body
  as the party that makes the request sent it. The `relay` of the
  body and every credential in the body are included. A program that
  records the value records those credentials.
- **The justification.** The body of every request may have the member
  `justification`, a string, which states why the command is being run.
  It is the statement of the party that makes the request. No party
  attests it, and the caller of the container does not read it. A body
  without the member, or whose `justification` is `null`, states no
  justification.
- **What the requests are.** The paths, and the form of the body of
  each, are those of the `civilization` module of the reference crate.
  This part does not define them, as [Images](../../#not-defined)
  states.

### The caller

The value of `caller` is exactly one of the following three objects.

| `type` | The party | The other members |
|--------|-----------|-------------------|
| `client` | an account | `identity`, an object of `issuer` and `subject`, each a string |
| `agent` | the program of an agent container | `template`, the id of the agent's template; `index`, a whole number; and `name`, a string, where the agent has a name |
| `tool` | the program of a tool container | `template`, the id of the tool's template; and `owner`, as [Which record](../../04_Program/01_Registration/#which-record) states |

- **Attested.** The caller of the container sets the value. The party
  that makes the request states nothing of it.

## The answer

- **The form.** The program answers with a status in the range `200`
  to `299` and a body that is exactly one JSON object. The object has
  the member `authorized`, a boolean, and may have the member
  `message`, a string.
- **`true`.** The request is authorized, and is served.
- **`false`.** The request is not authorized, and is refused.
- **The message.** Where `authorized` is `false` and the object has a
  `message`, the party that made the request receives the message with
  the refusal, exactly as the program wrote it. Where `authorized` is
  `true`, the message is ignored. A `message` of `null` is no message.
- **Nothing narrower.** The program does not alter the request and
  does not limit what the request does. A program that is not to
  authorize a part of what a request does answers `false`.

## What is not an answer

Each of the following four is no answer. The request is refused with the
error, as
[How a request is judged](../../04_Program/03_Authorizers/#how-a-request-is-judged)
states.

1. The status is not in the range `200` to `299`. The error is the one
   [A refusal](../../04_Program/#a-refusal) states.
2. The body is not a JSON object that has the member `authorized` with
   a boolean value, or is one whose `message` is neither a string nor
   `null`. The error is a JSON object of the `kind`
   `program`.
3. The body is more than 67108864 bytes. The error states that it is too
   large.
4. The question did not reach the program, as
   [A program that does not listen](../../04_Program/#a-program-that-does-not-listen)
   states.

## The rules that hold throughout

- **One question for one request.** The proxy sends each question
  exactly once. No party sends a question again.
- **Any number at once.** The proxy sends a question without regard to
  any other question that the program has not answered.
- **No time limit.** No party limits the time the program takes.
- **Not activity.** A question makes the container neither active nor
  inactive. The container is held for as long as a question is in
  flight.

The exchange is stated by `diverge-sdk-rs/src/shared/containers/authorizer/mod.rs`:

```rust
{{ authorizer }}
```

The question is defined by `diverge-sdk-rs/src/shared/containers/authorizer/request/request.rs`:

```rust
{{ request }}
```

The answer is defined by `diverge-sdk-rs/src/shared/containers/authorizer/response/answer.rs`:

```rust
{{ answer }}
```

The caller is defined by `diverge-sdk-rs/src/civilization/creator/creator.rs`:

```rust
{{ creator }}
```
