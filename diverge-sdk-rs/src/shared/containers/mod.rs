//! What a container scope is made of, whichever kind it is.
//!
//! [`containers`](crate::provider::endpoints::containers) has two families and
//! two scopes — an agent container's run and a tool container's run —
//! and the two differ in one exchange apiece. Everything else — asking
//! for a container, reading and writing its files, watching its tree,
//! the connections and asks the container makes back toward the
//! caller — is the same wire in both, so it is defined once here and
//! each scope's frames wrap or alias it.
//!
//! [`request`] is the part of asking for a container that does not
//! vary between the kinds: the image, the limits, the
//! arguments. What a run answers with is [`response`]: its id. The rest is what happens once a container
//! exists, split by who asks.
//!
//! The CALLER asks the container: [`read`] one file out,
//! [`write_path`] one file in — its content on a channel the provider
//! opens, [`write_bytes`] — [`transfer`] one file into another
//! container it is running, and [`filetree`] for its filesystem; [`exec`] one command run in it, its output
//! streamed; and a [`terminal`], an interactive shell on a pseudo-terminal.
//!
//! The CONTAINER asks the caller, through the provider: [`postgres`]
//! carries each database connection it opens, [`civilization`] a frame of the program's civilization connection — the two verbs against its queue —
//! here beside the rest of the wire they ride; and once, before the
//! id, its [`registration`] — the [`dependencies`] it declared and the
//! permissions it holds. What the agent says is
//! no exchange: it rides the run scope's own main stream, and its
//! chunks are defined beside that stream, in
//! [`agents::run::server::response`](crate::provider::endpoints::containers::agents::run::server::response).
//!
//! [`filetree`](crate::shared::filetree) and [`mcp`](crate::shared::mcp)
//! stay beside this module rather than inside it: each is ridden by
//! something that is not a container scope — the proxy inside the
//! container, whose own channels carry both.

pub mod api;
pub mod civilization;
pub mod enqueue;
pub mod exec;
pub mod filetree;
pub mod frontend;
pub mod icon;
pub mod info;
pub mod oci;
pub mod postgres;
pub mod read;
pub mod registration;
pub mod request;
pub mod response;
pub mod structured_decisions;
pub mod terminal;
pub mod dependencies;
pub mod transfer;
pub mod upload;
pub mod usage;
pub mod write_bytes;
pub mod write_path;
