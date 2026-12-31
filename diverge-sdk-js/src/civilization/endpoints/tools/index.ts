// Tools: the MCP servers the civilization runs for its agents, one per tool
// template and owner.
//
// # A tool, and what makes one
//
// A tool template (`templates`) says what a tool is made from: an image
// whose document's `type` is `tool`, its arguments, what is added to the
// image's own limits, and what it exposes. It is held by its id, the hash
// of its canonical bytes. A TOOL is that template under one OWNER, which
// the image's `scope` decides: a template of an image whose scope is
// `instance` is one tool per agent, owned by that agent; one whose scope
// is `template` is one tool, owned by nobody. A tool has no name and no
// index: its template and its owner, a `reference.Tool`, are all it is
// named by.
//
// No request of this family makes a tool or changes one, and one,
// `delete`, deletes one. The rules:
//
// 1. **An agent has a tool one of two ways.** Its TEMPLATE lists the
//    tool's template, and the agent has the tool from its create until
//    its delete; or the tool is ATTACHED to it, by an `agents.attach`,
//    until an `agents.detach` takes it. No tool is had both ways: one the
//    agent's template lists is neither attached nor detached.
// 2. **Having it makes it, once.** The first agent to have a tool of a
//    template under an owner makes the tool, and so does the first naming
//    of it as an `authorizer`. Every later one finds that same tool,
//    however long nothing had it: its log, its tags and its `instance`
//    compartment of the database as they were left.
// 3. **In order.** An agent is served the tools of its template first, in
//    the order the template lists them, and those attached to it after, in
//    the order they were.
// 4. **A tool is kept until it is deleted**, whether anything has it or
//    not. One nothing has is listed as any is, is not kept running,
//    whatever its image's `mode`, and exposes nothing; a request into its
//    container deploys it as it does any that is down. A `delete` is
//    refused while an agent has it. A template is not deleted while a
//    tool is made from it or an agent template lists it: see
//    `templates.delete`.
// 5. **An agent's delete takes its tools.** A tool the agent owns goes
//    with it; a tool it shared is left. The delete is refused while a
//    call or a read a tool it owns was asked is unanswered.
// 6. **An attach, or an agent's create, that fails leaves nothing.** A tool it itself
//    made is made no more; one that was there before is left.
//
// # The run
//
// A tool has at most one run: a lazy tool's container, while something
// holds it, and an eager tool's, while the civilization keeps it up — as
// its image's `mode` says. Every tool an agent has is
// deployed when the agent's container starts, one that cannot be
// failing the agent's start, and is held while that agent is being
// started, has a message on its way or is active. A tool whose
// container ends unasked while it is so held is started again at
// once, and a start that fails is tried again after a pause, until
// it is up or nothing holds it. A tool an agent is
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
// the template's hash; `delete` deletes one no agent has.
//
// Six reach a running tool's container: `filetree` watches it whole; `download`
// sends the client a file or a directory out of it, `upload` puts files into
// it, and `transfer` copies out of it into an agent or a tool, the bytes never
// reaching the client; `exec` runs one command in it and `terminal` opens a
// shell. Each deploys a tool that is not running, and holds it up while it
// runs. `frontend` sends one HTTP request to the pages its program serves, and
// `api` one to the API it serves. `logs` reads what the civilization kept of
// every call and read it routed into one, running or not.
//
// `memory_usage` and `disk_usage` ask how much memory, and how much of
// its own disk, one's container is using now: see `civilization.usage`.

export * as api from "./api/index.js";
export * as delete from "./delete/index.js";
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
