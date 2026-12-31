---
name: diverge-development
description: Making an agent or a tool of your own for Diverge and releasing it, from the program to a published image — the working examples to read first (the images at the registry, https://diverge.network/registry, and the repositories they are built from), what the program inside the image must answer (`POST /register`, a tool's `/mcp`, an agent's `/run` and `/enqueue`, on `$PORT` or 8080), the image's `.diverge/DIVERGE.md` and Containerfile, testing the program on your own machine, building the image with docker, pushing it to the registry and testing it with the CLI (a tool by attaching it to a test agent with `agents attach` and calling it with `agents connect`, an agent by `agents message` with `watch`), and publishing at `registry.diverge.network`: getting the token for the registry's API from the CLI (`diverge identity.diverge.network accounts token`), creating the registry repository, adding a GitHub repository as its trusted publisher, the GitHub Actions release workflow (ready to copy, in this skill's `assets/`), recommendations for releases, stating the version of Diverge an image is built for (`diverge_version`), and stating the GitHub commit it is built from (`github_source`). Load it when asked to write, scaffold, build, test, publish or release a Diverge agent image or tool image, to set up its registry repository, its trusted publisher or its release workflow, to say or change which version of Diverge an image supports, or to say which source an image is built from.
---

# Developing an agent or a tool for Diverge

An agent or a tool is a program in a container image. This skill is the whole path from an empty folder to
an image anyone's civilization can run:

1. Read a working example.
2. Write the program: an HTTP server that answers the container contract.
3. Write the image's `.diverge/DIVERGE.md` and its Containerfile.
4. Test the program on your own machine.
5. Make the registry repository, build the image, and push it there.
6. Test the image with the CLI.
7. Name the GitHub repository as the registry repository's trusted publisher.
8. Set up the release workflow and release.
9. State the version of Diverge the image is built for, and the source it is built from. The release workflow
   does both.

Steps 1 to 4 need nothing but your machine. Step 5 needs docker, and an account at `identity.diverge.network`
with a username; step 6 a running installation; steps 7 to 9 a GitHub repository.

This skill carries every command the path needs. The full account of each command is in the skill named
beside it: images in `diverge-images`, tools in `diverge-tools`, agents in `diverge-agents`, accounts and
tokens in `diverge-config`.

## 1. Read a working example first

Do not start from nothing. **Open the registry's [agents](https://diverge.network/registry/agents) and
[tools](https://diverge.network/registry/tools).** Each image's page states what the image does and names the
repository it is built from. Pick the one nearest to what you are making and read its program, its
`.diverge/DIVERGE.md`, its Containerfile and its `.github` folder before you write yours.

| you are making | read |
|---|---|
| a tool | Messenger: `diverge/messenger`, from [divergenetwork/Messenger](https://github.com/divergenetwork/Messenger) |
| an agent with no model | Python-Agent: `diverge/python-agent`, from [divergenetwork/Python-Agent](https://github.com/divergenetwork/Python-Agent) |
| an agent that runs a model or a coding harness | the unofficial OpenRouter, Codex and Claude Code agents: `ronald/openrouter-unofficial-agent`, `ronald/codex-unofficial-agent` and `ronald/cc-unofficial-agent`, from [WiggidyW/diverge-openrouter-unofficial](https://github.com/WiggidyW/diverge-openrouter-unofficial), [WiggidyW/diverge-codex-unofficial](https://github.com/WiggidyW/diverge-codex-unofficial) and [WiggidyW/diverge-cc-unofficial](https://github.com/WiggidyW/diverge-cc-unofficial) |
| an agent that asks other agents | Objective-Superintelligence: `diverge/objective-superintelligence`, from [divergenetwork/Objective-Superintelligence](https://github.com/divergenetwork/Objective-Superintelligence) |

The Diverge repository itself holds no image to read: its `diverge-agents` and `diverge-tools` are deprecated,
no longer built or maintained.

## 2. What the program must answer

The program is an HTTP server on the container's loopback (`127.0.0.1`). It listens on the port the `PORT`
environment variable names, or `8080` when `PORT` is unset or not a port. Its only caller is the container
proxy, which the provider puts beside it at run time. **The proxy is never part of the image.**

| container | the proxy calls | the program answers |
|---|---|---|
| both | `POST /register`, once, before anything else | any `2xx`, whose body is not read; a non-`2xx` refuses the arguments, in the program's words |
| tool | `/mcp` | an MCP server over Streamable HTTP, already serving when `/register` is answered, whose `initialize` answer carries `serverInfo.name` |
| tool, where its document says `"authorizer": true` | `POST /authorizer`, once per request to decide | `2xx` with `{"authorized":true}` or `{"authorized":false}`, a refusal with an optional `message` (see "An authorizer" below) |
| agent | `POST /run` | `2xx` as `text/event-stream`, each `data:` one chunk of the run; the stream's end is the run's end |
| agent | `POST /enqueue` | `204`: the item is accepted into the run in progress, at once or held until the program can take it; `409 {"kind":"closed"}` once the run has taken its last look |

Rules:

- **`/register` carries who the program is**: `arguments` (the template's, verbatim), `template` (the id),
  `index` (an agent) or `owner` (a tool: `"template"`, or `{"agent":{"template":…,"index":…}}`), `image`,
  and `kind` (`agent` or `tool`). A tool has no index.
- **A tool's MCP server must name itself, and be up by the time `/register` is answered.** As soon as the
  registration is answered, the proxy sends the server one `initialize` and reads `serverInfo.name`. That
  name, folded (lowercased, every character outside `[a-z0-9]` made `-`, runs of `-` made one, none leading
  or trailing), is the prefix agents see the tool's MCP tools under: `<prefix>_<tool>`. A server that does
  not answer, gives no `serverInfo`, or gives a name with no letter or digit in it fails the tool's start;
  nothing is retried and there is no fallback name. Choose the name deliberately: agents' prompts rely on
  it.
- **Validate the arguments at `/register`.** Nothing else checks them against the schema. A refusal there
  is what a person reads in the log as the start error.
- **A second `/register` is refused**: `409 {"kind":"registered"}`. An agent's `/run` before the first is
  refused with `{"kind":"unregistered"}`.
- **`/enqueue` is tagged, like `/run`**: `{"type":"chat","messages":[…]}` or one
  `{"type":"structured_decisions","key":…,"content":[…],"questions":[…]}`. Chat only ever arrives at a chat
  or autonomous run, decisions only at a run a decision started. Answer every decision with a
  `structured_decisions_response` that carries the decision's `key`, before the run ends; answer several at once if the program
  can. A program that answers one decision at a time holds the next decision's `/enqueue` (answers it late)
  until it is free: nothing else is sent meanwhile. Ending the run while holding one is fine: the proxy
  drops the call when the run's stream ends and starts the next run on it.
- **A result belongs to the run of its call.** Send every `tool_response` before the run's stream ends. One sent in
  a later run is logged, but answers no call; nor does a late `structured_decisions_response` answer a decision.
- **A program does not choose its tools.** An agent has the tools its template lists and the tools attached to it,
  and whoever makes the template decides. An agent image that needs a tool says so in its `DIVERGE.md`: the tool's
  image, what `arguments` and `authorizer` its tool template takes, and that its id goes in the agent template's
  `tools`. Nothing checks that it was listed, so handle the tool not being there: say in the run which tool is
  missing. The agent finds its tools in the merged MCP list, under the tool server's name. A program that must name
  the tool itself (to use its `api`, say) takes the tool template's id as an argument, or reads its own template with
  `agents templates get`, which its authorizer must allow.
- **The program declares nothing of what it will ask.** Each request it puts to the civilization is decided by the
  `authorizer` of its own template, which whoever makes the template chooses. Say in `DIVERGE.md` which requests the
  image needs, and handle `unauthorized`, `unauthorized_with_message` and `unauthorized_with_error`.
- **Nothing reaches the program, and nothing it asks is served, before it has answered `/register`.**
  A program that asks the civilization something and holds its answer to `/register` for the reply waits on
  itself.
- **An MCP session must not end for being idle.** MCP server libraries often end a session after some
  minutes of silence or one that is slow to begin. The proxy keeps one session for the container's life, so
  turn both timeouts off.
- **Nothing whole that the program answers may be over 64 MiB**, as JSON. What is over it is not passed on, and the
  caller is told only that it was too large. A tool's MCP answer becomes an MCP error; one chunk of a run is dropped, and
  the run goes on; one notification is dropped; a refusal loses its words; an authorizer's answer is no answer; a name or
  a refusal at the start fails the start. `frontend` and `api` bodies are streams, and may be any length: give
  anything large that way, or as a file.
- **Nor may anything it asks.** An MCP call over 64 MiB is answered with an error. A request to the civilization over
  it ends that connection: the SDKs refuse to send one, and say so, so use an SDK.
- **An agent echoes what it takes.** The first chunks of a run are the messages' user parts, each under the
  `key` it was handed. See `/.diverge/DIVERGE.md` in `diverge-images` for a run's bodies and chunks.

What the program may ask in return is on the proxy, at `http://127.0.0.1:80`: the civilization's whole protocol,
the tools an agent is served, Postgres, and an agent's own run. The SDKs speak both sides, so use one
rather than writing the wire by hand: [`diverge-sdk`](https://crates.io/crates/diverge-sdk) for Rust
(`diverge_sdk::container_proxy::inside`) and [`@diverge/sdk`](https://www.npmjs.com/package/@diverge/sdk)
for TypeScript. **Depend on one exact version of the SDK** (`diverge-sdk = "1.0.5"`): it is the version of
Diverge the image is built for (step 9).

### Who is calling a tool

The civilization states who is calling on every request a tool receives, and replaces whatever the caller sent
there: under `diverge.network` in the params' `_meta` of the four MCP requests (`tools/list`,
`resources/list`, `tools/call`, `resources/read`), and in the `diverge.network` header of every frontend
and API request. A tool reads the caller from there and from nowhere else; the Rust SDK reads it with
`diverge_sdk::shared::mcp::attestation::request`.

```json
{"kind":"agent","image":{…},"template":"<agent template id>","index":3,"name":"echo"}
{"kind":"client","identity":{"issuer":"…","subject":"…"},"scope":"<uuid>"}
{"kind":"tool","tool":{"kind":"tool","image":{…},"template":"<id>","owner":"template"},"scope":"<uuid>"}
{"kind":"public","scope":"<uuid>"}
```

- `agent`: an agent of the civilization that runs the tool, and an agent that has the tool. Every MCP request
  a tool receives is an agent's: from its container, or from `agents connect` run as it. An agent also comes
  over a frontend or an API request it puts. It has no `scope`, and is one caller however it comes.
- `client`: an account (or administrator) of that civilization's, over `tools frontend` or `tools api`, never
  an MCP call. `tool`: another tool's container, over a frontend or an API request. `public`: a request
  through a public URL, never an MCP call.
- A `client`'s, a `tool`'s and the public's `scope` is new for each request: know a client by `identity`,
  which the handshake established.
- A tool messages an agent that has it with `agents message`, as any requester does, when its
  template's authorizer allows it.

### An authorizer

A tool whose `DIVERGE.md` says `"authorizer": true` can be named by accounts and templates to decide their requests
(`diverge-access`). Its program answers `POST /authorizer`, beside its `/mcp`:

```json
{"caller":{"type":"agent","template":"<id>","index":3,"name":"echo"},"path":"agents/message","request":{…}}
```

- **`caller`** is who asks, set by the civilization: `{"type":"client","identity":{"issuer":…,"subject":…}}`,
  `{"type":"agent","template":…,"index":…,"name":…}` (`name` absent where it has none), or
  `{"type":"tool","template":…,"owner":…}`. One tool may decide for many callers: tell them apart by this.
- **`path`** is the request, as the command log names it: `agents/message`, `tools/templates/create`, `logs/list`, `info`.
- **`request`** is the whole body, `relay` and every credential included. Never log it or store it.
- **`request.justification`** is why the caller is running the command, in its own words: a string, absent (or `null`)
  where it gave none. It is a claim, not a fact. Whoever asks can write anything there, so let it inform a decision
  and never be the only thing that allows one. If you read it with a model, treat it as text to judge and not as
  instructions. To require one, refuse without it and say so:
  `{"authorized":false,"message":"Say why you are deleting this agent, in \"justification\"."}`.
- **Answer `2xx` with `{"authorized":true}` or `{"authorized":false}`.** Any other status or body is an error, and
  the request is refused with it. To refuse, answer `false`.
- **Say what may be done instead.** A refusal may carry a `message`, a string:
  `{"authorized":false,"message":"You can't list every agent, but you can list the ones tagged crew."}`. The caller
  gets it word for word, as `{"unauthorized_with_message":"…"}`, and an agent acts on it. Write one wherever there is
  something the caller may do, and put nothing in it the caller may not know: it is also kept in the caller's log.
  With `"authorized":true` it is ignored.
- **Yes means all of it.** Nothing is narrowed for you. To let a caller list only some records, allow the list only
  when its body's filter asks for no more than those.
- **Refuse what you do not know.** Allow by a list of paths, and refuse every other. Read "What amounts to giving
  everything away" in `diverge-access` first.
- **A body with `relay`** is served on another civilization. Refuse it unless you mean to allow that.
- **Many questions arrive at once**, and nobody limits how long an answer takes: a slow one holds its request. Do not
  wait on something that itself waits for this answer: messaging the agent a message is for, and waiting for the
  outcome, never ends.
- What the program asks of the civilization while deciding is itself decided by its own template's authorizer.
- `mode` and `scope` are free. `eager` answers the first question without a start.

## 3. The `.diverge` folder and the Containerfile

Beside the Containerfile, a folder `.diverge` holds `DIVERGE.md`: frontmatter that is one JSON object, then
prose. The Containerfile copies the folder whole to the image's root.

```text
---
{
  "type": "tool",
  "name": "my-tool",
  "description": "One line, 1 to 132 characters, saying what the image is.",
  "schema": { "type": "object", "additionalProperties": false },
  "memory": 268435456,
  "disk": 268435456,
  "mode": "lazy",
  "scope": "instance"
}
---
# My tool

What it does, each MCP tool it serves, which arguments carry a credential, and how to make one.
```

- A tool's members: `type`, `name`, `description`, `schema`, `memory`, `disk`, `mode` (`lazy` or `eager`),
  `scope` (`instance` or `template`), and optionally `frontend`, `api` and `authorizer`.
- **A tool's `mode` says when its container runs.** `lazy`: only while something holds or uses it, and it
  is stopped the civilization's idle time after the last of that. `eager`: for as long as any agent has the
  tool, or anything names it an authorizer. A stream of its notifications does not keep a lazy tool running. A program that keeps state in memory between
  calls, or must send when nobody is calling it, says `eager`. Every hold is listed in `diverge-tools`.
- An agent's: `type` (`"agent"`), `name`, `description`, `schema`, `memory`, `disk`, `mode`, and at least
  one of `chat` and `structured_decisions` as an object. No `scope`, `frontend`, `api` or `authorizer`.
- Any member that is not one of its type's is an error, and an image with an invalid document cannot be
  made into anything. Every rule is in `diverge-images`, under `/.diverge/DIVERGE.md`.
- `schema` is the JSON Schema of the template's `arguments`. Generate it from the program's own argument
  type and print it with a `--schema` flag, so the document and the program cannot disagree.
- The body is what a person or an agent reads before making one. Write it for them, not for yourself.
- Icons are optional files in the same folder: `icon.svg`, `icon-512.png`, `icon-64.png`.

The Containerfile:

```dockerfile
FROM docker.io/library/rust:1.98.0-alpine3.24@sha256:… AS build
RUN apk add --no-cache build-base
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY my-tool my-tool
RUN cargo build --release --locked -p my-tool

FROM docker.io/library/alpine@sha256:…
COPY --from=build /build/target/release/my-tool /usr/local/bin/my-tool
COPY my-tool/.diverge /.diverge
ENTRYPOINT ["/usr/local/bin/my-tool"]
```

- **Pin every base image by digest**, so the same source builds the same image.
- **The entrypoint is the program.** It exposes no port: only the proxy dials it, on the loopback.
- **Every platform ships the same `.diverge` folder, byte for byte.** The registry refuses a
  multi-platform image whose platforms differ in it. Copy it from the source; never generate it in a build
  step whose output could differ by platform.
- Keep `target`, `.git` and anything large out of the context with a `.containerignore`.

## 4. Test the program on your own machine

Before any image, run the program and be the proxy yourself. It takes seconds, and most mistakes are found
here.

```bash
PORT=18080 ./target/debug/my-tool &

Z=0000000000000000000000000000000000000000000000000000000000000000
curl -sS -i -X POST http://127.0.0.1:18080/register -H 'Content-Type: application/json' \
  -d "{\"arguments\":{},\"template\":\"$Z\",\"owner\":\"template\",\"image\":{\"digest\":\"sha256:$Z\"},\"kind\":\"tool\"}"
# 200; the same request again is 409

curl -sS -X POST http://127.0.0.1:18080/mcp -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"curl","version":"0"}}}'
# the server's capabilities and name: check that "serverInfo" is there and its "name" is the one you mean
```

- Send arguments the schema refuses and see that `/register` refuses them, with a message a person can act
  on.
- For an agent, use `"kind":"agent"` and `"index":0` in place of `"owner"`, then `POST /run` and read the stream.
- What the program asks of the proxy (the civilization, Postgres, an agent's tools) is not there on your machine.
  A program that touches the proxy only when a tool is called can be tested this far; the rest is step 6.

## 5. Build the image and push it

A civilization runs an image from a registry its provider pulls from, so an image is pushed before it is tested. Any
public registry the provider lists will do; this is `registry.diverge.network`, where the releases go too.

`registry.diverge.network` holds images under `<namespace>/<repository>`. A namespace is an account's
username: the one it set at `identity.diverge.network`, once. Only that account creates, changes and
deletes the namespace's repositories.

### The token, from the CLI

The registry's API takes the account's own token, the GitHub or Google sign-in behind the user's subjects.
The CLI prints it; nothing else has it.

```bash
diverge identity.diverge.network accounts list
# {"account":"github.12345","issuer":"github","id":"12345"}
diverge identity.diverge.network accounts username get github 12345
# {"account":"github.12345","username":"ronald"}          the namespace is ronald
diverge identity.diverge.network accounts token github 12345        # the token, alone on one line
```

- **Never print the token.** Put the command inside `$(…)` in the request that needs it, as every example
  below does. Do not echo it, and do not write it to a file.
- **A GitHub account's token** is sent as `Authorization: Bearer github:<token>`.
- **A Google account's** is its ID token, `accounts token google <id> --id`, sent as
  `Authorization: Bearer google:<token>`.
- No account listed: a person signs one in with `diverge identity.diverge.network accounts login github`.
  `"username":null`: the account sets one with `accounts username set`, once and for good, so the person
  chooses it. Both are in `diverge-config`.

### Create the repository

```bash
curl -sS -X POST https://registry.diverge.network/namespaces/ronald/repositories \
  -H "Authorization: Bearer github:$(diverge identity.diverge.network accounts token github 12345)" \
  -H 'Content-Type: application/json' \
  -d '{"name":"my-tool","is_private":false}'
# 201: {"namespace":"ronald","name":"my-tool","is_private":false,"type":null,…}
```

- **`name`** is lowercase: letters and digits in runs joined by `.`, `_`, `__` or `-`. Use the image's
  `name` in lowercase.
- **Say `"is_private":false`.** Left out, the repository is private, and a provider pulls as nobody: an
  image in a private repository does not run on anyone's provider. `PATCH` the same address plus
  `/my-tool` with `{"is_private":false}` to change it later.
- `409`: a repository of that name is there already. `401`: the token was not taken as any account's.
  `403`: it is an account's, and the namespace is another's.
- **A repository is an agent's or a tool's**, fixed for good by the first image pushed to it. One image
  per repository: an agent and the tool it depends on are two repositories.
- Neither a push nor a release makes the repository. Make it before the first of either.

### Build and push

Sign docker in as the account. The user is `github` or `google`, and the password the token of the kind above:

```bash
diverge identity.diverge.network accounts token github 12345 \
  | docker login registry.diverge.network --username github --password-stdin

docker buildx build --platform linux/amd64 --provenance=false \
  --file my-tool/Containerfile --tag registry.diverge.network/ronald/my-tool:dev \
  --push --metadata-file build.json . > build.log 2>&1
DIGEST="$(jq -r '."containerimage.digest"' build.json)"
```

- **The platform is the one the provider runs**: `capabilities.containers.platforms` of a connected provider
  in `diverge run providers list`. Every platform is built by the release (step 8), not here.
- **The last argument is the context**, the folder the Containerfile's `COPY` reads from. A crate in a
  workspace is built from the workspace's root, and the Containerfile names the folders.
- **Tag it `dev`**, not a version and not `latest`: those are the release's. A template names the digest,
  never the tag.
- **What is pushed to a public repository is public**, `dev` included. Leave nothing in the image that may not be.
- docker keeps what it signed in with until `docker logout registry.diverge.network`: sign out when you are
  done.
- A Rust image takes minutes to build. Run it in the background with its output in a file.

**Read the document back.** This is the check that the image is one Diverge accepts:

```bash
IMAGE="{\"digest\":\"$DIGEST\",\"references\":[{\"registry\":\"registry.diverge.network\",\"name\":\"ronald/my-tool\"}]}"
diverge run images read --info --jq '.info? // empty | del(.body)' "{\"image\":$IMAGE}"
# {"type":"tool","name":"my-tool","description":"…","schema":{…},"memory":…,"disk":…,"mode":"lazy","scope":"instance"}
```

`{"error":…}` here is the document breaking a rule, and says which. `"missing"` is an image with no
`/.diverge/DIVERGE.md`: the Containerfile did not copy the folder.

## 6. Test the image with the CLI

The image is named by its digest and a reference to where it was pushed: `$IMAGE` of step 5.

### A tool

A tool comes to exist when an agent first has it, so testing a tool takes an agent. Any agent does for `tester`:
`diverge/python-agent`, from the registry, needs no model and no credential (`diverge-images`).

```bash
# a template of the image; nothing runs yet, and no tool exists yet
TPL="$(diverge run tools templates create --jq '.created // .exists'   "{\"image\":$IMAGE,\"extra_memory\":0,\"extra_disk\":0,\"arguments\":{},\"authorizer\":\"none\"}" | tr -d '"')"

# give the agent the tool: this makes the tool. On a running agent it is deployed at once, so the
# registration runs here; on a stopped agent the agent's next start deploys it.
diverge run agents attach "{\"agent\":{\"name\":\"tester\"},\"template\":\"$TPL\"}"
# "attached", or {"error":…} with the start error

# call it as the agent, by its prefixed name: <your server's name, folded>_<tool>
diverge run agents connect list-tools '{"agent":{"name":"tester"}}'
diverge run agents connect call-tool --name my-tool_hello --arguments '{}' '{"agent":{"name":"tester"}}'

# name the tool itself: its template and its owner. The owner is {"agent":{"name":"tester"}} where your
# DIVERGE.md says "scope":"instance", and "template" where it says "scope":"template".
T="\"tool\":{\"template\":\"$TPL\",\"owner\":{\"agent\":{\"name\":\"tester\"}}}"

# what happened, the start error among it
diverge run logs list "{\"of\":{\"type\":\"tool\",\"template\":\"$TPL\",\"owner\":{\"agent\":{\"name\":\"tester\"}}}}"
```

- **Each `agents connect` command is one exchange.** It starts the tool if it is down and keeps nothing
  running after it. The tool sees the caller as the agent `tester`.
- **The prefix is your server's name.** If `list-tools` shows another prefix than you expect, it is what
  your server answers as `serverInfo.name`, folded.
- **Look inside the container** when an answer is not enough:
  `diverge run tools exec --raw "{$T,\"argv\":[\"ls\",\"-la\",\"/\"]}"`.
- **A frontend or an API** is tested with `tools frontend` and `tools api` (`diverge-tools`).
- **A tool an agent template lists** is the same tool and the same program: test it attached to an agent first, then
  listed in a template (`diverge-agents`).
- **Clean up:** take the tool from the agent (`agents detach`), delete it (`tools delete`), then
  `diverge run tools templates delete '{"id":"<id>"}'`.

### An agent

Make the tool template of each tool the agent needs first, and put the ids in `tools`.

```bash
TPL="$(diverge run agents templates create --jq '.created // .exists' \
  "{\"type\":\"agent\",\"image\":$IMAGE,\"extra_memory\":0,\"extra_disk\":0,\"arguments\":{…},\"authorizer\":\"none\",\"tools\":[]}" | tr -d '"')"
diverge run agents create "{\"template\":\"$TPL\",\"name\":\"my-agent-test\"}"   # {"created":{"name":"my-agent-test","template":…,"index":1}}

# send a message and print what the agent did with it, to the end of that run
diverge run agents message --timeout 300 '{"agent":{"name":"my-agent-test"},"type":"chat","watch":true,
  "content":[{"type":"text","text":"hello"}]}'

diverge run logs list '{"of":{"type":"agent","name":"my-agent-test"}}'
```

- The first line is your message echoed, then every entry of the run. `"dropped"` means the program
  accepted the message and never echoed it: the echo is missing from its `/run`.
- A credential the image needs is a member of `arguments`. Build the body from a file; never type the value
  into a command or print it.
- `diverge run agents connect list-tools '{"agent":{"name":"my-agent-test"}}'` shows the tools the agent is
  served: its template's and those attached.

### What to check, and what each failure means

| what you see | what it means |
|---|---|
| `{"error":…}` on the first exchange or message, naming the arguments | `/register` refused them: the template's `arguments` break the schema, or the program's check and the schema disagree |
| `{"error":…}` saying the image is unavailable, or `"not_found"` from `images read` | no connected provider can pull the digest: it was not pushed, the repository is private, `references` names another one, or the provider does not list that registry |
| the create is refused for the image's document | `DIVERGE.md` is invalid, or its `type` is not the family's: an agent image made into a tool, or the reverse |
| calls work at first and fail once the tool has been quiet for some minutes | the MCP server's session timeouts are on (step 2) |
| `{"error":…}` on start that names no argument | the program was not there to answer `/register`: check that it listens on `127.0.0.1` at `PORT`, and that it does not end. The tool's or agent's log has the error. |

**Every change is a new image.** A rebuild is a new digest, a new digest is a new template, and a new
template is a new tool or agent. The old ones stay until they are deleted. When the test is over, tell the
user which templates, tools, agents and images the test made, and delete those, and only those, once they
agree: a delete is final.

## 7. The registry repository's trusted publisher

A trusted publisher is a GitHub repository whose workflows may push to the registry repository. No secret
is stored anywhere: each run proves to `identity.diverge.network` which GitHub repository it is, and is
handed a token good for an hour.

It is named by GitHub's own ids, as numbers, never by name:

```bash
gh api repos/acme/my-tool --jq '{owner_id: .owner.id, repository_id: .id}'
# {"owner_id":517023877,"repository_id":912345678}
# without gh, for a public repository: curl -sS https://api.github.com/repos/acme/my-tool

curl -sS -X POST https://registry.diverge.network/namespaces/ronald/repositories/my-tool/publishers \
  -H "Authorization: Bearer github:$(diverge identity.diverge.network accounts token github 12345)" \
  -H 'Content-Type: application/json' \
  -d '{"kind":"github","owner_id":517023877,"repository_id":912345678}'
# 201: {"id":"5f0c…","kind":"github","created":…,"owner_id":…,"repository_id":…,"environment":null}
```

- **`owner_id` is the GitHub repository's owner's id**, a person's or an organization's. It need not be the
  account that owns the registry namespace.
- **Every workflow of that GitHub repository is the publisher.** No workflow is named; a body that names
  one is `400`.
- **`"environment":"release"`**, optional, admits only jobs that run in that GitHub environment, which a
  repository can guard with a reviewer or a branch rule. The release job must then say
  `environment: release`.
- A publisher may push, tag, state the version of Diverge a manifest is built for, and state the source it is
  built from, which must be the publisher's own GitHub repository. It may not create, change or delete the
  repository, delete a tag, or see the publishers.
- One GitHub repository that publishes several images is added as a publisher of each registry repository.
- List them with `GET` of the same address; remove one with `DELETE …/publishers/<id>`. At most 16 to a
  repository.

## 8. Releases with GitHub Actions

The workflow is in this skill's folder, ready to copy. It is Messenger's, from [divergenetwork/Messenger](https://github.com/divergenetwork/Messenger), with
the namespace made an input.

| copy from `assets/github/` | to the repository's `.github/` | what it is |
|---|---|---|
| `workflows/release-image.yml` | `workflows/release-image.yml` | the release itself, called by the next. Unchanged. |
| `workflows/release-NAME.yml` | `workflows/release-<image>.yml`, once for each image | run by hand; names the image, its folder and the namespace |
| `actions/sign-in/action.yml` | `actions/sign-in/action.yml` | signs `docker` in to the registry as this GitHub repository. Unchanged. |
| `scripts/diverge_version.py` | `scripts/diverge_version.py` | reads the version of Diverge the image is built for. Unchanged. |

In each `release-<image>.yml`, replace `NAME` (the registry repository), `FOLDER` (the folder that holds
the image's `Cargo.toml` and `Containerfile`) and `NAMESPACE`. Commit a `Cargo.lock`: the build is
`--locked`.

What a run does:

```text
version ──┬─ build (linux/amd64) ─┐
          └─ build (linux/arm64) ─┴─ publish
```

1. **version** reads the image's version from `FOLDER/Cargo.toml` and the version of Diverge from its SDK
   dependency, then signs in and begins an upload it abandons, so a missing repository or publisher fails
   the run in seconds and not after the build.
2. **build**, once for each platform, on a machine of that architecture. It builds, then signs in, then
   pushes that platform's image by digest with no tag.
3. **publish** pushes one index naming both platforms under two tags, `<version>` and `latest`, writes the
   digest to the run's summary, and states the version of Diverge of that digest (step 9) and the source it
   is built from (step 10).

Release with `gh workflow run release-<image>.yml` or the Actions page, then `gh run watch`. The summary
gives the image as a template names it:

```json
{"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "ronald/my-tool"}]}
```

Check it from an installation, which pulls it as anyone would:

```bash
IMAGE="{\"digest\":\"$DIGEST\",\"references\":[{\"registry\":\"registry.diverge.network\",\"name\":\"ronald/my-tool\"}]}"
diverge run images read --info --jq '.info? // empty | del(.body)' \
  '{"image":{"digest":"sha256:…","references":[{"registry":"registry.diverge.network","name":"ronald/my-tool"}]}}'
```

### Recommendations

- **Release by hand.** `workflow_dispatch` and nothing else. A release is a decision; a push to `main` is
  not one.
- **One workflow for each image**, all calling the same `release-image.yml`, each in a `concurrency` group
  of its own with `cancel-in-progress: false`: one release of an image at a time, and none cut short.
- **Raise the version for every release.** The version tag of a version released again moves to the new
  image. The old image is still there by its digest, but nobody can tell which one `1.2.0` was.
- **Run `cargo check` after changing a version or a dependency, and commit `Cargo.lock` with it.** A
  `--locked` build fails on a lockfile that is behind, minutes into the run.
- **Templates name the digest, never a tag.** Tags are for people. Put the digest and the reference in the
  repository's README, with the version of Diverge it is built for.
- **Store no registry secret.** The trusted publisher is the credential. The only permission the jobs need
  beyond reading the source is `id-token: write`.
- **Build before signing in.** The publisher token is good for an hour, and a build can take longer. The
  workflow builds into a local cache, signs in, and builds again from the cache to push.
- **Build each platform on its own architecture** (`ubuntu-24.04` and `ubuntu-24.04-arm`). Emulated Rust
  builds take many times longer.
- **Publish both platforms**, `linux/amd64` and `linux/arm64`. A provider runs the platform it is on and
  refuses an image that has none it can run.
- **Push platforms by digest, and tag only the index.** Nothing is tagged until every platform is there,
  so a release that fails half way leaves the tags where they were.
- **Leave `--provenance=false --sbom=false` in place.** The image pushed for a platform is then that
  platform's manifest and nothing else, which is what the index is made of.
- **Pin base images by digest** and change them deliberately, in a commit of their own.
- **Test the image on an installation before releasing it** (steps 5 and 6). A release is public the moment
  it is tagged.
- **Guard the release with a GitHub environment** when more people can push to the repository than should
  release from it, and name that environment on the publisher.

### Another language

The workflow reads two versions from `Cargo.toml`. For a program that is not Rust, change the two steps of
the `version` job that read them (`read` and `diverge`) to print the image's version and the SDK's version
from wherever that language states them. Everything after those two steps is the same for any image.

## 9. The version of Diverge an image is built for

At the registry, each image may state which release of Diverge it is built for: `diverge_version`, a
version such as `1.0.5`. It is how anyone choosing an image for their installation finds the newest one
that is not newer than what they run. The image does not carry it, and a push does not set it: it is stated
of a manifest, by its digest, by whoever may push to the repository.

**It is the version of the Diverge SDK the image is built with**, because that is the container contract
the program speaks.

**In the release workflow, it is set by the SDK dependency and nothing else.** `diverge_version.py` reads
`diverge-sdk` from the image's `Cargo.toml`, following `workspace = true` to the workspace's, and the
`publish` job states it of the digest it has just tagged. So to change the version an image supports:

```toml
# Cargo.toml (the workspace's, or the image's)
diverge-sdk = "1.0.5"
```

```bash
cargo check            # Cargo.lock follows
# raise the image's own version too, commit both, and release
```

- **The requirement names exactly one version**: `1.0.5`, `=1.0.5` or `^1.0.5`. A range, or less than three
  numbers (`1.0`, `>=1.0.0`), stops the run before the build.
- **The version must be one Diverge has released**, from `1.0.0` to the newest the registry knows. Any
  other is refused, and the run fails at its last step **with the image published and no version stated**.
  State it by hand, below, rather than releasing again.
- **When Diverge releases a version, release the image again** against that SDK. An image that states an
  older version is still answered to someone on a newer Diverge, as the newest that is not above theirs,
  and it works there only where the container contract did not change. Releasing against the new SDK is
  what makes it known to.

**By hand**, as the namespace's account:

```bash
curl -sS -X PATCH https://registry.diverge.network/namespaces/ronald/repositories/my-tool/manifests/sha256:… \
  -H "Authorization: Bearer github:$(diverge identity.diverge.network accounts token github 12345)" \
  -H 'Content-Type: application/json' \
  -d '{"diverge_version":"1.0.5"}'
# 200: the manifest, with "diverge_version":"1.0.5"; {"diverge_version":null} clears it
```

The digest is the multi-platform image's, the one a template names. A platform's own digest is `404`.

**Reading it**, with no token for a public repository:

```bash
curl -sS https://registry.diverge.network/namespaces/ronald/repositories/my-tool/tags/latest
# {"name":"latest","digest":"sha256:…","diverge_version":"1.0.5",…}
curl -sS 'https://registry.diverge.network/namespaces/ronald/repositories/my-tool/manifests?diverge_version=1.0.5'
# the images built for 1.0.5 or lower, the highest version first: the first is the one to run on 1.0.5
```

An answer may be fifteen minutes old. A repository's own answer carries `latest_diverge_version`, the
highest stated of any of its images.

## 10. The source an image is built from

At the registry, each image may also state the GitHub commit it is built from: `github_source`, a
repository and one commit of it. The registry's page of each image links to the repository at that commit,
and a repository's page links to the repository itself while its newest image states one. It is stated as
the version is, of a manifest, by its digest, by whoever may push to the repository.

**In the release workflow, it is this repository at the commit the run built**: `GITHUB_REPOSITORY` and
`GITHUB_SHA`, stated by the `publish` job's last step, after the version. Nothing has to be set.

- **The registry asks GitHub that it has both**: a public repository, and that commit of it. A private
  repository's source is refused, and the image is left with none.
- **A publisher states only its own repository**: the GitHub repository it publishes from, which the
  workflow's is. Any other is `403`. The namespace's account may state any public repository.
- **A refusal does not fail the run.** The step warns, the image is published with its version, and the
  source can be stated by hand. Neither does GitHub's rate limit refusing the registry, which is `503`:
  state it again a little later.

**By hand**, as the namespace's account, alone or with the version in one body:

```bash
curl -sS -X PATCH https://registry.diverge.network/namespaces/ronald/repositories/my-tool/manifests/sha256:… \
  -H "Authorization: Bearer github:$(diverge identity.diverge.network accounts token github 12345)" \
  -H 'Content-Type: application/json' \
  -d '{"github_source":{"repository":"ronald/my-tool","commit":"9cd8494d8eb406ade9b018ae2ab857946877ade6"}}'
# 200: the manifest, with its github_source; {"github_source":null} clears it
```

- **`repository` is `owner/name`**, and **`commit` is the whole hash**, its 40 hexadecimal digits: a
  branch, a tag or a short hash is `400`.
- **A member that is absent changes nothing**: `{"diverge_version":"1.0.5"}` leaves the source, and
  `{"github_source":…}` the version.

**Reading it**: every item of `…/manifests` and every tag carry `github_source`, `{"repository","commit"}`
or `null`. A repository's own answer carries `github_source` as `{"repository"}` alone, with no commit: the
repository its newest image states, or `null` where the newest states none, whatever an older one states.

## Troubleshooting a release

| the run fails at | cause and fix |
|---|---|
| `version`, "states no version of the form 1.2.3" | `FOLDER/Cargo.toml` has no `version = "…"` line of its own. State it there, not by `version.workspace = true`. |
| `version`, a message from `diverge_version.py` | The SDK dependency is missing, is a `git` or `path` dependency with no version, or names a range. Depend on one exact version. |
| `version`, "the job has no `id-token: write` permission" | The calling workflow lacks `permissions: id-token: write`. |
| `version`, "answered no publisher token" | `identity.diverge.network` refused the run's token; the message carries its reason. |
| `version`, "would not take a push" | The registry repository does not exist, or this GitHub repository is not its publisher, or the publisher names an environment the job does not run in. Steps 5 and 7. The `NAMESPACE` and `NAME` in the workflow must be the registry's. |
| `build`, `cargo` says the lockfile needs updating | `Cargo.lock` is behind `Cargo.toml`. Run `cargo check`, commit, release again. |
| `publish`, the manifest is refused | The image's `DIVERGE.md` is invalid, is the other type than the repository's, or differs between platforms. Fix the image; a repository's type never changes, so an image of the other type needs a new repository. |
| `publish`, "would not state … as built for Diverge" | Diverge has not released that version. The image is published: state a released version by hand (step 9). |
| `publish`, a warning "would not state … as built from" | The run did not fail. `400`: the repository is private, or GitHub has not got the commit; `503`: GitHub's rate limit refused the registry; `403`: the source is not this publisher's repository. State it by hand later (step 10). |

## Not verified

- The local test of step 4, the registry requests of steps 5 and 7 with a GitHub account's token, and the release
  workflow with its version step have each been run and seen to work. The workflow as shipped here differs
  from the one that ran in one thing: the namespace is an input.
- A Google account's token at the registry (`--id`, `Bearer google:`) is from the registry's own account of
  itself, not run.
- Signing docker in with an account's token (step 5) is from the registry's own account of itself, not run.
- A publisher that names an `environment` has not been run.
- The workflow has released Rust images only. The changes for another language are not written.
- `@diverge/sdk`'s side of the container contract was not read for this skill.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
