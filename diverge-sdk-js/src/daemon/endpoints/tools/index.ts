// Tools: the MCP servers the daemon runs for its agents, one per tool
// template and owner.
//
// # A tool, and what makes one
//
// A tool template (`templates`) says what a tool is made from: an
// image whose document's `type` is `tool`, its arguments, what is
// added to the image's own limits, and its mounts. It is held by its
// id, the hash of its canonical bytes. A TOOL is that template under
// one OWNER, which the image's `scope` decides: a template of an image
// whose scope is `instance` is one tool per agent, owned by that
// agent; one whose scope is `template` is one tool, owned by nobody. A
// tool has no name and no index: its template and its owner, a
// `reference.Tool`, are all it is named by.
//
// No request makes a tool, changes one or deletes one. The rules:
//
// 1. **An agent has a tool two ways.** Its program DECLARES the
//    tool's template at its registration, a dependency; or its record
//    LISTS the template, in the `tools` an `agents.edit` changes. An
//    agent that has a tool both ways has it once.
// 2. **Having it makes it.** The first declaration or listing of a
//    template under an owner makes the tool, and makes the template
//    where the daemon has none: a declared template needs no
//    `templates.create` before it.
// 3. **A registration resets what an agent declares**: exactly the
//    tools of the templates it declared then. What an agent lists is
//    left as it is by a registration, and what it declares by an edit.
// 4. **A tool exists while anything has it**: an agent that declares
//    it, an agent that lists it, or a `connect` open on it. When
//    none does it is deleted at once, an `instance` tool with its
//    `instance` compartment of the database. A template is never
//    deleted this way: see `templates.delete`.
// 5. **An agent's delete takes its tools.** A tool the agent owns goes
//    with it, a connect on it closed; a tool it shared is left to
//    whatever else has it. The delete is refused while a call or a
//    read such a tool was asked is unanswered.
//
// # Another daemon's tool
//
// An agent's record may list a tool another daemon runs: the template,
// by id, and where — a `reference.Remote`. This daemon runs nothing
// for it: it opens that daemon's `connect` on the tool, and serves the
// agent over it. It is a tool here for as long as an agent lists it,
// its owner the other daemon: `get` and `list` answer it, and `logs`
// reads what was routed into it. Its container is the other daemon's,
// so no request here reaches its files, its commands, its terminal,
// its frontend, its API or its usage, and it carries no tags.
//
// # The run
//
// A tool of this daemon has at most one run: a lazy tool's container,
// while something holds it, and an eager tool's, while the daemon
// keeps it up — as its image's `mode` says. Every tool an agent has is
// deployed when the agent's container starts, one that cannot be
// failing the agent's start, and is held while that agent is being
// started, has a message on its way or is active. A tool an agent is
// given while it runs is deployed before the agent is served it. A
// tool's MCP tools are merged into an agent's list under the name the
// tool's own server gives itself: see `shared.mcp.prefix`.
//
// # The requests
//
// `get` answers one tool by its template and its owner, as a list
// would report it; `list` lists them, narrowed, each with the agents
// that have it and the one run from it, if its container is up; `tag`
// and `untag` change one tool's tags, which are the tool's and not in
// the template's hash. `connect` serves one to a client or to another
// daemon, over MCP.
//
// Six reach a running tool's container: `filetree` watches it whole;
// `download` sends the client a file or a directory out of it,
// `upload` puts files into it, and `transfer` copies out of it into an
// agent, a tool or a volume, the bytes never reaching the client;
// `exec` runs one command in it and `terminal` opens a shell. Each
// deploys a tool that is not running, and holds it up while it runs.
// `frontend` sends one HTTP request to the pages its program serves,
// and `api` one to the API it serves. `logs` reads what the daemon
// kept of every call and read it routed into one, running or not.
//
// `memory_usage` and `disk_usage` ask how much memory, and how much of
// its own disk, one's container is using now: see `daemon.usage`.

export * as api from "./api/index.js";
export * as connect from "./connect/index.js";
export * as disk_usage from "./disk_usage/index.js";
export * as download from "./download/index.js";
export * as exec from "./exec/index.js";
export * as filetree from "./filetree/index.js";
export * as frontend from "./frontend/index.js";
export * as get from "./get/index.js";
export * as list from "./list/index.js";
export * as memory_usage from "./memory_usage/index.js";
export * as tag from "./tag/index.js";
export * as templates from "./templates/index.js";
export * as terminal from "./terminal/index.js";
export * as transfer from "./transfer/index.js";
export * as untag from "./untag/index.js";
export * as upload from "./upload/index.js";
