---
summary: 'The payload is the tag byte 24 followed by one JSON object of exactly one member, generation, a JSON string of one or more ASCII digits.'
files:
  frame: diverge-sdk-rs/src/provider/endpoints/generation/client/request/frame.rs
  generation: diverge-sdk-rs/src/provider/endpoints/generation/generation.rs
---

The payload of the request is the tag byte followed by the request as
JSON, read as [Notation](../../#notation) provides, running to the end
of the payload:

```text
[24][request JSON …]
```

```json
{"generation":"1766200000000000"}
```

- **`generation`.** A JSON string: the generation that the connection
  states, as [The generation](../#the-generation) defines one.
- **Digits and nothing else.** The string holds one or more
  characters, and every character is one of the ASCII digits `0` to
  `9`. The string holds no sign, no space, no separator and no other
  character.
- **No bound.** This revision bounds neither the number of digits of
  the string nor the value the digits write.
- **Leading zeros.** A leading `0` adds nothing to the value. The
  server reads the string `007` as the generation whose value is
  seven, the generation that the string `7` states.
- **A string, not a number.** The value of the member is a JSON
  string. A `generation` member whose value is a JSON number does not
  parse as the request.
- **No other member.** The object has the member `generation` and no
  other. The request names no identity and no connection: the
  identity is that of the connection on which the scope is opened,
  and the connection that states the generation is that connection.
- **Malformed.** A payload with no byte is not a request of any
  endpoint. A payload whose bytes after the tag do not parse as the
  stated JSON object, an object with no `generation` member, a
  `generation` member that is not a JSON string, a string that holds
  no character, and a string that holds a character other than an
  ASCII digit are malformed. [Endpoints](../../) states how a server
  answers a request it cannot read.

The request is defined by `diverge-sdk-rs/src/provider/endpoints/generation/client/request/frame.rs`:

```rust
{{ frame }}
```

and the generation, which is carried as one JSON string, by `diverge-sdk-rs/src/provider/endpoints/generation/generation.rs`:

```rust
{{ generation }}
```
