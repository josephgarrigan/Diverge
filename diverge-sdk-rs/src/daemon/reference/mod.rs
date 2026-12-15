//! Naming an agent, a tool or a volume.
//!
//! Every request that acts on an agent of the caller's — a delete, an
//! edit, a message, a logs read, a tag, an untag — names it one of two
//! ways, and the caller chooses which on each request. By its NAME, as
//! its create gave it, if it gave one: the name names the agent now,
//! and is free again once that one is deleted. Or by its TEMPLATE and
//! its INDEX, the number its list item carries among all ever made from
//! that template: the pair names it once and for all, is given to
//! nothing else ever, and names it still after it is deleted — when a
//! request naming it that way finds nothing. These are the variants of
//! [`Agent`], one JSON object each, told apart by their members:
//! `{"name":…}`, `{"template":…,"index":…}`. An object carrying members
//! of both is malformed. A name is optional, so the once-and-for-all
//! form is the one that always works: an agent made with no name is
//! reached by it and no other way.
//!
//! A tool has no name. It is named by [`Tool`]: the TEMPLATE it was
//! made from, by id, and its [`Owner`] — the agent it is for, named
//! either way; nobody in particular; or another daemon, a [`Remote`] —
//! `{"template":…,"owner":…}`.
//!
//! A volume is named one way only, by [`Volume`]: the provider that
//! holds it and the name that provider lists it under,
//! `{"provider":…,"name":…}`.

mod agent;
mod owner;
mod remote;
mod tool;
mod volume;

pub use agent::*;
pub use owner::*;
pub use remote::*;
pub use tool::*;
pub use volume::*;
