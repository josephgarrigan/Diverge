# Agent images: mode, declared tools, and python-agent

Reference for what every agent image shares (its mode, runs of its own, the tool templates its program
declares) and for `diverge/python-agent`, the agent with no model that the examples in these skills use:
what it is, its `arguments`, and a minimal working **agent template body** for
`diverge run agents templates create`. Every other agent image is at the registry's
[agents](https://diverge.network/registry/agents) page, and its own page and `DIVERGE.md` say what it takes.

Conventions used below:

- `<digest>` is the image's manifest digest. For an image at the registry, fetch the latest:
  `curl -s https://registry.diverge.network/namespaces/<namespace>/repositories/<image>/tags/latest`
  answers `{"digest":…,"diverge_version":…}`. For an image of your own, it is
  the digest its push gave.
- Every body carries a `references` entry naming a registry the provider lists:
  `registry.diverge.network` for an image from the registry, which every provider lists by default.
- `extra_memory` and `extra_disk` are **bytes** and are required on every template: what the container
  gets beyond the `memory` and `disk` its image's `DIVERGE.md` states. The container's limit is the sum.
  `0` gives the container what the image states and no more.
- A credential an image takes as an argument is a member of `arguments`. Whoever may see the template's arguments sees it, so read a
  template with `"arguments": false` unless you need them, and never echo the value.
- The authoritative schema of an image's arguments is its `DIVERGE.md` frontmatter:
  `diverge run images read --info --jq '.info? // empty | .schema' '{"image":{…}}'`.

## Mode, and runs of the program's own

An agent image's `DIVERGE.md` states its `mode`, as a tool's does, and no template says another. Read
it with `diverge run images read --info --jq '.info? // empty | .mode' '{"image":{…}}'`.

- `"lazy"`: the agent's container runs while something holds it (a message, an `agents connect`, a
  file operation, a command or terminal, a run its own program asked for) and stops once the civilization's
  idle time passes with nothing holding it.
- `"eager"`: the container is kept running for as long as the agent exists: started when the agent is
  made, started again whenever it ends, and started at every start of the civilization. The idle time never
  stops it. Being up is not being active: the agent is active only while a run is in progress.

A program that is to work with nothing handed to it, an eager agent's above all, asks the proxy for a
run of its own:

- **The ask.** `POST http://127.0.0.1:80/autonomous` from inside the container, no body. In the Rust
  SDK it is `diverge_sdk::container_proxy::inside::Client::autonomous()`. The proxy answers `204`; a
  tool container's proxy answers `404`.
- **The run.** The proxy posts the program's `/run` with exactly `{"type":"autonomous"}`: at once if no
  run is in progress, otherwise right after the current one ends. Several asks during one run make one
  more run, not one each. A structured decision waiting at the same time goes first.
- **What it is.** A loop on nothing the program was given: no message, so no user part to echo. The
  program works from its own state, says what it does as any run does, and ends the stream when done.
  The agent is `active` before the run's first chunk and `inactive` after its last, as for every run.
- **What joins it.** Chat messages arriving during it are enqueued onto it, as onto a chat run. A
  structured decision waits for it to end.

## Declared tools: the `dependencies` an agent's program answers

An agent's program answers its registration with `dependencies`: the tool containers the agent depends
on. The civilization deploys each entry and serves it to the agent as an MCP server. Empty is none. Which tools
they are is the image's own, written into its program or taken from its arguments, as its `DIVERGE.md`
says.

One entry:

```json
{
  "image": { "digest": "sha256:…", "references": [{ "registry": "registry.diverge.network", "name": "diverge/notes" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}
```

| member | meaning |
|---|---|
| `image` | the tool's image, same shape as everywhere. It must be a `tool` image: an agent image here fails the registration |
| `extra_memory`, `extra_disk` | required, in bytes: what the tool container gets beyond the `memory` and `disk` its image's `DIVERGE.md` states. The container's limit is the sum; `0` is what the image needs and no more |
| `arguments` | handed to the tool's program verbatim; what it may be is the tool image's `DIVERGE.md` schema. A credential the tool needs is a member of them |
| `expose` | optional: public URLs for the tool's frontend or API. See `diverge-tools` |

An entry states no `mode` and no `scope`. The tool image's own `DIVERGE.md` states both, and no entry
says another: read them with `diverge run images read --info`.

`"mode":"lazy"` in the tool image's document — runs while anything holds it, and is undeployed the civilization's
idle time after the last hold lets go (the holds are listed in `diverge-tools`). With `"scope":"instance"` it is
deployed when the agent's container starts, or by the first thing that uses it. With `"scope":"template"`
it is one container for every agent that has it, deployed when an agent that has it starts or by the
first thing that uses it.

`"mode":"eager"` in the tool image's document — started when the first agent comes to have it, and held
as well while any agent has it, running or not. The document's `scope` says whose the tool is, and so how far its container is shared:

| `scope` | one tool per |
|---|---|
| `"instance"` | agent: the tool is that agent's own |
| `"template"` | tool template, full stop (every agent that has it, from any agent template); the tool is nobody's in particular |

Rules:

- An entry is a **tool template**: the same template `diverge run tools templates create` makes, with the
  same id. It has no name. Its id is the hash of the entry (image digest without references,
  `extra_memory`, `extra_disk`, arguments, exposures). Declaring the same entry twice in one list
  is refused. The same template under the same owner is the same tool.
- A declaration makes the template on the civilization if it has none, and the template stays there until it is
  deleted by hand (`tools templates delete`).
- **Changing an entry (an argument, a limit, the digest) makes it a different template, so a different
  tool.** The tool of the old entry is deleted when the agent no longer declares it, with its own
  `instance` data, unless the agent's record lists it.
- An agent can be given further tools without changing its image or its template: `agents attach`
  (`diverge-tools`). Those are not in `dependencies`.
- What a tool may ask of the civilization (its permissions) is **not** in the entry: the tool's
  own program declares it at its registration.
- An agent sees each tool's MCP tools as `<the tool server's own name>_<tool>`, not under the entry's id.
- Only agents have dependencies. A tool container's own list is ignored.

## python-agent ([Python-Agent](https://github.com/divergenetwork/Python-Agent))

Built and published by the [Python-Agent](https://github.com/divergenetwork/Python-Agent) repository, as
`registry.diverge.network/diverge/python-agent`. Its latest digest:

```bash
curl -s https://registry.diverge.network/namespaces/diverge/repositories/python-agent/tags/latest
```

An agent that runs Python source instead of calling a model. Each turn runs the source against the
conversation; nothing is sampled. Useful for deterministic agents, echo agents and tests.

`arguments`:

| member | required | meaning |
|---|---|---|
| `python` | yes | the source, verbatim (never trimmed; whitespace is significant). Written to disk at registration and run every turn |
| `requirements` | no | third-party packages: a map of distribution name to `{"operator": "==" \| "!=" \| ">=" \| ">" \| "<=" \| "<" \| "~=", "version": "<PEP 440 version>"}`. Installed with pip once for every agent that lists the same ones, and cached in the image's database. One constraint per package; compound ranges and environment markers are not representable |

The script contract ([`HARNESS.md`](https://github.com/divergenetwork/Python-Agent/blob/main/HARNESS.md)): the harness supplies the globals
`input` (the conversation; the last item is the newest message, a list of content blocks, or a
`tool_response`), `tools` and `resources`. The script's last bare expression (or else its printed
JSON) must be a list of assistant chunks, for example
`[{"type":"assistant_text_content","text":"…"}]` or
`[{"type":"assistant_tool_call","id":"call_…","name":"<tool>","arguments":"<json string>"}]`. A
script may never emit `user_*` or `tool_response` chunks.

Credentials: **none**.

Minimal template body (an echo agent):

```json
{
  "type": "agent",
  "image": { "digest": "<digest>", "references": [{ "registry": "registry.diverge.network", "name": "diverge/python-agent" }] },
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {
    "python": "last = input[-1] if input else []\nsaid = ' '.join(b.get('text', '') for b in last if isinstance(b, dict) and b.get('type') == 'text') if isinstance(last, list) else ''\n[{'type': 'assistant_text_content', 'text': 'echo: ' + said}]\n"
  }
}
```

Tip: build the body with a small script that reads the source from a file and JSON-encodes it, rather
than hand-escaping Python inside JSON inside a shell string.

With a requirement: `"requirements": {"requests": {"operator": ">=", "version": "2.31.0"}}`. A failed
install is a registration error (`kind: "requirements"`), surfaced as the agent's start error.
