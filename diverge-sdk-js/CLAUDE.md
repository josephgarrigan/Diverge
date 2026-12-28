# diverge-sdk-js

The Diverge SDK for TypeScript, published as `@diverge/sdk`. It is
the mirror of `diverge-sdk-rs`: the same module tree, the same names,
the same wire — hand-written against the protocol specification in
`diverge-specification`, which is what settles any disagreement.

## Build

From the repository root: `pnpm --filter @diverge/sdk typecheck` and
`pnpm --filter @diverge/sdk build` (tsup, one ESM bundle plus
declarations into `dist/`, which is not committed). Two entries:
`.` (`src/index.ts`), which runs in any JavaScript runtime — a
browser page, the viewer's webview, Node, Deno, Bun — and uses only
standard globals (`WebSocket`, `fetch`, `crypto.subtle`,
`TextEncoder`, typed arrays), never `Buffer`, `process` or a `node:`
module; and `./node` (`src/node.ts`), what only a Node host has, on
all six release platforms: identities and accounts on disk, the
operating system's file locks through `koffi`, the wire's listening
half through `ws`, processes. A module the main entry reaches never
imports one of those; `tsup` builds both entries over one graph.

## Parity with the Rust SDK

Every public item of `diverge-sdk-rs` has its counterpart here, at
the same module path, under the same name. What is left out is left
out for a reason of the language, and each is the same kind:

- a frame's own decode-error enum (`FrameError`, `FrameEncodeError`,
  `FrameDecodeError`) and an execute's error alias: one shared error
  class here (`DecodeError`, the endpoint's `ExecuteError` with a
  `kind`);
- what a destructor or a reference count does in Rust (`WeakHandle`,
  a dropped guard): an explicit `release()`, `close()` or `cancel()`
  here, said on each class;
- `tauri_proxy`, the Rust host side of this package's `wire.proxy`.

A Rust function in snake case is a JS function in camel case.

## A Rust type is a zod schema

Every Rust struct and enum that crosses the wire is one zod schema
and its inferred type, under ONE name — value and type namespaces,
the way a Rust name is both:

```ts
export const Frame = z.union([...]);
export type Frame = z.infer<typeof Frame>;
```

The doc comment is the Rust's, carried over as JSDoc on the const.
The schema states the JSON FORM of the type — what serde writes and
what the CLI prints — never the wire bytes:

- `Option<T>` is `.nullable()` where serde writes `null` and
  `.optional()` where it skips the member; a `Vec` is `z.array`; a
  `u64` is `z.number()` and never a `bigint`;
- a recursive type names its TS type first and annotates the schema
  `z.ZodType<T>` with `z.lazy`;
- an internally tagged enum (`tag = "x"`) is `z.discriminatedUnion("x", [...])`,
  each variant `z.object({ x: z.literal(...), ...members })`, never
  strict, since serde ignores what it does not know there;
- an externally tagged enum (`rename_all` alone) is a `z.union` of
  one-key `z.strictObject`s, a unit variant the bare `z.literal`;
- an untagged enum with `deny_unknown_fields` is a `z.union` of
  `z.strictObject`s in DECLARATION ORDER, since serde tries them in
  order and the strictness is what tells the shapes apart;
- `flatten` spreads the members into the parent (`.extend`, or a
  spread of `.shape`); a flattened tagged enum becomes a discriminated
  union of the parent extended per variant;
- a `transparent` newtype is the inner schema;
- a `Vec` or a map skipped when empty (`skip_serializing_if =
  "Vec::is_empty"`, `"IndexMap::is_empty"`, or a function saying the
  same) is `wire.encode.skipEmpty(z.array(…))`: optional — absent means
  empty, and the schema states the wire, so never `.default([])` — and
  an empty one dropped on parse; a `bool` or a `FalseOr` skipped when
  `false` (`"std::ops::Not::not"`, `"is_false"`) is
  `wire.encode.skipFalse(…)`, a `false` dropped the same way;
- `serde_json::Value` is `z.json()`; `u64` is `z.number().int().nonnegative()`;
  `DateTime<Utc>` is `civilization.time.UtcDateTime`, which writes on parse what
  chrono writes (UTC, `Z`, 0, 3, 6 or 9 fraction digits); `IpAddr` is
  `z.union([z.ipv4(), z.ipv6()])`; `IndexMap<String, String>` is
  `z.record(z.string(), z.string())`;
- a generic Rust type is a FUNCTION of its parameter schemas:
  `within(only)`, `template(type)`;
- a rule across members (`overlay_disk` present exactly when the
  mode is `ephemeral`) is a `.refine` with a message naming it;
- an untagged enum of structs each with a one-value `type` is a
  `z.discriminatedUnion("type", ...)` in declaration order — the same
  acceptance, with errors that name the kind; a struct flattening an
  untagged enum is a `z.intersection` of its own members and the
  union (a log's `ItemWrapper`, a user part).

## MCP's shapes are MCP's

Where the Rust uses rmcp — a message's content blocks, a tool
result, `_meta` — this package uses the Model Context Protocol's own
zod schemas from `@modelcontextprotocol/core`, never renamed. They
were checked member for member against rmcp 3.11.0, the version
`diverge-sdk-rs/Cargo.toml` pins: the same tags and names, three
validations stricter in the specification's direction (`data` and `blob` must be
base64, `priority` within 0..=1, `lastModified` an ISO datetime),
and `CallToolResult`'s `content` defaulting to `[]` as rmcp's own
deserialize does. What this SDK adds to MCP — the five exchanges as
frames, the server's error whole, the attestation in `_meta` — is
`shared.mcp`. A schema of this package that holds one of MCP's shapes
where the Rust holds an rmcp type takes it from `shared/mcp/rmcp.ts`,
which re-exports it under MCP's own name, writing on parse what rmcp
writes (below). A notification is
`ServerNotificationSchema.or(NotificationSchema)`, since rmcp reads any `{method, params?}` as a custom notification
and the specification's nine would refuse one — with `"params":null`
read as none, as rmcp reads it and writes it for a custom notification
without params. There is no `.default()`
in the tree: a schema states the wire.

## Bytes against serde's

Every `encode` writes a JSON value THROUGH ITS SCHEMA:
`wire.encode.json(schema, value)` parses the value by the schema the
module states and writes what the parse gives, so a caller's object
comes out in the schema's member order — the Rust's, since the
schema states the Rust type's JSON form — whatever order the caller
built it in, with what the Rust type would not keep dropped. A value
the schema refuses is `wire.encode.EncodeError` (kind `body`, the
schema's error its cause): the Rust type could not hold it, so there
are no bytes of the Rust's to write. `json` takes no bare value; a
new encoder states its schema.

What the Rust writes differently from what was read, the schema
writes on parse with `.overwrite`, so parse and encode agree: a
`DateTime<Utc>` as chrono writes it (`civilization.time.UtcDateTime`); a
member serde always writes though it defaults it (`#[serde(default)]`
without a skip — a frontend head's `headers`, `[]` where there are
none); every `Vec` and map the Rust skips when empty, and every flag
it skips when `false`, left out (`skipEmpty`, `skipFalse`, above), so
a caller's `[]`, `{}` or `false` there goes out as serde writes it, not
at all; a provider's
`info` as `written` gives it, defaults filled in; a chunk of the
agentic loop as its `written` gives it; and MCP's shapes in rmcp's
members and order, by `shared/mcp/rmcp.ts` — `type` first on a
content block, `_meta` before `annotations`, a resource's `uri`
before its `name` — a member rmcp's struct does not have (a tool's
`execution`, a call's `task`) dropped, as the Rust drops it reading
the value into rmcp's struct, and an open map (`_meta`, `arguments`,
a schema, `structuredContent`) kept as it came.

A notification is written as rmcp's `serde_impl.rs` writes the
`ServerNotification` it reads (`shared/mcp/rmcp.ts`, `notification`):
`_meta` first in `params`; a `NotificationNoParam` (the three
`list_changed`) as `{"method"}` alone, or with `"params":{"_meta"}`,
nothing else of its params kept; a typed `Notification<M, P>` always
with `params`, `{}` where it had none, its struct's members in order;
one rmcp cannot read as its struct, and any other method, as a
`CustomNotification`: `"params":null` where there were none, else its
params as they came. A request the inside client sends has `params`
always, `{}` for a list with none, as rmcp's `RequestOptionalParam`
writes it.

Numbers are the one difference left: `JSON.stringify` writes `2`
where serde writes an `f64` as `2.0`, `1e+21` where it writes `1e21`.
serde reads either alike, so an ordinary frame keeps `JSON.stringify`.
Where bytes are HASHED or compared, they are written as serde writes
them, by `wire.encode.serdeJson`: the canonical form
(`shared.canonical.bytes`), and a document's frontmatter
(`shared.containers.info.render`), with the info frame's document in
the Rust's member order.

Where a Rust doc is stale against its code, the code wins and the
doc is not carried: the postgres action is `list`, not
`connections`; a connected tool reference is civilization, account and
tool, not a pair.

## Checking a schema against the Rust

The CLI prints the SDK's own JSON Schema for every request and
response: `diverge run <family> <request> request-schema` and
`response-schema`. A schema here is checked by feeding one JSON
example per variant to both — the zod schema, and Python
`jsonschema` against the CLI's `$defs` — and seeing both accept and
both reject the same values. Two things the CLI's schema cannot say:
`format: date-time` is not checked without `rfc3339-validator`, and
a template's flat `type` member is absent from the schema though
serde requires it on the wire.

## Module path is export path

The `src/` tree is the Rust crate's `src/` tree, one file per type,
and every directory's `index.ts` is the Rust `mod.rs`: `export * as
x from "./x/index.js"` for a directory, `export * from "./x.js"` for
a file flattened into its parent — the Rust's `mod x; pub use x::*;`.
A consumer writes `civilization.endpoints.accounts.get.client.execute(...)`
and `shared.filetree.response.Frame`, never a string naming either.

## The wire codec sits beside the schema

Where the Rust type implements `Encode` and `Decode`, the module
exports `encode(value): Uint8Array` and `decode(bytes): value`, built
from the module's own `TAG` constants and the helpers in
`wire/encode.ts`, `wire/decode.ts` and `wire/postcard.ts`. A frame's
tag table is stated once, in the module, as the Rust states it.

## An endpoint is a folder of functions

`civilization/endpoints/<family>/<request>/`, as the Rust has it:

- `client/request/frame.ts`: the request `Frame` schema, its
  `TAG`, and `encode(frame)` — the tag, then the frame as JSON.
  Siblings beside it as the Rust has them: a list's `filter.ts`, an
  edit's `editable.ts`.
- `client/channel_request/frame.ts` on a list: the one-byte cancel.
- `client/execute.ts`: `execute(handle, frame)`, performing the
  exchange over one of `civilization/client`'s shapes — `one_shot`
  returning the response frame, `stream.executeCancellable`
  returning the stream and its `Cancel`, `pending`, `stream.execute`
  for a download, whose cancel is sent by letting go of the stream,
  and `upload`, whose `execute`
  takes a `Source` as well: the function asked for each file's
  content, a `Uint8Array` or an async iterable of them.
- `server/channel_request/frame.ts` on an upload: what the civilization
  asks on each content channel it opens, JSON with no tag; and
  `client/channel_response/frame.ts`, what this side answers it
  with, the provider's own shape for a write's content, since the
  exchange is the same.
- A connect is a scope THIS side opens channels on: its
  `client/channel_request/frame.ts` is the union of what it asks —
  seven tags, the disconnect, the five MCP exchanges and the cancel
  of a notifications stream — with the exchange's own `encode` after
  the tag, its `server/channel_response/` re-exports the `shared.mcp`
  frames, and its `client/execute/` is a directory — `execute`
  reading the one answer into an `ExecuteHandle`, whose methods open
  the channels over the provider protocol's readers,
  `provider.endpoints.containers.client.{unary, ChannelStream}`, as
  the Rust borrows them.
- `tools.connect` asks for a hold as well: its channel request frame
  is the nine-way union, with `hold` and `hold_cancel` after the
  seven; `server/channel_response/hold/` is the hold's one answer,
  `held` or the error; and `client/execute/hold.ts` is the `Hold`
  that `ExecuteHandle.hold` hands back once it is `held`. The connect
  by itself keeps no lazy tool running: the `Hold` does, until its
  `close`, which sends the hold's cancel, or until the civilization ends
  it, which `ended` tells. One not closed keeps the tool held until
  the connect ends.
- On `tools.connect` the civilization opens channels too: its
  `server/channel_request/frame.ts` is the two-way union (`message`,
  `message_cancel`), its `client/channel_response/` re-exports the
  `agents.message` response with its `encode`, and
  `client/execute/asks.ts` reads the scope's request receiver —
  `execute` answers every ask as a connect held for no agent does,
  and `executeAttended` hands the `Asks` back. The request receiver
  of a connect is never left unread.
- `server/response/frame.ts`: the response `Frame` schema in its
  JSON form — the externally tagged snake-case union the CLI prints,
  `{"found":…}`, `"not_found"` — the tag consts, and `decode(bytes)`,
  which reads the tag and parses the variant's JSON by its schema,
  so a decoded frame is a validated one. A list's frame also exports
  `change(frame)`, a `Change` or `null` for the answers that end the
  scope, and the record beside it (`account.ts`, `role.ts`) exports
  the schema and its `key`. A variant whose payload is not JSON —
  a download's chunk, a filetree's postcard tree — is decoded by its
  own codec: the tree into the `Node`s the schema states, the chunk
  into an `Item` the stream yields, a frame with the chunk's bytes,
  beside the JSON-form `Frame` that `json(item)` writes it as.
- `index.ts` barrels at every level, `export * as client`, `export
  * as server`, `export * as request`, `export * as response`.

Every tag of the civilization's table has its folder, and so does every tag
of the provider's and of the container proxy's, which
`find src -name execute.ts` counts.
Family-level types sit at the family's root as the Rust's do
(`accounts/reference.ts`, `providers/direction.ts`). A provider
protocol answer a civilization answer embeds — a provider's `info`, its
`capacity` — is the same schema at the provider's own path,
`provider/endpoints/<request>/server/response/frame.ts`, loose
where the Rust ignores what it does not know. Every `execute`
takes a `Handle` and never knows which kind it was handed. There are
no path strings and no registries: an endpoint is reached by
importing it, `civilization.endpoints.accounts.get.client.execute(handle, { account: { issuer: "https://auth.example.com", subject: "ci" } })`.

## Two handles, one seam

`wire.client.dial.dial(address, authenticator)` makes a handle
over a real WebSocket, after the handshake — three auth frames: this
end's one-time X25519 and ML-KEM-1024 keys, public key and token, the
civilization's one-time X25519 key, ciphertext, public key, token and
signature, and this end's signature, each signature by the ML-DSA-87
key its end's access token is bound to — and with every frame after
it sealed, AES-256-GCM under keys drawn from that hybrid exchange by
HKDF-SHA-384 (`@noble` for the post-quantum and X25519 parts, Web
Crypto for the rest): it
speaks the nine-byte frames, mints scopes and channels, and routes
what comes back. `wire.proxy.handle(transport)` makes a
handle over a Tauri app's `invoke` and `Channel`, where the Rust side
holds the connection and this side asks it frame by frame; the
transport is structurally typed, so this package never imports
`@tauri-apps/api`. Above the handle nothing differs, closure
included: each proxy channel ends with one empty message, and a
command's refusal carries its kind (`wire/proxy/commands.ts`).
Every stream is one frame ahead on either handle: a receiver credits
its sender as its consumer takes each frame (`wire/client/window.ts`),
and a credit says that and nothing else. Letting go of a reader before
its finish — a loop left early, `close` — sends the cancel of what it
read, where there is one: the request's own for a scope's answer, the
channel's own for a channel that has one (`wire/cancel.ts`); a reader
of a one-answer request takes its finish and sends nothing. Through
the proxy, the page's `wire_took` and `wire_dropped` carry those to
Rust, whose reader, dropped, sends the cancel.
`wire.proxy.status` and `reset` are the link's two commands; the
Rust side of all eight is the Rust SDK's `tauri_proxy` (feature
`tauri-proxy`).

## House rules

- One topic per file; the file is named for the type it holds.
- Hand-written error classes, one per Rust error enum, with a `kind`
  discriminant and the cause. Nothing throws a bare string.
- No `ws`, no `@tauri-apps/api`, no `node:` imports in `src/`. The
  globals used are `WebSocket`, `TextEncoder`, `TextDecoder`.
- Dependencies are pinned exact, as the Rust crates are, and are
  bumped by looking up the latest version, never by hand.
- No tests. Verification is `typecheck`, `build`, and the product
  used live against a running civilization.
- Doc comments wrap near 72 columns, in the present tense, and say
  what a thing is and why it is shaped so.
