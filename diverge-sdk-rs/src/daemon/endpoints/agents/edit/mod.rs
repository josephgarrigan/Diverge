//! Editing an agent: a patch to its name, its mounts and its tools.
//!
//! One request, one answer. A client names an agent of its own and a
//! patch — see [`patch`](crate::daemon::patch) — to the agent's
//! editable members; the daemon applies it and
//! answers that the agent is as the result states, that it is but for
//! some of its tools, that no agent is
//! the one named, that the agent is active and its mounts were left as
//! they are, that the name is another's, or that it failed, and the
//! scope finishes. What changes about an agent after its
//! [`create`](super::create) is its name, its mounts and its tools: its
//! image, its limits, its provider and its arguments are for its life.
//!
//! # The tools
//!
//! An agent's `tools` are the tools its record lists, beside whatever
//! its program declares: see [`tools`](crate::daemon::endpoints::tools).
//! They are changed here and nowhere else, and a change to them is
//! unlike a change to anything else of the agent. The rules:
//!
//! 1. **While the agent runs, too.** A tool is added or taken whether
//!    the agent's container is down, up, or in the middle of a loop.
//!    Every other member keeps the rule it had: a result that differs
//!    in it while the container runs, beyond FUSE mounts added, is
//!    `Active`, and nothing of the request is made.
//! 2. **Judged by its own grant.** Each change takes one grant over
//!    tool templates that holds `attach` — or `detach`, to take one —
//!    and reaches both the template and the agent: see
//!    [`tools_templates::Permission`](crate::daemon::grant::tools_templates::Permission).
//!    A patch that changes nothing else takes no `edit` over the agent.
//! 3. **Adding one makes the tool.** The template is one the daemon
//!    has, and is checked as a program's declaration of it is: its
//!    image a tool's, its mounts of the agent's files only where the
//!    image is lazy and of the `instance` scope. The tool is found or
//!    made under its owner — the agent, or nobody in particular, as
//!    the image's `scope` says. On an agent whose container runs it is
//!    deployed and waited for, served to the agent, and the agent told
//!    its tool list changed; one that cannot be deployed is not added.
//!    On an agent whose container is down, the record alone is
//!    written, and the agent's next start deploys it.
//! 4. **Adding another daemon's.** An entry that names a daemon holds
//!    that daemon's tool: nothing is run here, and the tool is reached
//!    over that daemon's
//!    [`connect`](crate::daemon::endpoints::tools::connect), opened as
//!    rule 3 deploys a tool of this daemon's. It takes `relay` over the
//!    daemon's record beside the grant of rule 2.
//! 5. **Taking one is refused while the agent is in it.** An entry is
//!    not taken while the agent has a tool call or a resource read
//!    into that tool unanswered, its own program's or one made as it
//!    on a connect: `active`, for that entry. Otherwise it is taken:
//!    the agent is served the tool no more and told its tool list
//!    changed, unless its program declares the tool too, when it has
//!    it still. A tool nothing has any more is deleted.
//! 6. **Each stands alone.** One change refused or failed leaves the
//!    others made: see
//!    [`Frame`](server::response::Frame).
//! 7. **An entry replaced is taken and added.** A patch that leaves a
//!    key with another value takes the one and adds the other, each as
//!    above.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the daemon answers, so the answer
//! is in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
