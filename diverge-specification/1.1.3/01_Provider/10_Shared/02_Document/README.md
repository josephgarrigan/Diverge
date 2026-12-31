---
summary: 'An image’s /.diverge/DIVERGE.md: a frontmatter between two lines that are exactly ---, which is exactly one JSON object whose member type is agent or tool and whose other members are exactly those of its type, and the markdown body after it; the parsed document is one JSON object of the same type; the file is at most 1048576 bytes.'
files:
  document: diverge-sdk-rs/src/shared/containers/info/document.rs
  agent: diverge-sdk-rs/src/shared/containers/info/agent.rs
  tool: diverge-sdk-rs/src/shared/containers/info/tool.rs
  name: diverge-sdk-rs/src/shared/containers/info/name.rs
  description: diverge-sdk-rs/src/shared/description.rs
  mode: diverge-sdk-rs/src/shared/containers/info/mode.rs
  scope: diverge-sdk-rs/src/shared/containers/info/scope.rs
  parse_error: diverge-sdk-rs/src/shared/containers/info/parse_error.rs
  limit: diverge-sdk-rs/src/shared/containers/info/limit.rs
  false_or: diverge-sdk-rs/src/shared/containers/info/false_or.rs
  chat: diverge-sdk-rs/src/shared/containers/info/chat.rs
  structured_decisions: diverge-sdk-rs/src/shared/containers/info/structured_decisions.rs
  modalities: diverge-sdk-rs/src/shared/containers/info/modalities.rs
---

Every image ships at most one document, the file `DIVERGE.md` in the
directory `.diverge` at the root of the image's filesystem: the path
`/.diverge/DIVERGE.md`. The document states whether the image's
program is an agent or a tool, what the
`arguments` of a container of the image may be, what a container of
the image needs, how a container of the image is kept running, and,
of a tool, how far it is shared. This section
defines the file, its size, and the JSON object a server sends for
it. The image's icons are three further files of that directory,
which the document does not name: [Icon](../03_Icon/) defines them.
A server reads no file of that directory but the document and the
three icons.

## The file

- **The frontmatter.** The file begins with a line that is exactly
  `---`. The lines after it, up to the next line that is exactly
  `---`, are the frontmatter.
- **One JSON object.** The frontmatter is exactly one JSON object.
- **`type`.** The object has the member `type`. Its value is exactly
  the string `agent` or exactly the string `tool`. A document whose
  `type` is `agent` is an agent's document. A document whose `type` is
  `tool` is a tool's document. The two are different documents: the
  members a frontmatter has, besides `type`, are the members of its
  type, stated below. No other string is a `type`.
- **One type.** An image has at most one document, and a document has
  exactly one `type`. No image is of two types.
- **How a tool's image comes to be run.** The document does not
  state how a tool container of the image comes to be run. A caller
  runs one for a tool that an agent has: because the
  agent's template lists a tool template of the image, or because a
  tool of the image is attached to the agent. One image
  is run both ways, by the same request and in the same form.
- **The members of every type.** A frontmatter of any type has the
  member `name`, a string, the member `description`, a string, the
  member `schema`, a JSON object, the member `memory`, the member
  `disk` and the member `mode`. No further member is a member of every
  type.
- **`name`.** The value of `name` is at least 1 byte and at most 128
  bytes long. It is one or more runs, joined by separators. A run is
  one or more bytes, each a byte of `a` to `z`, a byte of `A` to `Z`
  or a byte of `0` to `9`. A separator is exactly `.`, exactly `_`, exactly `__`, or one
  or more `-`. Exactly one separator stands between two runs. The
  value begins with a run and ends with a run. The value has no other
  byte: it has no space and no byte that is not ASCII. Two values
  that differ only in the case of a letter are two names. This is the
  form of one path component of the name of an OCI repository, except
  that such a component has no byte of `A` to `Z`. The value states
  what the image calls itself. No rule makes it unique: two images
  may have the same `name`.
- **`description`.** The value of `description` is a description as
  [The description](#the-description) defines it: one line of plain
  text, of at least one and at most 132 characters. It states what the
  image is. It is the only description an image has: no request of the
  Protocol carries a description of an image, and a server keeps none
  beside the image.
- **`memory`.** The value of `memory` is a whole number of bytes, at
  least `0` and at most `18446744073709551615`, which is 2 to the
  power 64 less 1. It states the memory a container of the image
  needs.
- **`disk`.** The value of `disk` is a whole number of bytes, at least
  `0` and at most `18446744073709551615`. It states the bytes a
  container of the image needs to write to its own filesystem.
- **`mode`.** The value of `mode` is exactly the string `lazy` or
  exactly the string `eager`. It states how a caller keeps a container
  of the image running. Every frontmatter has it.
- **A document written under earlier rules.** A party that serves
  documents written before an agent's document stated `mode` may read
  an agent's frontmatter that lacks `mode` as one whose `mode` is
  `lazy`; no other party reads it so, and every document this
  revision governs states `mode`.
- **The members of an agent's.** An agent's frontmatter has at most
  two members further: `chat` and `structured_decisions`.
- **`chat`.** The value of `chat` is the boolean `false` or an object
  of exactly one member, `prompt_modalities`.
- **`structured_decisions`.** The value of `structured_decisions` is
  the boolean `false` or an object of exactly three members,
  `prompt_modalities`, `instruction_modalities` and
  `choice_modalities`.
- **The modalities.** Each of those four members is an object of
  exactly three members, `image`, `audio` and `file`, each a boolean.
- **Never `true`.** A frontmatter in which `chat` or
  `structured_decisions` is `true` is not a document.
- **At least one.** In an agent's frontmatter, at least one of `chat`
  and `structured_decisions` is an object. An agent's frontmatter in
  which both are `false`, in which both are absent, or in which one is
  `false` and the other is absent, is not a document.
- **The members of a tool's.** A tool's frontmatter has the member
  `scope` further, required, and at most three members besides:
  `frontend`, `api` and `authorizer`.
- **`frontend`, `api`, `authorizer`.** The value of each is a boolean. An absent
  member has the value `false`.
- **`scope`.** The value of `scope` is exactly the string `instance`
  or exactly the string `template`. It states how far a caller shares
  one tool container of the image among the agents that have a tool
  of one template of the image. Every tool's frontmatter has it, and
  it is read of every tool container of the image.
- **A member of another type.** A member of one type is not a member
  of another. `chat` and `structured_decisions` are members of an
  agent's frontmatter only. `scope`, `frontend`, `api` and
  `authorizer` are members of a tool's only. `mode` is a member of every type. A frontmatter
  that has a member of a type that is not its own, whatever the
  member's value, `false` included, is not a document.
- **No other member.** A frontmatter has no member that is not a
  member of its type. A frontmatter that has any other member,
  whatever its name and whatever its value, is not a document. No
  type has the member `secrets`: a frontmatter that has it is not a
  document.
- **The body.** Every byte after the closing line is the body.
- **UTF-8.** The file is read as UTF-8.

## The description

A description is a string: one short line of plain text. The value of
a frontmatter's `description` is a description. The rules of a
description are the limit and the plain-text rule of the `description`
of a Chrome extension's manifest.

- **Plain text.** A description is one line. It holds no control
  character: no newline and no tab.
- **Short.** A description holds at least one character and at most
  `132`, counted as Unicode scalar values.
- **Trimmed.** A description neither begins nor ends with whitespace.
- **Equal is the same.** Two descriptions are the same description
  exactly when their bytes are equal.
- **Not a description.** A string that breaks any one of the rules is
  not a description. The empty string is not a description.

## The size

- **The limit.** The file is at most `1048576` bytes long. `1048576`
  is 2 to the power 20.
- **What is measured.** The length is the number of bytes of the file
  as the image's filesystem holds it. Nothing is parsed, decoded or
  decompressed before the length is taken.
- **Exactly the limit.** A file of exactly `1048576` bytes is within
  the limit. A file of `1048577` bytes or more is over it.
- **Over the limit.** A server reads no byte of a file that is over
  the limit, parses none of it, and sends no part of it. The server
  answers that the file is too large, as the page of the channel that
  asked states.
- **Not the frame.** The limit bounds the file. It does not bound the
  JSON object a server sends for the file, and the tag byte of a
  frame is not counted.

## The document

A server that reads the file sends exactly one JSON object. The object
is an agent's document or a tool's document, as the file is.

- **`type`.** A string: exactly `agent` or exactly `tool`, the
  frontmatter's `type`. A reader decides by this member which of the
  two documents the object is.
- **`name`.** A string: the frontmatter's `name`, the image's own
  name, as the image states it.
- **`description`.** A string: the frontmatter's `description`, what
  the image is, in one line, as the image states it.
- **`schema`.** A JSON object: the frontmatter's `schema`, the JSON
  Schema of the `arguments` a container of the image accepts.
- **`memory`.** A number: the frontmatter's `memory`.
- **`disk`.** A number: the frontmatter's `disk`.
- **`body`.** A string: the body, verbatim.
- **`frontend`.** In a tool's document only. Present only with the
  value `true`, when the
  frontmatter's `frontend` is `true`. It states that the image's
  program serves a frontend, as the
  [frontend](../../08_Container%20Proxy%20Endpoints/10_frontend/) endpoint provides.
  Its absence states that the program serves none.
- **`api`.** In a tool's document only. Present only with the value
  `true`, when the
  frontmatter's `api` is `true`. It states that the image's program
  serves an API, as the [api](../../08_Container%20Proxy%20Endpoints/11_api/)
  endpoint provides. Its absence states that the program serves none.
- **`authorizer`.** In a tool's document only. Present only with the
  value `true`, when the
  frontmatter's `authorizer` is `true`. It states that the image's
  program answers whether a request is authorized, as the
  [authorizer](../../08_Container%20Proxy%20Endpoints/02_tools.begin/03_Client%20Channels/10_Authorizer/)
  channel provides. Its absence states that the program does not.
- **An agent's document has no `frontend`, no `api` and no
  `authorizer`.** The server sends none of the three in an agent's
  document.
- **`chat`.** In an agent's document only. Present only with the
  frontmatter's object, when the frontmatter's `chat` is an object. It
  states how the agent's program chats. Its absence states that the
  program does not chat.
- **`structured_decisions`.** In an agent's document only. Present
  only with the frontmatter's object, when the frontmatter's
  `structured_decisions` is an object. It states how the agent's
  program makes structured decisions. Its absence states that the
  program makes no structured decision.
- **An agent's document has at least one of the two.** At least one of
  `chat` and `structured_decisions` is present.
- **`mode`.** In a document of either type. A string: the
  frontmatter's `mode`.
- **`scope`.** In a tool's document only. A string: the frontmatter's
  `scope`.
- **A tool's document has neither `chat` nor `structured_decisions`.**
  The server sends neither member in a tool's document.
- **The count.** An agent's document has at least nine and at most
  ten members. A tool's document has at least nine and at most
  twelve.
- **No other member.** The server sends no member further.

## Not a document

A file is not a document when any of the following holds. A server
that reads a file that is not a document answers an error, as the page
of the channel that asked states, and sends no part of the file.

1. The file does not begin with a line that is exactly `---`.
2. No later line is exactly `---`.
3. The frontmatter is not exactly one JSON object.
4. The object has no member `type`, or the value of `type` is not
   exactly the string `agent` or exactly the string `tool`.
5. The object lacks `name`, `description`, `schema`, `memory`,
   `disk` or `mode`; the object is a tool's and lacks `scope`;
   or a member the object has is not of the form
   [The file](#the-file) states for it. A `description` that is not a
   description as [The description](#the-description) defines it is
   such a member.
6. The object has a member that is not a member of its type. In a
   tool's frontmatter, `chat` and `structured_decisions` are such
   members. In an agent's, `scope`, `frontend`, `api` and
   `authorizer` are.
   In a frontmatter of either type, `secrets` is.
7. The value of `name` is not as [The file](#the-file) states the
   `name` of a frontmatter.
8. `schema` is not an object.
9. The `type` is `agent`, and neither `chat` nor
   `structured_decisions` is an object.
10. The bytes of the file are not UTF-8.

A file that is over the limit of [The size](#the-size) is not read,
and is neither a document nor not a document: it is too large.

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

The `name` of a frontmatter is defined by `diverge-sdk-rs/src/shared/containers/info/name.rs`:

```rust
{{ name }}
```

A description is defined by `diverge-sdk-rs/src/shared/description.rs`:

```rust
{{ description }}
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
