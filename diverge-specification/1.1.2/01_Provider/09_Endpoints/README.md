---
summary: 'A request’s payload begins with one tag byte designating the endpoint; twenty-seven endpoints are defined, the tag values 25 to 29 designate none, and a request the server cannot read is answered by a bare response finish.'
files:
  source: diverge-sdk-rs/src/shared/containers/response/source.rs
---

A [request](../03_Frames/03_Scopes/) opens a scope for exactly one
**endpoint**. The request's payload begins with a single tag byte
designating the endpoint; the remainder of the payload is the
endpoint's request content, in the form the endpoint defines.

| Tag | Endpoint |
|-----|----------|
| `0` | [containers.agents.run](01_containers.agents.run/) |
| `1` | [containers.tools.run](02_containers.tools.run/) |
| `2` | [containers.fuse_serve](03_containers.fuse_serve/) |
| `3` | [volumes.list](04_volumes.list/) |
| `4` | [volumes.stat](05_volumes.stat/) |
| `5` | [volumes.read](06_volumes.read/) |
| `6` | [volumes.write](07_volumes.write/) |
| `7` | [volumes.filetree](08_volumes.filetree/) |
| `8` | [volumes.fuse_serve](09_volumes.fuse_serve/) |
| `9` | [volumes.create_capacity](10_volumes.create_capacity/) |
| `10` | [volumes.create](11_volumes.create/) |
| `11` | [volumes.edit_capacity](12_volumes.edit_capacity/) |
| `12` | [volumes.edit](13_volumes.edit/) |
| `13` | [volumes.delete](14_volumes.delete/) |
| `14` | [images.list](15_images.list/) |
| `15` | [images.stat](16_images.stat/) |
| `16` | [images.build](17_images.build/) |
| `17` | [images.push](18_images.push/) |
| `18` | [images.merge](19_images.merge/) |
| `19` | [images.publish](20_images.publish/) |
| `20` | [images.delete](21_images.delete/) |
| `21` | [images.read](22_images.read/) |
| `22` | [info](23_info/) |
| `23` | [capacity](24_capacity/) |
| `24` | [generation](25_generation/) |
| `25` | unused |
| `26` | unused |
| `27` | unused |
| `28` | unused |
| `29` | unused |
| `30` | [expose.url](31_expose.url/) |
| `31` | [expose.run](32_expose.run/) |

The table defines exactly twenty-seven endpoints. The tag values are
normative as tabulated. Each endpoint has its own
section. Every section of this layer states requirements of the
server only: a sentence describing what the client sends states the
input the server serves, and imposes no requirement on the client.

- **An unreadable request is answered, not dropped.** A request whose
  payload the server cannot read — a tag the server does not define,
  or content that does not conform to the endpoint's form — is
  answered by a response finish with no response preceding it. The
  scope opens and closes; the client observes an unanswered request.
- **The unused values.** The five tag values `25`, `26`, `27`, `28`
  and `29` designate no endpoint. A request whose payload begins with
  one of the five is a request whose tag the server does not define.
- **A value is an endpoint's for good.** The tag value of an endpoint
  never changes. The addition of an endpoint changes the tag value of
  no other endpoint, and the removal of an endpoint changes the tag
  value of no other endpoint.
- **A removed endpoint leaves its value unused.** The tag value of an
  endpoint that a revision removes designates no endpoint in that
  revision. The table states the value as unused.
- **An added endpoint takes the lowest unused value.** An endpoint
  that a revision adds takes the lowest tag value that designates no
  endpoint. Where every tag value below the highest of the table
  designates an endpoint, the added endpoint takes the value that is
  the highest of the table plus one. The frame types of the
  [Frames](../03_Frames/) layer are unaffected by the addition of
  endpoints.
- **Capabilities.** The server states in the `capabilities` object
  of its [info](23_info/) response which of the parts of this
  layer it serves, as the [Capabilities](../06_Capabilities/) layer
  defines, and answers every request past a part it does not serve by
  the response that layer names for the endpoint. Every requirement
  of this layer on an endpoint a capability governs holds subject to
  that layer.

## One open at a time

Exactly two endpoints are held at most once each per connection:
[volumes.list](04_volumes.list/) and
[images.list](15_images.list/).

- **One at a time.** On one connection, at most one scope of each of
  the two endpoints is open at a time.
- **Open until its finish.** A scope of one of the two is open from
  the moment the server reads its request until the server sends its
  response finish.
- **Refused, not queued.** The server answers a request for one of
  the two endpoints, on a connection on which a scope of that
  endpoint is open, with exactly one response, the endpoint's
  already-open response, which its response page defines. The
  response finish follows it, and no other frame bearing the scope
  precedes or follows it. The server lists nothing for the refused
  request, and the open scope is unaffected.
- **Free before the finish.** The server ceases to hold a scope of
  one of the two open before it sends that scope's response finish.
  A request for the same endpoint that the server reads after it has
  sent that finish is not refused under this section.
- **Per endpoint, per connection.** The two endpoints are
  independent of one another. A scope open on one connection has no
  bearing on a request read on another connection.
- **No other endpoint.** No endpoint other than the two is held at
  most once per connection. One connection holds any number of
  [expose.run](32_expose.run/) scopes open at once, each with its
  own path.

## Image sources

The server obtains the image of a
[containers.agents.run](01_containers.agents.run/) request,
of a [containers.tools.run](02_containers.tools.run/)
request and of an [images.push](18_images.push/) request from
exactly one **source**. The image is the image the request's `digest`
names. The Store of a client is the set of images that the client
owns on the server: every image the client built by
[images.build](17_images.build/), pushed by
[images.push](18_images.push/) or made by
[images.merge](19_images.merge/), and has not deleted by
[images.delete](21_images.delete/). An image is in a
client's Store when its digest is the digest of an image the client
owns.

| Source | Where the server obtains the image | Runs | Pushes |
|--------|------------------------------------|------|--------|
| `Registry` | a registry in the server's [`images.registries`](../06_Capabilities/#imagesregistries) | yes | yes |
| `Client` | the client of the scope, on the scope's OCI channels | yes | yes |
| `Store` | the client's own Store | yes | no |

1. **Registry.** The source is `Registry` when the server obtains the
   image from a registry that is in its
   [`images.registries`](../06_Capabilities/#imagesregistries) and that a
   reference of the request names, under the digest, or from bytes it
   holds that it obtained from such a registry under the digest. The
   `reference` member of the source is the reference under which the
   server obtained the image, of the form
   `<registry>/<name>@<digest>`.
2. **Client.** The source is `Client` when the server obtains the
   image from the client of the scope. On a run, the client first
   answers the scope's `oci-has` ask, whose request is the image of
   the request, that it holds the image; an
   [images.push](18_images.push/) scope carries no `oci-has`
   ask. The server takes from the client, on the scope's manifest and
   blob channels, every manifest and every blob of the image that it
   does not already hold. The server may take from the client none of the image's
   bytes, where it already holds every byte of the image.
3. **Store.** The source is `Store` when the image is in the Store of
   the client of the scope. The server obtains the image from the
   bytes it holds for that Store, and asks the client for nothing.
4. **The order of a run.** For a
   [containers.agents.run](01_containers.agents.run/) or a
   [containers.tools.run](02_containers.tools.run/)
   request, the server consults the sources in the following order,
   and the first that applies is the source: `Store`, where the image
   is in the client's Store; otherwise `Registry`, where a registry
   that is in its `images.registries` and that a reference of the
   request names serves the digest; otherwise `Client`, where the
   client answers the `oci-has` ask that it holds the image. Where none
   applies, the server obtains the image from no source, and the run
   ends with the error that the run's page states.
5. **The order of a push.** For an
   [images.push](18_images.push/) request, the server
   consults `Registry` and, where `Registry` does not apply,
   `Client`, in the order of item 4. The server sends no `oci-has`
   ask on a push: `Client` applies where the client supplies the
   manifest that the server asks for on the scope's manifest
   channel.
6. **The Store source applies to runs only.** The source of a push is
   never `Store`. The server answers an
   [images.push](18_images.push/) request whose image is in
   the client's Store, with every platform the request names, with
   `Exists`, and obtains nothing for it, as the push's page states.
7. **The nonce check.** The server makes the nonce check that
   [Possession](../10_Shared/01_Possession/) defines if, and only if, the
   source is `Client`. The server makes it after it holds every byte
   of the image, and before it deploys a container from the image or
   records the image in the client's Store. The server makes it
   whether or not it took any byte of the image from the client. The
   server makes no nonce check where the source is `Registry` or
   `Store`.
8. **The source is stated.** Every answer that states the success of
   a request whose image the server obtained carries a member
   `source`, the source from which the server obtained the image: the
   `Id` of a run, and the `Pushed` of a push. The source of a push is
   `Registry` or `Client`.
9. **A failed check.** When the nonce check fails, the server answers
   the request with `ProofFailed`, as the request's page states. The
   server deploys no container from the image and records no image in
   any Store. The server removes every manifest and every blob that
   it stored for the request and that no image in any client's Store,
   and no image whose nonce check passed before, references.
10. **What a read scope answers from.** A server answers the request
   of an [images.read](22_images.read/) scope, and serves its
   channels, from the image the request names as the server can supply
   it from exactly the following sources, in the following order: the
   client's Store, where the client owns the digest; otherwise a
   registry that is in its
   [`images.registries`](../06_Capabilities/#imagesregistries) and that a
   reference of the request names, as `<registry>/<name>@<digest>`.
   The server ignores a reference that names a registry not in its
   `images.registries`, and a reference whose `name` is not a
   repository path by the grammar of the OCI Distribution
   Specification. The server never answers or serves the scope from an
   image in another identity's Store, and never from an image it holds
   only because the source of a run's image was `Client`.

The source is defined by `diverge-sdk-rs/src/shared/containers/response/source.rs`.
In JSON, `Store` is exactly the string `"store"`, `Client` is exactly
the string `"client"`, and `Registry` is an object with the one member
`registry`, whose value is an object with the one member `reference`,
a string. In the postcard wire format, as the postcard reading of
[Notation](./#notation) provides, the source is the varint
`0` followed by `reference` for `Registry`, the varint `1` for
`Client`, and the varint `2` for `Store`:

```rust
{{ source }}
```

## Notation

The JSON payloads of this layer are defined by type declarations,
written as Rust with serde attributes. The declarations are normative
for the JSON they describe — the protocol is not Rust, and the
notation binds no implementation language — under the following
reading:

- A `struct` is a JSON object. A field is a member of the same name,
  unless `#[serde(rename = "…")]` states the wire name; `r#type` is
  the member `type`.
- A field marked `#[serde(default, skip_serializing_if = …)]` may be
  absent, and absence has the marked default's meaning. An `Option`
  field without that marking is present, and may be `null`.
- An enum marked `#[serde(untagged)]` is exactly one of its variants'
  shapes, with no wrapper naming the variant.
- An enum of unit variants is a string: each variant's
  `#[serde(rename = "…")]` value, or its name in `snake_case` where
  `#[serde(rename_all = "snake_case")]` is stated. A one-variant enum
  is thereby a constant.
- A field marked `#[serde(flatten)]` contributes its members to the
  containing object; the field's own name never appears.
- `String` is a string; `bool` is a boolean; `u64` and `i64` are
  integers; `f64` and `Decimal` are numbers; `Vec<T>` is an array;
  `Vec<u8>` is an array of integers; a map is an object;
  `serde_json::Value` is any JSON value.
- Types named from `rmcp::model` are the types of the
  [Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-11-25),
  serialized as MCP defines them; they are incorporated by reference
  and not restated. Wherever a declaration references one, its
  definition in [rmcp](https://docs.rs/rmcp/3.16.0/rmcp/) 3.16.0 — the MCP
  implementation this revision builds against — is linked beneath the
  declaration.

The binary payloads of this layer that a page marks as postcard are
defined by the same type declarations, under the following reading,
which is the [postcard wire format](https://postcard.jamesmunns.com/wire-format):

- A `struct` is its fields, in declaration order, with no delimiter
  between them and no name before them.
- `u16`, `u32`, `u64` and `usize` are unsigned LEB128 varints: seven
  bits of the value per byte, least significant first, the high bit
  of every byte but the last set. A `u64` occupies at most 10 bytes.
  `u8` is one byte. `bool` is one byte, `0` or `1`.
- `String` is a varint byte length followed by that many bytes of
  UTF-8.
- `Vec<T>` is a varint count followed by that many elements, each
  encoded as `T`.
- An enum is a varint discriminant, the index of the variant in
  declaration order counted from `0`, followed by the variant's
  fields in declaration order.
- `Option<T>` is the byte `0`, or the byte `1` followed by `T`.
