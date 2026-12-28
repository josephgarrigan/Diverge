---
name: diverge-images
description: Container images in Diverge — what an image reference is (`{digest, references:[{registry,name}]}`), where a provider gets an image from (its Store, its podman cache, a listed registry, the caller), how to build an image of your own and have a provider run it, the civilization's Stores (`diverge run images push|list|get|delete|merge|publish`), the image's `/.diverge/DIVERGE.md` (frontmatter `type` of `agent` or `tool`, `name`, `description`, `schema`, `memory`, `disk`, `mode`, a tool's `scope`, `frontend` and `api`; a tool's MCP server must name itself), the `diverge run images read` command (the one way to an image's `DIVERGE.md`), and where agent and tool images are published — the registry (https://diverge.network/registry, its images pulled from `registry.diverge.network`), fetching an image's latest digest from it, finding what `arguments` an image takes and the credential among them, what every agent image shares (its mode, runs of its own, the tools its program declares) and the `diverge/python-agent` image with a minimal template body. Load it when you need an image digest for a template, when you look for an agent or tool image to use, when a deploy fails with the image unavailable or "the provider pulls from no registry the image's references name", when you need to know what `arguments` an image takes or which of them carries its credential, when you build or rebuild an image, or when you read an image's DIVERGE.md.
---

# Diverge images

An image is an OCI container image whose program speaks Diverge's inside-container contract: an agent
loop (it takes messages and answers them) or a tool (an MCP server). Diverge never names an image by
tag. A template names it by **manifest digest**, plus a list of **references** that say where the bytes
may be fetched. The civilization keeps no record of images; it reaches one through a provider or a remote civilization
that can supply it.

This skill covers: the image reference, where a provider finds an image, building one and
having a provider run it, `/.diverge/DIVERGE.md`, the `images read` command, and where agent and tool images are
published and how to learn what one takes. Templates, agents and tools themselves are in `diverge-agents` and `diverge-tools`.

## The image reference

Every place that names an image (an agent template, a tool template, an agent image's dependency entry,
`images read`, `images push`) uses the same object:

```json
{
  "digest": "sha256:9f2c…",
  "references": [
    { "registry": "registry.diverge.network", "name": "diverge/python-agent" }
  ]
}
```

- `digest` — the manifest digest, `<algorithm>:<hex>`. **The digest is the image.** A provider runs
  the bytes the digest names and nothing else; the runtime hashes what it pulls.
- `references` — zero or more places the bytes may be fetched. `registry` is a bare host
  (`docker.io`, `ghcr.io`, `registry.example.com:5000`; no scheme, no path). `name` is the repository
  path there (`library/nginx`, `myorg/myimage`; no host, no tag). The image is
  `<registry>/<name>@<digest>` at that registry. `name` must be a valid lowercase repository path;
  nothing is normalized.
- References locate and do not identify. Two images with one digest are one image whatever each
  lists, and a template's id hashes the image **without** its references.

### The rule that trips everyone: references must name a registry the provider lists

A run names no platform. The provider runs the platform of the image that it can run
(`capabilities.containers.platforms`), and refuses an image that has none of them.

Before the civilization asks a provider to run a container, it checks the provider's capabilities
(`images.registries`, visible inside a connected record's `status` in `diverge run providers list`,
under its `info`'s `capabilities`). A provider passes when
**some reference of the image names a registry that provider lists**. The default provider lists
`registry.diverge.network`, `docker.io`, `ghcr.io` and `quay.io`.

- An image with **no references** fails this test ("the image names no registry").
- An image whose references name only unlisted registries fails it ("the provider pulls from no
  registry the image's references name").
- When no connected provider passes, the civilization falls back to asking whether a provider's Store or a
  remote civilization holds the image. An image put there with `diverge run images push` is found
  this way.

So an image is named one of two ways: by its digest alone, when it is in the civilization's Store on
a provider; or by its digest plus a reference naming a listed registry that really
serves it. An image that exists only in a provider's local cache, built or loaded behind the provider's
back, is not an image the civilization can read: `images read` does not hold it, so it has no readable
`DIVERGE.md`, and an agent or tool cannot be created from it.

## Where a provider gets an image

For a run, the provider looks in this order and takes the first that has the digest:

1. **The caller's Store.** A digest the calling civilization owns in the provider's image Store (one pushed
   to that provider through the provider protocol). Answered as source `store`.
2. **The provider's podman cache, then a listed registry.** If podman already holds an image with
   that digest under a name that does **not** start with `127.0.0.1:`, it is run as it is with nothing
   pulled. Otherwise every reference that names a registry in the provider's configuration is asked
   at once (`<registry>/<name>@<digest>`, anonymously: the provider holds no registry credential) and the
   first that serves it is pulled. References naming unlisted registries are ignored. Answered as
   source `{"registry":{"reference":"…"}}`.
3. **The caller.** The provider asks the civilization whether it holds the image; the civilization may supply it
   from another provider's Store or a remote civilization over OCI channels, and must then pass a nonce
   proof. Answered as source `client`; a failed proof fails the run.
4. Otherwise the image cannot be supplied and the start fails.

A registry is preferred to the caller, and the caller's Store to both. The provider tells the civilization
which source answered; no CLI answer reports it, so read it off the order above.

## Building an image

Diverge builds no image. Build it with a tool of your own (docker or podman on your machine, a workflow on
GitHub), push it to a registry the provider lists, and name it by the digest the push gives:

```bash
docker buildx build --platform linux/amd64 --provenance=false \
  --file my-tool/Containerfile --tag registry.diverge.network/ronald/my-tool:dev \
  --push --metadata-file build.json .
jq -r '."containerimage.digest"' build.json          # sha256:…  the digest a template names
```

- **The platform is the one the provider runs**: `capabilities.containers.platforms` in
  `diverge run providers list`.
- **The registry must be one the provider lists, and the image public**: the provider pulls as nobody. The
  default provider lists `registry.diverge.network`, `docker.io`, `ghcr.io` and `quay.io`.
- **An image that is only on your machine cannot be run.** Neither can one put into the provider's container
  runtime behind its back: that runtime is the provider's own.
- A repository at `registry.diverge.network`, signing in to it, and releases for every platform are in
  `diverge-development`.

To keep the image on the provider itself, so that it runs with nothing pulled and without the registry, push
it on into the civilization's Store there: `diverge run images push`, below.

### Rules

- **The Store is the civilization's.** An image in it runs for this civilization on that provider with nothing
  pulled. Another civilization does not see it.
- **Rebuild images whenever the inside-container contract changes** (the SDK's
  `container_proxy::inside`, the container proxy, or the loop crate). An image built against an older
  contract deploys but misbehaves against the current proxy (refused enqueues, a channel that finishes
  with no answer). The container proxy itself is never part of an image; the provider mounts it in.
- **A rebuild is a new digest.** Templates name digests, so a rebuilt image needs a new template.
- **A tool's MCP server must name itself.** A tool whose server gives no `serverInfo.name` does not start
  (see "A tool's MCP server must name itself" below).

Then use the digest in a template (see `diverge-agents` / `diverge-tools`), with a reference to where it was
pushed. An image the civilization holds in a Store is found by its digest, and needs no `references`:

```json
{"type":"agent",
 "image":{"digest":"sha256:…","references":[{"registry":"registry.diverge.network","name":"ronald/my-agent"}]},
 "extra_memory":0,"extra_disk":0,
 "arguments":{}}
```

## Listing the civilization's Stores: `diverge run images list`

```bash
diverge run images list                                    # every image the grant reaches, then "listed"
diverge run images list '{"providers":[{"issuer":"…","subject":"ronald.provider"}]}'
diverge run images list '{"digests":["sha256:…"]}' --jq '.added'
diverge run images list --watch                            # stays open: added / changed / removed
```

- Body members, all optional: `providers`, `digests`, `created_from`, `created_to` (RFC 3339), `count`,
  `relay`.
- One image, once: `diverge run images get '{"provider":{"issuer":"…","subject":"…"},"digest":"sha256:…"}'`
  answers `{"found":{…}}` with the same members as a list line, `"not_found"` (no such provider on record,
  or no such digest in its Store), `"forbidden"`, or `{"error":…}` (the provider is not connected now, has
  no Store, or its listing failed). It needs the images grant's `get` action.
- Each line is `{"added":{"provider":…,"digest":…,"bytes":…,"created":…,
  "manifest_platforms":[…],"platforms":[…],"references"?:[…]}}`, then `"listed"`. With `--watch`,
  `{"changed":…}` (a platform added, a reference recorded) and `{"removed":…}`
  follow as they happen. Other answers: `"forbidden"`, `{"error":…}`.
- **`manifest_platforms`** is every platform the image is for; **`platforms`** is the ones the civilization
  holds on that provider. The two equal, the image is whole there. Fewer held, push the missing ones
  (below). `references` is where the image was published from that provider, absent until it is.
- What is listed is what the **civilization** owns on each provider: images put there with
  `images push` or made there by `images merge`. It is not the provider's pull cache, and not another civilization's Store.
- A provider that is not connected, that has no Store (its `images` are not enabled), or whose
  listing is not whole yet contributes nothing; it appears when it is.
- Grant: `list` over images, reaching the provider.

## Pushing an image into a Store: `diverge run images push`

```bash
diverge run images push '{
  "provider": {"issuer":"…","subject":"ronald.provider"},
  "platforms": ["linux/amd64","linux/arm64"],
  "image": {"digest":"sha256:…","references":[{"registry":"ghcr.io","name":"acme/worker"}]},
  "source": "civilization"
}'
# {"added":{"platforms":["linux/amd64","linux/arm64"],"bytes":123456789,"source":{"registry":{"reference":"ghcr.io/acme/worker@sha256:…"}}}}
# {"pushed":{"digest":"sha256:…","bytes":123456789,"source":{"registry":{"reference":"ghcr.io/acme/worker@sha256:…"}},"platforms":["linux/amd64","linux/arm64"]}}
```

Puts an image into the civilization's Store on a provider.

**`platforms` is required**: one or more, each `os/architecture`. Those platforms of the image are what
the provider takes.

- Every platform named must be one the image has (its `manifest_platforms`). If one is not, the push ends
  `"platform_not_found"` and nothing is added: it is all of them or none.
- A provider holds a platform it cannot run. Pushing `linux/arm64` to an amd64 provider is fine.
- Pushing a digest the civilization already owns there adds the platforms it lacked and answers `{"pushed":…}`.
  This is how an image held in part becomes whole.

Where it comes from, in order:

1. The civilization already owns the digest there with every platform named: `{"exists":{"digest":…}}`, nothing
   moves.
2. A reference names a registry that provider lists, and the registry serves the digest: the provider
   fetches it. `source` is `{"registry":{"reference":…}}`.
3. Otherwise the provider asks for the manifest, the blobs and a proof, and the request's **`source`**
   answers.

**`source` is required.** It is one of:

| `source` | The bytes come from |
|---|---|
| `"civilization"` | Wherever the civilization finds the image. It asks every connected provider and every remote civilization it has a record of, all at once, which platforms each can supply. |
| `"client"` | The client that sent the request, which must hold the bytes |

Neither needs a grant beyond `push`.

**With `"civilization"`, the platforms can come from different places.** One provider holding `linux/amd64` and a
remote civilization holding `linux/arm64` together satisfy a push of both:

- The civilization looks first and moves nothing until every platform named has a source. A platform nobody
  holds ends the push `"unavailable"` with nothing added.
- Then each source's platforms are pushed at the same time, each from its own source.
- Each group that lands prints one `{"added":{"platforms":[…],"bytes":N,"source":…}}` line as it lands.
  Platforms the provider already held print `{"added":{"platforms":[…],"source":"store"}}`, with no `bytes`.
- If one group fails, the last line is that failure, but every `added` line printed before it is true:
  those platforms are held. Push again naming only the rest.

**The CLI refuses `"source":"client"`** before dialing anything (`not supported from the command line`): the
`diverge` program holds no image bytes. A client that has the bytes pushes through the SDK (`images.push`
with a store that answers the asks). In the answer, `pushed.source` is the *provider's* word for where it
got the image, so a push the civilization sourced still reads `"client"` there: the civilization was the provider's
client.

A client that does not answer, a civilization that finds no source for a platform named, or a source that stops
part way ends the push `"unavailable"`.

Last line, one of: `{"pushed":…}` (with `platforms`, every one named), `{"exists":…}`, `"insufficient_capacity"` (the Store is full),
`"unavailable"`, `"proof_failed"`, `"malformed"` (not an image the provider takes),
`"platform_not_found"` (a platform named is not in the image), `"unsupported"` (the provider has no Store), `"forbidden"` (no `push` grant reaching the provider), `"not_found"` (no such provider), `{"error":…}`. Before it, one
`{"blob":{"digest":…,"bytes":…}}` per blob the provider pulled from its caller, and one `{"added":…}` per
group of platforms that landed.
A push cannot be cancelled.

## Deleting an image, or some of its platforms: `diverge run images delete`

```bash
# the whole image
diverge run images delete '{"provider":{"issuer":"…","subject":"ronald.provider"},"digest":"sha256:…"}'
# "deleted"

# only some platforms; the rest stay, under the same digest
diverge run images delete '{"provider":{…},"digest":"sha256:…","platforms":["linux/arm64"]}'
# "deleted"
```

Takes an image out of the civilization's Store on a provider. It cannot be undone; push the image again to
have it back.

- **No `platforms`, the whole image goes.** With `platforms`, only those go.
- **The digest does not change** when some platforms stay. `images list` then shows `platforms` shorter
  than `manifest_platforms`, exactly as after a push of only some platforms.
- **All or nothing.** If one platform named is not held there, the answer is `"platform_not_held"` and
  nothing is deleted. Check `platforms` in `images list` first.
- **Naming every platform held deletes the image**, the same as naming none.
- **Nothing shared is lost.** A layer another platform, another image or another owner still uses stays on
  the provider. Only what nothing else uses is freed.
- **In use.** If a container is running the image, the whole image and the platform that provider runs
  cannot be deleted: `"in_use"`, nothing changed. Stop the container and ask again. A platform the provider
  does not run can still be deleted.
- Only the civilization's own image is deleted. Another civilization's image of the same digest on that provider is
  untouched.
- A template that names a deleted digest is not told. At its next run the image is found again from
  another source, or the run fails there.

One line, one of: `"deleted"`, `"in_use"`, `"platform_not_held"`, `"not_found"` (no such provider, or
the civilization owns no image of that digest there), `"unsupported"` (the provider has no Store),
`"forbidden"`, `{"error":…}` (the provider is not connected, among others).

Grant: `delete` over images, reaching the provider.

## Joining images into one: `diverge run images merge`

Two images built for two platforms are two different images, each with its own digest. A push cannot join
them: a push names one digest. `images merge` makes one new multi-platform image out of several, in the
civilization's Store on a provider, without sending it anywhere.

```bash
# An amd64 image built on one provider and an arm64 image built on another, joined on the first.
diverge run images merge '{
  "provider": {"issuer": "https://identity.diverge.network", "subject": "ronald.provider"},
  "images": [
    {"digest": "sha256:aaaa…"},
    {"digest": "sha256:bbbb…", "platforms": ["linux/arm64"]}
  ]
}' > merge.log
# {"blob":{"digest":"sha256:…","bytes":…}}          one line per blob pulled onto the provider
# {"added":{"platforms":["linux/arm64"]}}             one line per group of platforms that landed
# {"merged":{"digest":"sha256:cccc…","created":true,"bytes":…}}
```

- **`provider`** (required): where the merged image is made and kept.
- **`images`** (required, one or more): each a `digest`, and optionally the `platforms` taken of it. With
  `platforms` left out, every platform that image has is taken.
- **Where the images come from is not yours to say.** Whatever the provider's Store lacks is fetched from
  wherever the civilization finds it: every provider it is connected to, and every remote civilization it has a record
  of. An image already in that provider's Store is not fetched.
- **The last line is the result.**
  - `{"merged":{"digest":…,"created":…}}`: the image is in the Store; the digest is what a template names.
    `"created":false` means the civilization already owned that exact image there.
    The same images merged on any provider give the same digest.
  - `"unavailable"`: an image named, or a platform taken of it, was found on no source. Check the digest,
    that the provider holding it is connected or the civilization holding it answers at its record's address,
    and that it holds that platform
    (`diverge run images list`).
  - `"platform_repeated"`: two entries take the same platform. One image holds a platform once: name
    `platforms` on the entries so they do not overlap.
  - `"platform_not_found"`: a platform named is not one that image has.
  - `"insufficient_capacity"`: the provider's Store is full. `"unsupported"`: it keeps no Store.
  - `"forbidden"`: no `merge` grant over images reaching that provider
    (`{"images":{"actions":["merge"],"within":"any"}}`). `"not_found"`: no such provider.
  - `"proof_failed"`, `"malformed"`, `{"error":…}`: a source did not prove it holds what it sent; bytes
    that are not an image; anything else.
- What was fetched before a failure stays in the Store.
- **One image with all its platforms** has nothing to join: it is brought in and reported as `merged` with
  its own digest. That is the same as a push.
- A merge cannot be cancelled.

## Publishing to a registry: `diverge run images publish`

```bash
# one image, as it is, with two tags
diverge run images publish '{
  "images": [{"digest": "sha256:…"}],
  "reference": {"registry": "ghcr.io", "name": "acme/worker"},
  "tags": ["1.4", "latest"],
  "credential": {"username": "…", "password": "…"}
}'

# two single-platform images, published as one multi-platform image
diverge run images publish '{
  "images": [
    {"digest": "sha256:aaa…", "platforms": ["linux/amd64"]},
    {"digest": "sha256:bbb…", "platforms": ["linux/arm64"]}
  ],
  "reference": {"registry": "ghcr.io", "name": "acme/worker"},
  "tags": ["1.4"],
  "credential": {"username": "…", "password": "…"}
}'
```

Sends one or more images to a registry as one image. The images do not have to be on any one provider,
or on any provider you name: the civilization gathers them.

| member | required | what it is |
|---|---|---|
| `images` | yes, one or more | each `{"digest":…}`, with optional `platforms`. Absent `platforms` means every platform that image's manifest names |
| `reference` | yes | `{"registry":…,"name":…}`: the registry host and the repository path. No tag here |
| `tags` | no | tags to put on it. None, and it is published by digest alone |
| `credential` | no | `{"username":…,"password":…}`; the password is whatever the registry takes: a password, a token. Absent, the registry is asked as nobody |
| `provider` | no | the provider to do it on. Absent, the civilization picks |

What the civilization does, in order:

1. **Works out the platforms.** A part with no `platforms` takes all its image has. A platform named by
   two parts ends the request `"platform_repeated"` before anything moves.
2. **Picks a provider** (unless you named one): connected, with a Store, that lists the target registry,
   and reached by your `publish` grant. Among those, the one already holding the most of what is needed.
3. **Brings in what that provider lacks**, from any provider or remote civilization that has it, every part at
   the same time. This is the same as `images push` with `"source":"civilization"`.
4. **Merges**, unless the request is exactly one image taking all its platforms. A merge makes a new
   image with a new digest; the same parts give the same digest every time.
5. **Publishes** it with the tags and the credential.

Lines printed, as they happen:

| line | meaning |
|---|---|
| `{"blob":{"digest":…,"bytes":N}}` | a blob pulled onto the provider |
| `{"added":{"platforms":[…],…}}` | a group of platforms landed on the provider |
| `{"merged":{"digest":…,"created":true,"bytes":N}}` | the parts are one image; `created` false means that merge was there already |
| `{"uploaded":{"digest":…,"bytes":N}}` | a blob the registry took |

Last line when it works:

```json
{"published":{"provider":{"issuer":"…","subject":"…"},"digest":"sha256:…","created":true,"reference":{"registry":"ghcr.io","name":"acme/worker"},"tags":["1.4"]}}
```

- **`provider`** is where it was done, and where the image now is in the civilization's Store.
- **`digest`** is what the registry holds: the image's own digest when one whole image was published,
  the merged digest otherwise. Use this digest in templates.
- **`created`** says whether this request made that image on the provider (`true`) or it was already in
  the civilization's Store there (`false`).

Other last lines: `"forbidden"`, `"not_found"` (the provider named is unknown), `"no_provider"` (nobody
reachable can do it), `"registry_unlisted"` and `"unsupported"` (the provider named does not use that
registry, or has no Store), `"unavailable"` (a platform has no source), `"platform_repeated"`,
`"platform_not_found"`, `"insufficient_capacity"`, `"proof_failed"`, `"malformed"` (also a bad repository
path or tag), `"unauthorized"` (the registry refused the credential), `"denied"` (the credential may not
write there), `{"error":…}`.

Things to know:

- **What was brought in stays** in the civilization's Store on that provider, after a success and after a
  failure. Remove it with `images delete` if you do not want it.
- **A failure part way does not undo** the `added` and `merged` lines before it. Running the same request
  again picks up from there: what is already held is not moved again.
- **The credential is not kept.** It is passed to the provider for that one publish. The civilization's record
  of the request has the password replaced.
- A publish cannot be cancelled.

Grant: `publish` over images, reaching the provider it is done on.

## `/.diverge/DIVERGE.md`: the image's own word on what it takes

Every image ships one file in the folder `.diverge` at the root of its filesystem, `/.diverge/DIVERGE.md`.
In a source tree the same folder sits beside the Containerfile (`.diverge/DIVERGE.md`), and the
Containerfile copies the folder whole: `COPY .diverge /.diverge`. It is how a caller learns
what `arguments` an image accepts, what kind of image it is, and what a container of it needs,
without knowing the image.

```text
---
{
  "type": "tool",
  "name": "my-tool",
  "description": "What the tool is, in one line.",
  "schema": { "type": "object", "additionalProperties": false, "description": "…" },
  "memory": 268435456,
  "disk": 268435456,
  "mode": "eager",
  "scope": "instance",
  "frontend": true
}
---
# My tool

Prose: what the image runs, its tools, the credentials its arguments carry, how to run it.
```

Another tool's frontmatter, and an agent's:

```json
{
  "type": "tool",
  "name": "my-notebook",
  "description": "A notebook of notes that outlasts an agent's conversation.",
  "schema": { "type": "object", "additionalProperties": false },
  "memory": 268435456,
  "disk": 268435456,
  "mode": "lazy",
  "scope": "instance"
}
```

```json
{
  "type": "agent",
  "name": "my-agent",
  "description": "An agent that runs a chat-completions loop against a model.",
  "schema": { "type": "object" },
  "memory": 536870912,
  "disk": 1073741824,
  "chat": { "prompt_modalities": { "image": true, "audio": true, "file": true } },
  "mode": "lazy"
}
```

An image is exactly one of two kinds:

- `"type": "agent"`: an agent. An agent template names it. `mode` applies to it as to a tool: `lazy`
  agents run while something holds them, `eager` agents are kept running for as long as they exist.
- `"type": "tool"`: a tool. A tool template names it. An agent comes to have a tool of the image two
  ways, and the image does not say which: the agent's own image declares a tool template of it, or the
  agent's record lists one (`agents attach`, in `diverge-tools`). It is the same tool template and the same
  kind of tool either way, and `mode` and `scope` apply both ways.

The parse rules, in the order they are checked:

1. The first line is exactly `---` (a line ends at `\n`; a trailing space or a carriage return makes
   it not a fence). Otherwise there is no frontmatter.
2. The frontmatter is every line up to the next line that is exactly `---`. No such line is an
   unterminated frontmatter.
3. The frontmatter is **one JSON object**.
4. It has **`type`, required: `"agent"` or `"tool"`**. Missing, or
   anything else, is an error. The type decides which members are allowed.
5. Both types: `name` (string, required: see rule 6), `description` (string, required: one line, 1 to 132
   characters, no line break or other control character, no space at either end), `schema` (required),
   `memory` and `disk` (each required: a whole number of bytes), and `mode` (required: `"lazy"` or
   `"eager"`; there is no default, for an agent as for a tool).
   An agent's also: `chat` and `structured_decisions` (each
   `false` or an object, never `true`; optional, `false` when absent). A tool's also: `scope`
   (required: `"instance"` or `"template"`; there is no default), and `frontend` and `api` (each a
   boolean, optional, `false` when absent). **A tool's must not have `chat`
   or `structured_decisions` at all, not even as `false`.** **An agent's must not have `frontend` or `api`
   at all, not even as `false`**, nor `scope`. A missing member, **any member that is not
   one of its type's** (`secrets` among them: no document has one), or a wrong type is an error.
6. **`name` is what a repository may be named, but that it may have capitals**: 1 to 128 bytes,
   letters `a` to `z` and `A` to `Z` and digits `0` to `9` in runs joined by a separator, where a
   separator is `.`, `_`, `__` or one or more `-`. It starts and ends with a letter or a digit. No
   space, nothing else: `my-agent`, `My-Agent`, `my_agent.v2` and `tool2` are names; `my agent`,
   `-agent`, `agent-`, `a..b` and `a___b` are not. Case is kept: `Agent` and `agent` are two names. A
   registry's repository name follows the same rule with no capital, so an image's name in lowercase
   can always be its repository's.
7. `schema` must be a JSON object: it is the **JSON Schema of the image's `arguments`**, not of the
   whole template.
8. **An agent's must have at least one of `chat` and `structured_decisions` as an object.** Both
   `false`, both absent, or one `false` and one absent, is an error.
9. The body is everything after the closing fence, verbatim.

Written out, the members are in this order. A tool's: `type`, `name`, `description`, `schema`, `memory`,
`disk`, `mode`, `scope`, `frontend`, `api`. An agent's: `type`, `name`, `description`, `schema`, `memory`,
`disk`, `chat`, `structured_decisions`, `mode`. The order a file is written in does not matter to the
parse.

There is no `icons` member: an `icons` in the frontmatter is an unknown member, and an error.

An image whose document breaks a rule has no document as far as a provider is concerned: `--info`
answers `{"error":…}`, and the civilization refuses to create an agent or a tool from it. The civilization also
refuses an agent made from a tool's image, and a tool made from an agent's image.

**Size limit: 1048576 bytes (2^20) per file.** It applies to `DIVERGE.md` and to each icon, each by
itself, measured as the file's length in the image. A provider reads none of a larger file and answers
that it is too large: `"too_large"` for an icon, and for the document, through `--info`, `{"error":…}`.

What each member means:

- `type` — `agent` or `tool`: what the image's program is. It comes back in the parsed document, so a
  caller can tell the two apart without knowing the image.
- `name` — what the image calls itself. Nothing makes it unique.
- `description` — what the image is, in one line. It is the only description an image has: it travels
  inside the image to every provider and registry, and nothing outside the image can set or change it.
  To change it, change the file and build a new image. The body beneath the frontmatter is the long
  account of the same image.
- `schema` — what the template's `arguments` value may be. The civilization and the provider carry
  `arguments` to the program unread; the program validates them at its registration, so arguments
  that break the schema surface as a start error in the agent's or tool's log, not at
  `templates create`.
- `memory`, `disk` — whole numbers of bytes: what a container of the image needs. A template
  does not repeat them. It states `extra_memory` and `extra_disk`, what the
  container gets beyond them, and the container's limit is the sum.
- `mode` — both types, required. No template and no declaration says another.
  - A tool's: `lazy`: every tool made from the image runs while anything holds it. `eager`: it is held as
    well by any agent that has it, running or not (see `diverge-tools` for the list of holds).
  - An agent's: `lazy`: the agent's container runs while something holds it (a message, an
    `agents connect`, a file operation, a command or terminal, a run its own program asked for) and is
    stopped once the civilization's idle time passes with nothing holding it. `eager`: the container is kept running for as long as the agent exists:
    started when the agent is made, started again whenever it ends, and started at every start of the
    civilization. The idle time never stops it. Being kept running is not being active: the agent is active
    only while a run is in progress, so an eager agent that is to work on its own asks for a run of its
    own (`POST /autonomous`, below).
- `scope` — a tool's image only, and required. Whose a tool made from the image is, and so how far it is
  shared: `instance` (one per agent, owned by that agent) or `template` (one for every agent that has the
  template, nobody's in particular). No template and no declaration says another, and it applies to every
  tool of the image, however an agent came to have it. It does not decide
  what the tool's databases are (see `postgres` in `diverge-storage`), except that a `template` tool has
  no `instance` database.
- `frontend` — a tool's image only. `true` when the program serves a web UI beneath `/frontend` (see the
  `frontend` commands in `diverge-tools`). To look like the rest of Diverge in the person's
  theme, the page links `<link rel="stylesheet" href="/diverge/theme.css">` and
  `<script src="/diverge/theme.js"></script>` after its own styles, and names every colour, size,
  space and edge by the theme's roles (`--bg`, `--surface`, `--line`, `--line-strong`, `--text`,
  `--text-3`, `--accent`, `--on-accent`, `--ok`, `--bad`, `--font-ui`, `--text-sm`, `--control`,
  `--radius-md`… as in `diverge-theme/theme.css`). The viewer answers both on the frontend's own
  address, outside `/frontend`, and keeps the page's `data-theme` the person's. Elsewhere both are
  missing, so a page keeps fallback values of its own. Not taking them is allowed: the page is its
  maker's.
- `api` — a tool's image only. `true` when the program answers plain HTTP beneath `/api`, for a caller
  that already knows its protocol: an agent or another tool over its civilization connection, or a person with
  the CLI (see the `api` commands in `diverge-tools`). A frontend is pages for a person; an API is
  whatever HTTP the program speaks. A program may have both, either or neither. Nothing outside `/frontend`
  and `/api` is reachable from outside the container.
- **Who is calling.** Every frontend request and every API request reaches the program with the header
  `diverge.network`, set by the civilization in place of any the caller sent: JSON saying whether the caller is
  a `client` (an account), an `agent`, a `tool`, or `public` (a request through a public URL the tool is
  exposed at, which no grant was checked for). The four forms are in `diverge-tools`. The program
  decides whom it serves, and should refuse `public` unless it means to publish.
- **Icons are files, not members.** An image ships up to three, each optional, each by a fixed name in the
  same `.diverge` folder: `icon.svg` (an SVG), `icon-512.png` (a PNG of exactly 512×512), `icon-64.png`
  (a PNG of exactly 64×64). The file being there is the whole declaration. A provider answers each on
  its own channel of an `images::read` scope (`icon_svg`, `icon_512`, `icon_64`), and so does the civilization,
  which keeps each icon it has read by digest as it keeps the document.
  `diverge run images read '<body>' --icon svg|512|64 --out <path>` writes one to a file and prints
  `{"path":…,"bytes":N}`, or `"missing"`, `"too_large"` or `{"error":…}`.
- **An icon is checked before it is answered.** A PNG must decode and be exactly its name's size. An
  SVG must be UTF-8, well-formed XML with no `<!DOCTYPE`, with `svg` in the SVG namespace as its
  outermost element, no `script` element, and no attribute whose name begins with `on`. A file that
  fails is answered `{"error":{"kind":"icon",…}}`, never its bytes.
- `chat` — an agent's image only. `false`, or `{"prompt_modalities": {"image": …, "audio": …, "file": …}}`:
  what a message to the agent may carry beside text, all three booleans required. Text is always
  taken and is not listed. `file` is an embedded resource that is neither an image nor audio.
- `structured_decisions` — an agent's image only. `false`, or
  `{"prompt_modalities": {…}, "instruction_modalities": {…}, "choice_modalities": {…}}`, each the same
  three booleans: what the decision's `content`, its questions' `instructions`, and its choices (option
  descriptions and score levels) may carry beside text.
- An agent's image declares at least one of the two as an object, or its document is invalid; a
  tool's image must not state either.
- **The document is required.** `agents create`, an agent image's declaration of a tool, and an
  `agents attach` each read the image's document and refuse an image that ships none,
  that nobody in reach holds, or whose document does not parse. An agent is also refused when its
  image's document is a tool's, and a tool when its image's document is an agent's. A template is not
  checked: `templates create` takes any image.
- **Both are enforced** on `agents message`: `chat` for a request of type `chat`, and
  `structured_decisions` for one of type `structured_decisions` (see `diverge-agents`). A request for a mode the image says
  `false` to is refused by the civilization and never reaches the container.
- **A program is told who it is.** Its `POST /register` body carries its `arguments`, its `template` (the
  id), its `image`, its `kind` (`"agent"` or `"tool"`), and which record of that template it is:
  `"index": N` for an agent, `"owner": "template"` or `"owner": {"agent":{"template":…,"index":…}}` for a
  tool. A tool has no index. The template and that member are the record's own name in anything the
  program asks of the civilization, so an agent can name the tools it owns:
  `{"template":"<tool template id>","owner":{"agent":{"template":"<its template>","index":<its index>}}}`.
- **A tool's MCP server must name itself.** As soon as a tool's program has answered its registration,
  the container's proxy asks the program's MCP server its name: one `initialize`, with no caller, read for
  `serverInfo.name`. That name, folded (lowercased, every character outside `[a-z0-9]` made `-`, runs of
  `-` made one, none leading or trailing), is the prefix agents see the tool's MCP tools under
  (`<prefix>_<tool>`). So:
  - the server must already be serving `/mcp` when the program answers `POST /register`;
  - it must answer `initialize` with a `serverInfo` whose `name` has at least one letter or digit;
  - there is no fallback: a server that does not answer, gives no `serverInfo`, or gives a name that folds
    to nothing fails the tool's start, and nothing is retried;
  - the name is read once per container; pick it deliberately, because agents' prompts rely on it. Two
    tools an agent has whose names fold alike get `name`, `name-2`, `name-3`.
- **What a program is handed.** Its `POST /run` body is tagged: `{"type":"chat","messages":[…]}`,
  `{"type":"structured_decisions","key":…,"content":[…],"questions":[…]}`, or `{"type":"autonomous"}`
  (nothing given: a run the program asked for itself, below). Its `POST /enqueue` body is tagged the same
  way, `{"type":"chat","messages":[…]}` or one `{"type":"structured_decisions",…}`, and the proxy only ever
  sends a run its own kind: chat to a chat or autonomous run, decisions to a run a decision started. The
  other kind waits for the run to end. A program that declares structured decisions echoes each decision
  it takes as one `user_structured_decisions` chunk, and answers it in one `structured_decisions_response`
  chunk whose `key` is the decision's key: that key is the only thing tying an answer to its decision, and
  an answer without it is logged as answering nothing. It may answer several decisions at once, in any
  order; one that answers one at a time simply holds the `/enqueue` of the next decision (answers it late)
  until it is free, and the proxy sends nothing else meanwhile. If the run ends first, the proxy drops
  that held call itself and starts the next run on the decision; an answer sent after the run ended is
  ignored. The run ends when the program's last look
  finds nothing queued, as a chat run does. Its answers are probabilities only — `{"noul":n}`,
  `{"probabilities":{"<option value>":n,…}}` for a choice, `{"probabilities":[n,…]}` for a score, one per
  level in order. It names no `choice` and states no `score`: a `score` member makes the chunk malformed,
  and the civilization computes both for the log.
- **A run of its own: `POST /autonomous`.** An agent's program asks the proxy for a run with nothing
  given by `POST http://127.0.0.1:80/autonomous`, no body (the Rust SDK's `Client::autonomous()`). The
  proxy answers `204` and posts the program's `/run` with `{"type":"autonomous"}`: at once if no run is in
  progress, otherwise right after the current one ends. Several asks during one run make one more run,
  not one each. A structured decision waiting at the same time goes first. The agent is `active` before
  the run's first chunk and `inactive` after its last, as for every run. A tool container's proxy answers
  `404`. The run carries no message, so there is nothing to echo: the program works from its own state
  and ends the stream when it is done.
- **Echo what you take.** A program says a request back as it takes it up: a chat message as its user
  parts, a decision as its `user_structured_decisions` chunk, each under the `key` it was handed (and a
  decision's answer carries that key again). The echo
  is how the civilization logs the request with its sender, and how a sender watching (`"watch":true`) finds its
  request in the log. A request accepted and never echoed is answered `"dropped"` to a watcher.
  A user part's `key` is optional: leave it out for a part that is of no message this run was handed, such
  as one that went into an earlier run. Such a part, and one under a key this run was not handed, is logged
  with no sender and no key.
- The body states, in prose, the tools the image serves and which of its arguments carry a credential.
  Read it before writing a template.

## `diverge run images read`: can the civilization supply an image, and one ask of it

When: you have a digest and need the image's `DIVERGE.md` (its type, its argument schema, the memory and disk it needs, its mode, a tool's scope),
or you need to know whether any source the civilization reaches can supply the image at all. It is the one way
to an image's document. Its manifests, blobs and possession proof are on the same command and are rarely
needed by hand: they are how providers move images between each other.

```bash
# the document: the argument schema, or the prose
diverge run images read --info '{"image":{"digest":"sha256:…"}}'
diverge run images read --info --jq '.info? // empty | .schema' '{"image":{…}}'
diverge run images read --info --jq '.info? // empty | .body'   '{"image":{…}}'

# only the question: can it be supplied?
diverge run images read '{"image":{"digest":"sha256:…","references":[{"registry":"docker.io","name":"library/alpine"}]}}'

# which of these platforms can be supplied, and is the set whole?
diverge run images read '{"image":{"digest":"sha256:…"},"platforms":["linux/amd64","linux/arm64"]}'
# {"held":{"platforms":["linux/amd64"]}}
# {"held":{"platforms":["linux/arm64"]}}
# "settled"

# the image's parts
diverge run images read --manifest sha256:… '{"image":{…}}'
diverge run images read --blob sha256:… --out layer.bin '{"image":{…}}'
diverge run images read --prove-nonce <64 hex chars> [--platform sha256:…] '{"image":{…}}'
```

Body: `image` (required), `platforms` (optional: the platforms wanted, each `os/architecture`), `ignore` (optional list of `{issuer, subject}` identities of remote civilizations
not to ask), `relay` (optional). The body is required here; there is no `{}` default that makes sense.
Run `diverge run images read request-schema` for the exact shape. Flags, at most one ask per invocation:

| flag | does |
|---|---|
| `--info` | prints the image's `DIVERGE.md`, parsed |
| `--manifest <DIGEST>` | prints the manifest under that digest the image reaches, with its media type |
| `--blob <DIGEST>` with `--out <PATH>` | writes that blob to the file (truncated first); `--blob` and `--out` require each other |
| `--prove-nonce <HEX>` | prints the proof over the image under that 64-hex-character nonce |
| `--platform <DIGEST>` | only with `--prove-nonce`: which manifest of an image index is meant |

Lines printed: first the civilization's answer; after a `{"held":…}`, any further `{"held":…}` lines and then
`"settled"`; then (only when an ask was given) the ask's answer. So `--info` prints `{"held":…}`,
`"settled"` and the document; the `--jq` filters above skip all but the last.

**Reading the `held` lines:**

- Each `{"held":{"platforms":[…]}}` is what one source added: platforms you asked for that no earlier line
  carried. No platform appears twice, and none you did not ask for.
- `"settled"` means the civilization has stopped looking. Add up the `held` lines: if every platform you named is
  there, the image can be supplied whole; if some are missing, nobody the civilization reaches holds them.
- The civilization stops the moment every platform is found, without waiting for slower sources.
- With no `platforms` in the body, any platform will do: one `{"held":…}` listing everything the first
  source holds, then `"settled"`.

| line | meaning |
|---|---|
| `{"held":{"platforms":[…]}}` | a source can supply these platforms; the scope is served through every source found |
| `"settled"` | the civilization looks no further; no `held` line follows |
| `"not_found"` | no source the civilization asked holds any platform wanted |
| `"forbidden"` | the account holds neither `read` over any provider nor `relay` over any remote civilization record |
| `{"error":…}` | a failure; after a `held`, the source could not read the document, or it is not one |
| `{"info":{"type":"agent","name":…,"description":"…","schema":{…},"memory":N,"disk":N,"chat":{…},"mode":"lazy","body":"…"}}` | the document, parsed (`type` is `agent` or `tool`; `mode` in both; `scope` in a tool's; `frontend` and `api` only in a tool's, `chat` and `structured_decisions` only in an agent's, each absent when false) |
| `"missing"` | the image ships no `/.diverge/DIVERGE.md` |
| `{"media_type":"…","body":"…"}` | the manifest asked for |
| `{"path":"…","bytes":N}` | the blob asked for, written |
| `{"proof":"<64 hex>"}` | the proof asked for |
| `"not_held"` | no source answered the ask: a digest the image does not reach, or a proof none would give |

Rules:

- **The civilization holds no image itself.** It opens the question on every connected provider that keeps a
  Store or lists a registry, and on every remote civilization it records, all at once. Each source that adds a
  platform wanted is kept; the rest are cancelled as soon as every platform is found.
- **A provider holds an image by the rules it deploys one by**: the image is in the asking civilization's
  Store there, or a registry the provider lists serves it under one of the image's references. An image
  that is only in a provider's cache is not held, and has no readable document.
- **Only sources the caller's grants reach are asked**: a provider where a `providers` grant holds `read`
  over it, a remote civilization where a `civilizations` grant holds `relay` over its record. See `diverge-access`.
  A remote civilization is asked as the account this civilization holds there, which needs its own grants on that
  civilization too. It is asked over one of the connections this civilization keeps to it; a remote civilization that is
  not reached supplies nothing.
- **The document is recorded.** Once the civilization has read a document for a digest it keeps it (a digest
  never changes what it ships) and answers `--info` from its record, asking the source nothing. Only a
  document is recorded: a `"missing"` and an `{"error":…}` are asked again. The image must still be
  held somewhere for the scope to open.
- **No container is asked.** A document is read out of the image, never from a running container of it.
- **`agents create`, a declared tool's deployment and an `agents attach` read the document
  themselves**, from the record or from any source the civilization reaches, whatever the caller's grants,
  and refuse an image with none. The first create of a new image can take as long as a provider needs
  to pull it.
- A remote civilization in `ignore`, or the civilization itself, is never asked, so rings of civilizations end. Leave
  `ignore` out.
- The CLI cancels the scope after the one ask; each invocation is a fresh question.

Grant: `read` over providers and `relay` over civilizations, for example
`{"providers":{"actions":["read"],"within":"any"}}`. There is no grant over images for it, and no `read`
over civilizations: `relay` is the one grant to use a remote civilization.

## Agent and tool images at the registry

Agents and tools for Diverge are published as images at the [registry](https://diverge.network/registry):
its [agents](https://diverge.network/registry/agents) and its [tools](https://diverge.network/registry/tools).
Each image's page states what the image does and how it is put into use. The images are served from
`registry.diverge.network`, which every provider pulls from by default, each under `<namespace>/<image>`
(`diverge/python-agent`, `diverge/messenger`, `ronald/openrouter-unofficial-agent`).

This repository holds no image to use. `diverge-agents` and `diverge-tools` are deprecated: no longer built
with the workspace and no longer maintained. Their successors are at the registry.

To use an image from the registry:

1. **Find it** on the registry's pages. Name only an image listed there.
2. **Get its latest digest.** A template names a digest, never a tag:

   ```bash
   curl -s https://registry.diverge.network/namespaces/<namespace>/repositories/<image>/tags/latest
   # {"name":"latest","digest":"sha256:…","diverge_version":"…",…}
   ```

   `diverge_version` is the version of Diverge the image is built for. Never copy a digest from a page, a
   skill or an old template: fetch it again.
3. **Read what it takes** in its `DIVERGE.md`: the schema of its `arguments`, and the prose that says which
   tools it serves, which argument carries a credential, and how it is set up.

   ```bash
   diverge run images read --info --jq '.info? // empty | .schema' \
     '{"image":{"digest":"<digest>","references":[{"registry":"registry.diverge.network","name":"<namespace>/<image>"}]}}'
   diverge run images read --info --jq '.info? // empty | .body' '{"image":{…}}'
   ```

4. **Name it in a template** by that digest, with that reference:
   `{"digest":"<digest>","references":[{"registry":"registry.diverge.network","name":"<namespace>/<image>"}]}`.

What every agent image shares (its mode, runs of its own, the tool templates its program declares) and
`diverge/python-agent`, the agent with no model that these skills' examples use, with a minimal template body:
[references/agent-images.md](references/agent-images.md).

### Credentials

A credential an image takes as an argument (an API key, a token, a login document) is a member of its
`arguments`, set in the template. An image may instead keep its credential elsewhere: the unofficial agents
at the registry take none as an argument and sign in from a keyring, a tool of their own image whose key is
set through its MCP tools (`ronald/openrouter-unofficial-agent` and `ronald/openrouter-unofficial-keyring`, for
one). The image's `DIVERGE.md` says which.

- Anyone who may see the template's arguments sees the credential. A template comes back without its
  `arguments` unless the request says `"arguments": true` and the account holds the `arguments` grant
  over it (`diverge-agents`, `diverge-tools`, `diverge-access`). Give that grant narrowly.
- The civilization's command log replaces a created template's `arguments` with `"[redacted]"`.
- The arguments are in the template's hash: a new credential is a new template and a new agent.
- Never echo or log a credential; build the body from a file rather than typing the value into a command.

### How dependencies work for an image (summary)

An agent's program declares tool templates when its container registers: a list the civilization deploys and
serves to the agent as MCP servers. Which tools they are is the image's own, written into its program or
taken from its arguments, as its `DIVERGE.md` says. Each is an ordinary tool template, the same one
`diverge run tools templates create` would make, with the same id. Each entry is
`{"image":{…},"extra_memory":N,"extra_disk":N,"arguments":{…}}`, optionally with `expose`, and its image must be a `tool` image. It states no `mode` and no `scope`: the tool image's own document does. A credential a
dependency needs is a member of its own `arguments`. Details and lifecycle are in `diverge-tools`; the entry shape is in
[references/agent-images.md](references/agent-images.md).

## Troubleshooting

| symptom | cause and fix |
|---|---|
| Start error "the provider pulls from no registry the image's references name" or "the image names no registry" | The image body has no `references` entry naming a registry the provider lists. Add one (`docker.io` for the default provider). |
| Start error saying the image is unavailable | The digest is not in the civilization's Store on that provider and no listed registry serves it. Push the image to a registry the provider lists, make it public, and name that registry in `references`. |
| The image deploys but its program misbehaves against the proxy | The image predates the current inside-container contract. Rebuild it from current source. |
| Start error naming an argument, or saying a credential is missing or empty | The template's `arguments` lack the credential member the image requires (see the image's `DIVERGE.md`). Make a new template that carries it (a new template id) and a new agent from it. |
| `images read` answers `"not_found"` for a local image | No connected provider has the image in the civilization's Store or serves it from a listed registry, and no remote civilization holds it. An image only on your machine, or only in a provider's cache, does not count. Push it to a registry the provider lists. |
| A rebuilt image has the same tag but templates still run the old one | Templates name digests. A rebuild is a new digest: make a new template with it. |

## Not verified

- `images list`, `images get` and `images push` are from the SDK, the civilization's handlers and the CLI; none
  has been run live. A push whose bytes a client supplies has no caller in this repository; a push fed
  from a provider or a civilization is the civilization's own piping, and has not been run either.
- Running a container from a Store image whose template names no `references` is from the civilization's
  code (it asks who holds the digest when no registry matches), not run live.

## When this task is done

Load the `diverge` skill again before starting the next Diverge task: it is the index, and it says which
skill the next task needs.
