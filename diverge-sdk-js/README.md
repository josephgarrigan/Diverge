# @diverge/sdk

The Diverge SDK for TypeScript. Every type of the civilization protocol is
a [zod](https://zod.dev) schema and the type inferred from it, and
every endpoint is a function that performs its exchange over a
handle. The package follows `diverge-sdk-rs` module for module and is
written against the protocol specification at
<https://protocol.diverge.network>.

## Install

```sh
pnpm add @diverge/sdk zod
```

zod is a dependency, not a peer, and it is named here all the same:
the package's schemas and the Model Context Protocol's — which come
from `@modelcontextprotocol/core` — compose only within one zod
instance, so a project that holds its own copy wants the same one.
ESM only. The main entry runs in any runtime with a global
`WebSocket`: a browser, a webview, Node 22.18 or later, Deno, Bun.
`@diverge/sdk/node` is what only a Node host has: the host's
identities and accounts on disk, the operating system's file locks
(shared with the Rust programs on the same root), and the wire's
listening half.

## Two ways to hold a civilization

A handle is where requests go. There are two makers, and nothing
above them tells the difference.

**Over the wire.** `wire.client.dial.dial(address, authenticator, civilization.endpoints.cancels)` opens a
WebSocket to the civilization — `ws://<address>/` when the address carries
no scheme, port 14980 by default — makes the handshake, and returns a
handle that speaks the protocol itself. This is the handle for Node,
Deno, Bun and any browser allowed to open the socket.

The handshake is three frames. This end sends two one-time keys
(X25519 and ML-KEM-1024), the account's public key and the account's
token; the civilization answers with its own one-time X25519 key, a
ciphertext encapsulated to this end's ML-KEM key, its public key, its
token, and a signature by that key; this end checks that the civilization's
key is the one its token is bound to, checks the signature, and sends
its own. Every frame after that is encrypted, AES-256-GCM under keys
only the two ends hold, drawn from both exchanges together, so they
hold while either does. The `authenticator` supplies both halves of
this end's part:

- `present()` answers `{ token, key, sign }`: the account's access
  token, bound to an ML-DSA-87 key as RFC 9449 (DPoP) binds one; that
  key's public half, 2592 bytes; and a function that signs with its
  private half. The package holds no key and no token of its own.
- `verify(token)` judges the civilization's token and answers
  `{ peer, thumbprint }`: who it is, and the key thumbprint its
  `cnf.jkt` names. It must verify the token against its issuer's
  keys: the handshake holds the civilization to whatever thumbprint this
  answers.

The cryptography is post-quantum, CNSA 2.0: ML-DSA-87 signatures and
the hybrid X25519 + ML-KEM-1024 exchange from `@noble/post-quantum`
and `@noble/curves`, in plain JavaScript; SHA-384, HKDF and AES-GCM
from the platform's `crypto.subtle`. It runs in Node and every current
browser alike.

**Through a proxy.** `wire.proxy.handle(transport)` returns a handle
whose connection lives on the other side of a Tauri boundary: the
app's Rust holds the authenticated connection and its own
`diverge_sdk::wire::client::Handle`, and this side asks it frame by
frame. The webview never holds an address or a credential. The
transport is two functions the app supplies from `@tauri-apps/api`:

```ts
import { Channel, invoke } from "@tauri-apps/api/core";
import { wire } from "@diverge/sdk";

const handle = wire.proxy.handle({
  invoke: (command, args) => invoke(command, args),
  channel: () => new Channel(),
});
```

The app's Rust side is the Rust SDK's `diverge_sdk::tauri_proxy`,
with the crate's `tauri-proxy` feature: the app manages one
`TauriProxy` and registers its eight commands beside its own.

```rust
tauri::Builder::default()
    .manage(diverge_sdk::tauri_proxy::TauriProxy::new(address, key))
    .invoke_handler(tauri::generate_handler![
        diverge_sdk::tauri_proxy::wire_request,
        diverge_sdk::tauri_proxy::wire_channel_request,
        diverge_sdk::tauri_proxy::wire_channel_response,
        diverge_sdk::tauri_proxy::wire_channel_response_finish,
        diverge_sdk::tauri_proxy::wire_took,
        diverge_sdk::tauri_proxy::wire_dropped,
        diverge_sdk::tauri_proxy::wire_status,
        diverge_sdk::tauri_proxy::wire_reset,
    ])
```

The page dials and learns how the link stands with
`wire.proxy.link.status(transport)`, and dials again after the connection
ended with `wire.proxy.reset(transport)`. Above the handle, the two
makers behave the same: when the connection ends, every open stream
fails with `closed` and every later send with a `connection` send
error, until the page dials again. The contract the eight commands
keep — every channel carries whole frames and then one empty
message, a frame crosses only after the page took the last, a
refusal carries its kind — is stated in
`src/wire/proxy/commands.ts`.

| command | arguments | answers |
|---|---|---|
| `wire_request` | `payload`, `responses: Channel`, `requests: Channel` | the scope number |
| `wire_channel_request` | `scope`, `payload`, `responses: Channel` | the channel number |
| `wire_channel_response` | `scope`, `channel`, `payload` | nothing |
| `wire_channel_response_finish` | `scope`, `channel` | nothing |
| `wire_took` | `channel`, a channel's id | nothing |
| `wire_dropped` | `channel`, a channel's id: the page lets go of it before its finish, and its cancel is sent | nothing |
| `wire_status` | none | a `WireStatus` |
| `wire_reset` | none | nothing |

## A first exchange

An endpoint is reached by importing it — `civilization.endpoints.<family>.<request>.client.execute` —
never by a string. The answer is the frame: `found`, `not_found`,
`unauthorized` and the civilization's own `error` are values to match, since
each is something the civilization said; a thrown error is the absence of
an answer.

```ts
import { civilization, shared, wire } from "@diverge/sdk";

const { handle } = await wire.client.dial.dial("127.0.0.1:" + civilization.DEFAULT_PORT, authenticator, civilization.endpoints.cancels);

// One answer.
const answer = await civilization.endpoints.accounts.get.client.execute(handle, { account: { issuer: "https://auth.example.com", subject: "ci" } });
if (typeof answer === "object" && "found" in answer) {
  console.log(answer.found.identity);
}

// A list held open: every account as `added`, then `listed`, then
// every change, folded into a `Listing` by the record's key.
const { list } = civilization.endpoints.accounts;
const accounts = new shared.listing.Listing(list.server.response.key);
const [stream, cancel] = await list.client.execute(handle, {});
for await (const frame of stream) {
  const change = list.server.response.change(frame);
  if (change !== null) {
    accounts.push(change);
  }
  if (frame === "listed") {
    await cancel.cancel();
  }
}
console.log(accounts.items.length);
```

A download streams chunks with their bytes; an upload answers the
content channels the civilization opens, from a source the caller
supplies — a `Uint8Array`, or an async iterable of them:

```ts
import { civilization } from "@diverge/sdk";

const agent = { name: "echo" };
const uploaded = await civilization.endpoints.agents.upload.client.execute(
  handle,
  { kind: "directory", agent, path: ["site"], files: ["index.html", "css/main.css"] },
  (path) => (path === null ? null : new TextEncoder().encode(`<!-- ${path} -->`)),
);
console.log(uploaded); // "uploaded", or why not
```

## What is here

- `wire` — the frames, the encodings, the client half, and the proxy
  half.
- `shared` — what more than one endpoint is made of: the one error,
  the filetree and its fold, the listing and its fold, the relay,
  the canonical form a value is hashed in, the question put to an authorizer, and `mcp`:
  the five MCP exchanges as frames, the server's error whole, and
  the attestation this SDK puts in a `_meta`.
- `civilization` — the civilization protocol: the exchange shapes under
  `client`, and every endpoint under `endpoints`, one folder each,
  with the request decoder a server dispatches by.
- `provider` — the provider protocol: every endpoint, the answerers a
  caller of a run implements, and the request decoder.
- `container_proxy` — the container proxy's protocol: `outside`, the
  scopes a provider opens into it, and `inside`, what a program in the
  container uses to register, serve and call MCP, reach its civilization and
  find its database.
- `postgres_supervisor` — the two lines the civilization and its Postgres
  supervisor exchange.

From `@diverge/sdk/node`: `identities`, `identity_diverge_network`,
`file_lock`, `process`, and the wire's `listen`.

The MCP shapes themselves — content blocks, tool results, params,
notifications — are `@modelcontextprotocol/core`'s own schemas,
used where the Rust uses rmcp and never renamed.

## Status

Every endpoint of the civilization's table has its folder, and every
schema is checked against the JSON Schema the civilization's own CLI
prints. Accounts, providers, the
database and the events have run live
against a civilization from this package. Agents, tools and the
connect have not yet: they are mirrored and
schema-checked, and their live run waits on a provider with an image
to run. The proxy handle has listed agents and templates live through the
viewer's Tauri side; the end-of-channel contract and the Rust SDK's
`tauri_proxy`, which the viewer now uses, are compiled and
type-checked but not yet run live.
