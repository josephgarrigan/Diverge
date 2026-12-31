---
summary: 'Every image holds exactly one document, the file /.diverge/DIVERGE.md: a frontmatter between two lines that are exactly ---, which is exactly one JSON object whose member type is agent or tool and whose other members are exactly those of its type, and a markdown body after it; the file is UTF-8 and at most 1048576 bytes.'
files:
  document: diverge-sdk-rs/src/shared/containers/info/document.rs
  agent: diverge-sdk-rs/src/shared/containers/info/agent.rs
  tool: diverge-sdk-rs/src/shared/containers/info/tool.rs
  name: diverge-sdk-rs/src/shared/containers/info/name.rs
  mode: diverge-sdk-rs/src/shared/containers/info/mode.rs
  scope: diverge-sdk-rs/src/shared/containers/info/scope.rs
  parse_error: diverge-sdk-rs/src/shared/containers/info/parse_error.rs
  limit: diverge-sdk-rs/src/shared/containers/info/limit.rs
  false_or: diverge-sdk-rs/src/shared/containers/info/false_or.rs
  chat: diverge-sdk-rs/src/shared/containers/info/chat.rs
  structured_decisions: diverge-sdk-rs/src/shared/containers/info/structured_decisions.rs
  modalities: diverge-sdk-rs/src/shared/containers/info/modalities.rs
---

Every image holds exactly one **document**: the file `DIVERGE.md` in
the directory `.diverge` at the root of the image's filesystem, the
path `/.diverge/DIVERGE.md`. The document states the type of the
image, what the image calls itself, what the arguments of a container
of the image may be, what a container of the image needs, and what
further its type requires. This section defines the file. The JSON
object a provider's server sends for the file is defined by
[Document](../../01_Provider/10_Shared/02_Document/) of the Provider
part.

## The file

- **The frontmatter.** The file begins with a line that is exactly
  `---`. A line ends at the byte `0x0A`. A line that holds any byte
  between `---` and that byte, a space or the byte `0x0D` among them,
  is not exactly `---`. The lines after the first line, up to the
  next line that is exactly `---`, are the **frontmatter**. That next
  line closes the frontmatter.
- **One JSON object.** The frontmatter is exactly one JSON object.
- **The body.** Every byte after the closing line is the **body**.
  Nothing is trimmed from it. A file whose closing line is its last
  line has an empty body. The body is markdown: the long account of
  what the image runs, as its author wrote it.
- **UTF-8.** The bytes of the file are UTF-8.
- **The size.** The file is at most `1048576` bytes long, which is 2
  to the power 20. The length is the number of bytes of the file as
  the image's filesystem holds it. A file of exactly `1048576` bytes
  is within the limit. A file of `1048577` bytes or more is over it,
  and an image that holds such a file does not conform.

## The members of every type

A frontmatter of either type has exactly the seven members of this
table, and the members of its type besides. Each of the seven is
required.

| Member | Value | States |
|--------|-------|--------|
| `type` | exactly the string `agent` or exactly the string `tool` | the type of the image |
| `name` | a string, as [The name](#the-name) states | what the image calls itself |
| `description` | a string, as [The description](#the-description) states | what the image is, in one line |
| `schema` | a JSON object | the JSON Schema of the arguments a container of the image accepts |
| `memory` | a whole number, at least `0` and at most `18446744073709551615` | the memory a container of the image needs, in bytes |
| `disk` | a whole number, at least `0` and at most `18446744073709551615` | the bytes a container of the image needs to write to its own filesystem |
| `mode` | exactly the string `lazy` or exactly the string `eager` | how a container of the image is kept running |

- **`type`.** A `type` that is absent, that is not a string, or that
  is any string other than the two, is not a `type`.
- **`schema`.** The value is a JSON object, which is a JSON Schema.
  It constrains the arguments and nothing else: it is the schema of
  the one JSON value that the
  [registration](../04_Program/01_Registration/) hands the program as
  `arguments`. This specification requires no party to validate the
  arguments against it. A program that will not take the arguments it
  is handed refuses the registration.
- **`memory`.** A container of the image is run with a memory limit
  that is the sum of this value and of what the template the
  container is made from adds. A container to which nothing is added
  is run with exactly this value. No template states less.
- **`disk`.** A container of the image is run with a limit on what it
  writes to its own filesystem that is the sum of this value and of
  what the template adds. The layers of the image are not counted.
- **`mode`.** The value states how a caller keeps a container of the
  image running. [Mode](../06_Agent/05_Mode/) states what each value
  determines of an agent, and
  [Mode and Scope](../07_Tool/04_Mode%20and%20Scope/) states what each
  determines of a tool.
- **A document written under earlier rules.** A party that serves
  documents written before an agent's document stated `mode` may read
  an agent's frontmatter that lacks `mode` as one whose `mode` is
  `lazy`; no other party reads it so, and every document this
  revision governs states `mode`.
- **`18446744073709551615`** is 2 to the power 64 less 1.

### The name

- **The length.** The value of `name` is at least 1 byte and at most
  128 bytes long.
- **Runs and separators.** The value is one or more runs, joined by
  separators. A run is one or more bytes, each a byte of `a` to `z`,
  a byte of `A` to `Z` or a byte of `0` to `9`. A separator is
  exactly `.`, exactly `_`, exactly `__`, or one or more `-`. Exactly
  one separator stands between two runs.
- **The ends.** The value begins with a run and ends with a run.
- **No other byte.** The value holds no byte that is not a byte of a
  run or of a separator. It holds no space and no byte that is not
  ASCII.
- **Case.** Two values that differ only in the case of a letter are
  two names.
- **Not unique.** No rule makes a name unique. Two images may state
  the same `name`. An image is identified by its digest.

### The description

- **Plain text.** The value of `description` holds no control
  character. It holds no line break and no tab.
- **Trimmed.** The value neither begins nor ends with white space.
- **The length.** The value is at least 1 character and at most 132
  characters long. A character is one Unicode scalar value.
- **The only description.** The value is the only description an
  image has. No request of the Provider part carries a description of
  an image.

## The members of an agent's

An agent's frontmatter has at most two members besides the seven:
`chat` and `structured_decisions`.

- **`chat`.** The value is the boolean `false`, or an object of
  exactly one member, `prompt_modalities`. An absent `chat` has the
  value `false`. An object states that the program chats: that it
  takes [chat messages](../06_Agent/01_Run/) and answers them. The
  value `false` states that the program takes none.
- **`structured_decisions`.** The value is the boolean `false`, or an
  object of exactly three members, `prompt_modalities`,
  `instruction_modalities` and `choice_modalities`. An absent
  `structured_decisions` has the value `false`. An object states that
  the program makes
  [structured decisions](../06_Agent/04_Structured%20Decisions/). The
  value `false` states that the program makes none.
- **Never `true`.** A frontmatter in which `chat` is `true`, or in
  which `structured_decisions` is `true`, is not a document.
- **At least one.** At least one of `chat` and `structured_decisions`
  is an object. A frontmatter in which both are `false`, in which
  both are absent, or in which one is `false` and the other is
  absent, is not a document.

### The modalities

Each of `prompt_modalities`, `instruction_modalities` and
`choice_modalities`, wherever it occurs, is an object of exactly
three members, each a boolean and each required.

| Member | `true` states that the program takes |
|--------|--------------------------------------|
| `image` | an MCP image content block |
| `audio` | an MCP audio content block |
| `file` | an MCP embedded resource whose contents are bytes and whose media type begins neither with `image/` nor with `audio/` |

- **Text is not stated.** Every agent takes text. No member states
  it.
- **A resource link is not stated.** A resource link is a name and an
  address, which an agent is handed as text. It carries none of the
  three.
- **Where each applies.** The `prompt_modalities` of `chat` governs
  the content of a chat message. The `prompt_modalities` of
  `structured_decisions` governs the `content` of a decision. Its
  `instruction_modalities` governs the instructions of the decision's
  questions. Its `choice_modalities` governs the description of every
  option of every choice, and every level of every score.
- **What a block carries.** An image content block carries `image`.
  An audio content block carries `audio`. An embedded resource whose
  contents are text carries none. An embedded resource whose contents
  are bytes carries `image` where its media type begins with
  `image/`, `audio` where it begins with `audio/`, and `file`
  otherwise, a resource that states no media type among them.
- **The program is bound by what it states.** A program whose
  document states `true` for a member takes content that carries it.
  A caller is entitled to refuse to hand a program content that
  carries what the program's document states `false` for.

## The members of a tool's

A tool's frontmatter has the member `scope` besides the seven,
required, and at most three members further: `frontend`, `api` and
`authorizer`.

- **`scope`.** The value is exactly the string `instance` or exactly
  the string `template`. It states whose a tool of the image is, one
  agent's or no one agent's, and so how far one container of the
  image is shared among the agents that have a tool of one template
  of the image.
  [Mode and Scope](../07_Tool/04_Mode%20and%20Scope/) states what
  each determines. Every tool's frontmatter has the member, and it is
  read of every tool of the image.
- **`frontend`.** The value is a boolean. An absent `frontend` has
  the value `false`. The value `true` states that the program serves
  a [frontend](../07_Tool/02_Frontend/). The value `false` states
  that it serves none.
- **`api`.** The value is a boolean. An absent `api` has the value
  `false`. The value `true` states that the program serves an
  [API](../07_Tool/03_API/). The value `false` states that it serves
  none.
- **`authorizer`.** The value is a boolean. An absent `authorizer` has
  the value `false`. The value `true` states that the program answers
  whether a request of the civilization is authorized, as
  [Authorizer](../07_Tool/05_Authorizer/) states. The value `false`
  states that it does not, and then no account and no template names a
  tool of the image as its
  [authorizer](../04_Program/03_Authorizers/).

## No other member

- **A member of the other type.** `chat` and `structured_decisions`
  are members of an agent's frontmatter only. `scope`, `frontend`, `api` and
  `authorizer` are members of a tool's only. `mode` is a member of the
  frontmatter of either type. A frontmatter
  that has a member of the type that is not its own, whatever the
  member's value, `false` among them, is not a document.
- **No further member.** A frontmatter has no member that is not a
  member of its type. A frontmatter that has any other member,
  whatever its name and whatever its value, is not a document. No
  type has the member `secrets`.
- **The icons are not named.** No member names an icon. The icons are
  files of fixed names, as [Icons](../03_Icons/) states.

## Not a document

A file is not a document when any of the following holds. An image
whose `/.diverge/DIVERGE.md` is not a document does not conform.

1. The file does not begin with a line that is exactly `---`.
2. No later line is exactly `---`.
3. The frontmatter is not exactly one JSON object.
4. The object has no member `type`, or the value of `type` is not
   exactly the string `agent` or exactly the string `tool`.
5. The object lacks `name`, `description`, `schema`, `memory`,
   `disk` or `mode`; the object is a tool's and lacks `scope`; or a
   member the object has is not of the form this section states for
   it.
6. The object has a member that is not a member of its type.
7. The value of `name` is not as [The name](#the-name) states.
8. The value of `schema` is not a JSON object.
9. The `type` is `agent`, and neither `chat` nor
   `structured_decisions` is an object.
10. The bytes of the file are not UTF-8.

## An example of each type

**Remark.** The two files below are documents. Neither is normative.

```text
---
{
  "type": "agent",
  "name": "echo",
  "description": "Answers every message with the message itself.",
  "schema": { "type": "object", "properties": {}, "additionalProperties": false },
  "memory": 268435456,
  "disk": 67108864,
  "mode": "lazy",
  "chat": { "prompt_modalities": { "image": false, "audio": false, "file": false } }
}
---
Echo answers each message it is handed with the same text.
```

```text
---
{
  "type": "tool",
  "name": "courier",
  "description": "An inbox between agents.",
  "schema": { "type": "object", "properties": {}, "additionalProperties": false },
  "memory": 268435456,
  "disk": 67108864,
  "mode": "lazy",
  "scope": "template",
  "frontend": true
}
---
Courier keeps one inbox for each agent that calls it.
```

The document is defined by `diverge-sdk-rs/src/shared/containers/info/document.rs`:

```rust
{{ document }}
```

An agent's document is defined by `diverge-sdk-rs/src/shared/containers/info/agent.rs`:

```rust
{{ agent }}
```

A tool's document is defined by `diverge-sdk-rs/src/shared/containers/info/tool.rs`:

```rust
{{ tool }}
```

The `name` is defined by `diverge-sdk-rs/src/shared/containers/info/name.rs`:

```rust
{{ name }}
```

`mode` is defined by `diverge-sdk-rs/src/shared/containers/info/mode.rs`:

```rust
{{ mode }}
```

`scope` is defined by `diverge-sdk-rs/src/shared/containers/info/scope.rs`:

```rust
{{ scope }}
```

What makes a file not a document is named by `diverge-sdk-rs/src/shared/containers/info/parse_error.rs`:

```rust
{{ parse_error }}
```

The limit is defined by `diverge-sdk-rs/src/shared/containers/info/limit.rs`:

```rust
{{ limit }}
```

`chat` and `structured_decisions` are defined by `diverge-sdk-rs/src/shared/containers/info/false_or.rs`:

```rust
{{ false_or }}
```

by `diverge-sdk-rs/src/shared/containers/info/chat.rs`:

```rust
{{ chat }}
```

by `diverge-sdk-rs/src/shared/containers/info/structured_decisions.rs`:

```rust
{{ structured_decisions }}
```

and by `diverge-sdk-rs/src/shared/containers/info/modalities.rs`:

```rust
{{ modalities }}
```
