---
name: diverge-development
description: Making an agent or a tool of your own for Diverge and releasing it, from the program to a published image — the working examples to read first (the repositories the Diverge README links under Examples), what the program inside the image must answer (`POST /register`, a tool's `/mcp`, an agent's `/run` and `/enqueue`, on `$PORT` or 8080), the image's `.diverge/DIVERGE.md` and Containerfile, testing the program on your own machine, building the image with `diverge run images build` and testing it with the CLI (a tool by listing it on a test agent with `agents edit` and calling it with `agents connect` or `tools connect`, an agent by `agents message` with `watch`), and publishing at `registry.diverge.network`: getting the token for the registry's API from the CLI (`diverge identity.diverge.network accounts token`), creating the registry repository, adding a GitHub repository as its trusted publisher, the GitHub Actions release workflow (ready to copy, in this skill's `assets/`), recommendations for releases, and stating the version of Diverge an image is built for (`diverge_version`). Load it when asked to write, scaffold, build, test, publish or release a Diverge agent image or tool image, to set up its registry repository, its trusted publisher or its release workflow, or to say or change which version of Diverge an image supports.
---

# Developing an agent or a tool for Diverge

An agent or a tool is a program in a container image. This skill is the whole path from an empty folder to
an image anyone's daemon can run:

1. Read a working example.
2. Write the program: an HTTP server that answers the container contract.
3. Write the image's `.diverge/DIVERGE.md` and its Containerfile.
4. Test the program on your own machine.
5. Build the image with the CLI.
6. Test the image with the CLI.
7. Make the registry repository, and name the GitHub repository as its trusted publisher.
8. Set up the release workflow and release.
9. State the version of Diverge the image is built for. The release workflow does it.

Steps 1 to 6 need a running installation and nothing else. Steps 7 to 9 need an account at
`identity.diverge.network` with a username, and a GitHub repository.

This skill carries every command the path needs. The full account of each command is in the skill named
beside it: images in `diverge-images`, tools in `diverge-tools`, agents in `diverge-agents`, accounts and
tokens in `diverge-config`.

## 1. Read a working example first

Do not start from nothing. **Open the Diverge README
([github.com/divergenetwork/Diverge](https://github.com/divergenetwork/Diverge)) and read its Examples
section.** Each entry there is a repository of its own that builds an image and releases it to
`registry.diverge.network` from GitHub Actions, through a trusted publisher, as this skill describes. Pick
the one nearest to what you are making and read its program, its `.diverge/DIVERGE.md`, its Containerfile and its `.github` folder
before you write yours.

| you are making | read |
|---|---|
| a tool | Messenger, in the README's Examples |
| an agent with no model | Python-Agent |
| an agent that runs a model or a coding harness | the unofficial OpenRouter, Codex and Claude Code agents |
| an agent that asks other agents | Objective-Superintelligence |

The Diverge repository itself also holds images, built from its own workspace and not released one by one:
`diverge-examples/tools/*` (small tools: `memory` is the smallest), `diverge-tools/*`, `diverge-agents/*`.
They show the contract; the linked repositories also show a release.

## 2. What the program must answer

The program is an HTTP server on the container's loopback (`127.0.0.1`). It listens on the port the `PORT`
environment variable names, or `8080` when `PORT` is unset or not a port. Its only caller is the container
proxy, which the provider puts beside it at run time. **The proxy is never part of the image.**

| container | the proxy calls | the program answers |
|---|---|---|
| both | `POST /register`, once, before anything else | `2xx` with `{"dependencies":[…],"permissions":[…]}`; a non-`2xx` refuses the arguments, in the program's words |
| tool | `/mcp` | an MCP server over Streamable HTTP, already serving when `/register` is answered, whose `initialize` answer carries `serverInfo.name` |
| agent | `POST /run` | `2xx` as `text/event-stream`, each `data:` one chunk of the run; the stream's end is the run's end |
| agent | `POST /enqueue` | `204`: the messages are accepted into the run in progress; `409 {"kind":"closed"}` once the run has taken its last look |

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
- **Both members of the answer may be left out.** `dependencies` are the tool images an agent's program
  asks the daemon to deploy for it; a tool's are ignored. `permissions` are the grants the program holds
  when it asks the daemon for things. Ask for none you do not use.
- **Nothing reaches the program, and nothing it asks is served, before it has answered `/register`.**
  A program that asks the daemon something and holds its answer to `/register` for the reply waits on
  itself.
- **An MCP session must not end for being idle.** MCP server libraries often end a session after some
  minutes of silence or one that is slow to begin. The proxy keeps one session for the container's life, so
  turn both timeouts off.
- **An agent echoes what it takes.** The first chunks of a run are the messages' user parts, each under the
  `key` it was handed. See `/.diverge/DIVERGE.md` in `diverge-images` for a run's bodies and chunks.

What the program may ask in return is on the proxy, at `http://127.0.0.1:80`: the daemon's whole protocol,
the tools an agent is served, Postgres, and an agent's own run. The SDKs speak both sides, so use one
rather than writing the wire by hand: [`diverge-sdk`](https://crates.io/crates/diverge-sdk) for Rust
(`diverge_sdk::container_proxy::inside`) and [`@diverge/sdk`](https://www.npmjs.com/package/@diverge/sdk)
for TypeScript. **Depend on one exact version of the SDK** (`diverge-sdk = "1.0.4"`): it is the version of
Diverge the image is built for (step 9).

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
  `scope` (`instance` or `template`), and optionally `frontend` and `api`.
- An agent's: `type` (`"agent"`), `name`, `description`, `schema`, `memory`, `disk`, `mode`, and at least
  one of `chat` and `structured_decisions` as an object. No `scope`, `frontend` or `api`.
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
# 200, and the dependencies and permissions; the same request again is 409

curl -sS -X POST http://127.0.0.1:18080/mcp -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"curl","version":"0"}}}'
# the server's capabilities and name: check that "serverInfo" is there and its "name" is the one you mean
```

- Send arguments the schema refuses and see that `/register` refuses them, with a message a person can act
  on.
- For an agent, use `"kind":"agent"` and `"index":0` in place of `"owner"`, then `POST /run` and read the stream.
- What the program asks of the proxy (the daemon, Postgres, an agent's tools) is not there on your machine.
  A program that touches the proxy only when a tool is called can be tested this far; the rest is step 6.

## 5. Build the image with the CLI

`diverge run images build` builds a Containerfile on a provider, into the daemon's Store there, and answers
the digest. It is the only build an installation can run an image from: an image put into the provider's
container runtime any other way cannot be read by the daemon.

**The provider must build.** In `diverge run providers list`, a connected provider's
`capabilities.images.store.build.platforms` names what it builds for. No `store`, or no `build`: see
"Building an image" in `diverge-images`.

**The source must be in a volume on that provider.** The Containerfile's `COPY` reads from a directory of a
volume, and sees nothing else. Either:

- the provider is on this host: list the source folder as a fixed, read-only volume of the provider. The
  provider is stopped for it, which removes every container it runs, so do it only when the user agrees:
  ```bash
  diverge provider stop
  diverge provider volumes enable          # only if `diverge provider volumes enabled` prints false
  diverge provider volumes fixed add --name my-source --path /path/to/repository --bytes 34359738368 --mode read_only
  diverge provider start > start.out 2>&1; cat start.out
  ```
  A build then reads the folder as it is at that moment: edit, build again, nothing to upload.
- or create a volume and upload the source to it (`diverge-storage`). The CLI uploads only the files a
  request lists:
  ```bash
  diverge run volumes create '{"provider":{"issuer":"…","subject":"…"},"name":"my-source","bytes":1073741824,"mode":"persistent"}'
  FILES="$(git ls-files | jq -R . | jq -s -c .)"
  diverge run volumes upload --path . "{\"kind\":\"directory\",\"volume\":{\"provider\":{\"issuer\":\"…\",\"subject\":\"…\"},\"name\":\"my-source\"},\"path\":[],\"files\":$FILES}"
  ```

**Build.** The body carries the Containerfile's whole text, not a path. Let `jq` quote it:

```bash
BODY="$(jq -n --rawfile containerfile my-tool/Containerfile '{
  provider: {issuer: "https://identity.diverge.network", subject: "ronald.provider"},
  platforms: ["linux/amd64"],
  containerfile: $containerfile,
  context: {volume: "my-source", path: []}
}')"
diverge run images build "$BODY" > build.log 2>&1
tail -n 1 build.log
# {"built":{"digest":"sha256:…","bytes":7675239}}      or {"exists":{"digest":"sha256:…"}}
DIGEST="$(tail -n 1 build.log | jq -r '(.built // .exists).digest')"
```

- `context.path` is the directory of the volume the build reads from: `[]` is the volume's root. A crate in
  a workspace is built from the workspace's root, so the context is the root and the Containerfile names
  the folders.
- `platforms` are ones the provider builds for. The default provider builds for its own machine only. Every
  platform is built by the release (step 8), not here.
- A build that fails ends with `{"error":…}`; the `{"output":…}` lines before it say why. Other last lines
  (`"forbidden"`, `"not_found"`, `"context_held"`, `"insufficient_capacity"`, `"platform_unsupported"`) are
  in `diverge-images`.
- A build cannot be cancelled, and a Rust image takes minutes. Run it in the background with its output in
  a file.

**Read the document back.** This is the check that the image is one Diverge accepts:

```bash
diverge run images read --info --jq '.info? // empty | del(.body)' "{\"image\":{\"digest\":\"$DIGEST\"}}"
# {"type":"tool","name":"my-tool","description":"…","schema":{…},"memory":…,"disk":…,"mode":"lazy","scope":"instance"}
```

`{"error":…}` here is the document breaking a rule, and says which. `"missing"` is an image with no
`/.diverge/DIVERGE.md`: the Containerfile did not copy the folder.

## 6. Test the image with the CLI

An image in the daemon's Store is named by its digest alone. It needs no `references` until it is published.

### A tool

A tool exists only while an agent has it, so testing a tool takes an agent. Any agent does for `tester`:
Python-Agent, in the README's Examples, needs no model and no credential.

```bash
# a template of the image; nothing runs yet, and no tool exists yet
TPL="$(diverge run tools templates create --jq '.created // .exists'   "{\"image\":{\"digest\":\"$DIGEST\"},\"extra_memory\":0,\"extra_disk\":0,\"arguments\":{}}" | tr -d '"')"

# give the agent the tool: this makes the tool. On a running agent it is deployed at once, so the
# registration runs here; on a stopped agent the agent's next start deploys it.
diverge run agents edit "{\"agent\":{\"name\":\"tester\"},\"patch\":[{\"op\":\"add\",\"path\":\"/tools/$TPL\",\"value\":{}}]}"
# "edited", or {"partly_edited":{"failed":[{"template":"…","reason":{"error":…}}]}} with the start error

# call it as the agent, by its prefixed name: <your server's name, folded>_<tool>
diverge run agents connect list-tools '{"agent":{"name":"tester"}}'
diverge run agents connect call-tool --name my-tool_hello --arguments '{}' '{"agent":{"name":"tester"}}'

# name the tool itself: its template and its owner. The owner is {"agent":{"name":"tester"}} where your
# DIVERGE.md says "scope":"instance", and "template" where it says "scope":"template".
T="\"tool\":{\"template\":\"$TPL\",\"owner\":{\"agent\":{\"name\":\"tester\"}}}"

# what happened, the start error among it
diverge run logs "{\"of\":{\"type\":\"tool\",\"template\":\"$TPL\",\"owner\":{\"agent\":{\"name\":\"tester\"}}}}"
```

- **`tools connect` calls the tool as you, a client**, by the tool's own unprefixed names:
  `diverge run tools connect call-tool --name hello --arguments '{}' "{$T}"`. A tool that serves agents
  only, or that answers by who the calling agent is, must be called as an agent, as above.
- **The prefix is your server's name.** If `list-tools` shows another prefix than you expect, it is what
  your server answers as `serverInfo.name`, folded.
- **Look inside the container** when an answer is not enough:
  `diverge run tools exec --raw "{$T,\"argv\":[\"ls\",\"-la\",\"/\"]}"`.
- **A frontend or an API** is tested with `tools frontend` and `tools api` (`diverge-tools`).
- **A tool an agent's image declares** is the same tool template and the same program: test it listed on an
  agent first, then through an agent whose arguments declare it (`diverge-tools`).
- **Clean up:** take the tool from the agent (`{"op":"remove","path":"/tools/<id>"}`), which deletes the
  tool, then `diverge run tools templates delete '{"id":"<id>"}'`.

### An agent

```bash
TPL="$(diverge run agents templates create --jq '.created // .exists' \
  "{\"type\":\"agent\",\"image\":{\"digest\":\"$DIGEST\"},\"extra_memory\":0,\"extra_disk\":0,\"arguments\":{…}}" | tr -d '"')"
diverge run agents create "{\"template\":\"$TPL\",\"name\":\"my-agent-test\"}"                     # "created"

# send a message and print what the agent did with it, to the end of that run
diverge run agents message --timeout 300 '{"agent":{"name":"my-agent-test"},"type":"chat","watch":true,
  "content":[{"type":"text","text":"hello"}]}'

diverge run logs '{"of":{"type":"agent","name":"my-agent-test"}}'
```

- The first line is your message echoed, then every entry of the run. `"dropped"` means the program
  accepted the message and never echoed it: the echo is missing from its `/run`.
- A credential the image needs is a member of `arguments`. Build the body from a file; never type the value
  into a command or print it.
- `diverge run agents connect list-tools '{"agent":{"name":"my-agent-test"}}'` shows the tools the agent is
  served, its declared dependencies among them.

### What to check, and what each failure means

| what you see | what it means |
|---|---|
| `{"error":…}` on the first exchange or message, naming the arguments | `/register` refused them: the template's `arguments` break the schema, or the program's check and the schema disagree |
| `{"error":…}` saying the image is unavailable, or `"not_found"` from `images read` | the digest is not in the daemon's Store on a connected provider: it was built somewhere else, or not by `images build` |
| the create is refused for the image's document | `DIVERGE.md` is invalid, or its `type` is not the family's: an agent image made into a tool, or the reverse |
| calls work at first and fail once the tool has been quiet for some minutes | the MCP server's session timeouts are on (step 2) |
| `{"error":…}` on start that names no argument | the program was not there to answer `/register`: check that it listens on `127.0.0.1` at `PORT`, and that it does not end. The tool's or agent's log has the error. |

**Every change is a new image.** A rebuild is a new digest, a new digest is a new template, and a new
template is a new tool or agent. The old ones stay until they are deleted. When the test is over, tell the
user which templates, tools, agents and images the test made, and delete those, and only those, once they
agree: a delete is final.

## 7. The registry repository and its trusted publisher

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
- A release does not make the repository. Make it before the first release.

### Name the GitHub repository as a trusted publisher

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
- A publisher may push, tag, and state the version of Diverge a manifest is built for. It may not create,
  change or delete the repository, delete a tag, or see the publishers.
- One GitHub repository that publishes several images is added as a publisher of each registry repository.
- List them with `GET` of the same address; remove one with `DELETE …/publishers/<id>`. At most 16 to a
  repository.

## 8. Releases with GitHub Actions

The workflow is in this skill's folder, ready to copy. It is Messenger's, from the README's Examples, with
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
   digest to the run's summary, and states the version of Diverge of that digest (step 9).

Release with `gh workflow run release-<image>.yml` or the Actions page, then `gh run watch`. The summary
gives the image as a template names it:

```json
{"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "ronald/my-tool"}]}
```

Check it from an installation, which pulls it as anyone would:

```bash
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
version such as `1.0.4`. It is how anyone choosing an image for their installation finds the newest one
that is not newer than what they run. The image does not carry it, and a push does not set it: it is stated
of a manifest, by its digest, by whoever may push to the repository.

**It is the version of the Diverge SDK the image is built with**, because that is the container contract
the program speaks.

**In the release workflow, it is set by the SDK dependency and nothing else.** `diverge_version.py` reads
`diverge-sdk` from the image's `Cargo.toml`, following `workspace = true` to the workspace's, and the
`publish` job states it of the digest it has just tagged. So to change the version an image supports:

```toml
# Cargo.toml (the workspace's, or the image's)
diverge-sdk = "1.0.4"
```

```bash
cargo check            # Cargo.lock follows
# raise the image's own version too, commit both, and release
```

- **The requirement names exactly one version**: `1.0.4`, `=1.0.4` or `^1.0.4`. A range, or less than three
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
  -d '{"diverge_version":"1.0.4"}'
# 200: the manifest, with "diverge_version":"1.0.4"; {"diverge_version":null} clears it
```

The digest is the multi-platform image's, the one a template names. A platform's own digest is `404`.

**Reading it**, with no token for a public repository:

```bash
curl -sS https://registry.diverge.network/namespaces/ronald/repositories/my-tool/tags/latest
# {"name":"latest","digest":"sha256:…","diverge_version":"1.0.4",…}
curl -sS 'https://registry.diverge.network/namespaces/ronald/repositories/my-tool/manifests?diverge_version=1.0.4'
# the images built for 1.0.4 or lower, the highest version first: the first is the one to run on 1.0.4
```

An answer may be fifteen minutes old. A repository's own answer carries `latest_diverge_version`, the
highest stated of any of its images.

## Troubleshooting a release

| the run fails at | cause and fix |
|---|---|
| `version`, "states no version of the form 1.2.3" | `FOLDER/Cargo.toml` has no `version = "…"` line of its own. State it there, not by `version.workspace = true`. |
| `version`, a message from `diverge_version.py` | The SDK dependency is missing, is a `git` or `path` dependency with no version, or names a range. Depend on one exact version. |
| `version`, "the job has no `id-token: write` permission" | The calling workflow lacks `permissions: id-token: write`. |
| `version`, "answered no publisher token" | `identity.diverge.network` refused the run's token; the message carries its reason. |
| `version`, "would not take a push" | The registry repository does not exist, or this GitHub repository is not its publisher, or the publisher names an environment the job does not run in. Step 7. The `NAMESPACE` and `NAME` in the workflow must be the registry's. |
| `build`, `cargo` says the lockfile needs updating | `Cargo.lock` is behind `Cargo.toml`. Run `cargo check`, commit, release again. |
| `publish`, the manifest is refused | The image's `DIVERGE.md` is invalid, is the other type than the repository's, or differs between platforms. Fix the image; a repository's type never changes, so an image of the other type needs a new repository. |
| `publish`, "would not state … as built for Diverge" | Diverge has not released that version. The image is published: state a released version by hand (step 9). |

## Not verified

- The local test of step 4, the registry requests of step 7 with a GitHub account's token, and the release
  workflow with its version step have each been run and seen to work. The workflow as shipped here differs
  from the one that ran in one thing: the namespace is an input.
- A Google account's token at the registry (`--id`, `Bearer google:`) is from the registry's own account of
  itself, not run.
- The upload of a whole source tree with `git ls-files` (step 5) is from the upload command's rules, not
  run. Whether one request may list a very large number of files was not established.
- A publisher that names an `environment` has not been run.
- The workflow has released Rust images only. The changes for another language are not written.
- `@diverge/sdk`'s side of the container contract was not read for this skill.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
