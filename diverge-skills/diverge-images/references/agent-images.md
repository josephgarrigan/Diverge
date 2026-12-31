# Agent images: mode, the tools an image needs, and python-agent

Reference for what every agent image shares (its mode, runs of its own, how it says which tools it
needs) and for `diverge/python-agent`, the agent with no model that the examples in these skills use:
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

## The tools an agent image needs

An agent has the tools its **template** lists and the tools attached to it (`agents attach`). Its image gives it
none: no program and no `DIVERGE.md` frontmatter lists a tool. An image that needs one says so in the body of its
`DIVERGE.md`, and whoever makes the agent template follows it.

**Using such an image.** For each tool its `DIVERGE.md` asks for:

1. Make the tool template, as the document says to: its image, `arguments`, `authorizer`, and `expose` if it asks for
   one.

   ```bash
   ID="$(diverge run tools templates create --jq '.created // .exists' '{
     "image": {"digest": "sha256:…", "references": [{"registry": "registry.diverge.network", "name": "diverge/notes"}]},
     "extra_memory": 0,
     "extra_disk": 0,
     "arguments": {},
     "authorizer": "none"
   }' | tr -d '"')"
   ```

2. List its id in the agent template: `"tools": ["<id>", …]`, in the order the document gives, if it gives one.

Rules:

- The tool templates must exist before the agent template is made.
- The agent has these tools for as long as it exists. A change to one (an argument, a limit, the digest) is another tool
  template, so another agent template and a new agent. To give an agent a tool you can take back, attach it.
- **Nothing checks what an image needs against what its template lists.** An agent that behaves as if a tool were
  missing: compare its `DIVERGE.md` with `diverge run agents connect list-tools '{"agent":…}'`.
- What a tool may ask of the civilization is decided by its own template's `authorizer` (`diverge-access`).
  `"admin"` lets it do everything: give it that only when the document asks for it and you trust the image that far.
- An agent sees each tool's MCP tools as `<the tool server's own name>_<tool>`, not under the template's id.
- Only agents have tools. A tool has none.

**Writing such an image.** Its `DIVERGE.md` should give, for each tool: the image's name at the registry, the
`arguments`, which authorizer it needs and why, and whether the agent works without it. See `diverge-development`.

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
  },
  "authorizer": "admin"
}
```

Tip: build the body with a small script that reads the source from a file and JSON-encodes it, rather
than hand-escaping Python inside JSON inside a shell string.

With a requirement: `"requirements": {"requests": {"operator": ">=", "version": "2.31.0"}}`. A failed
install is a registration error (`kind: "requirements"`), surfaced as the agent's start error.
