//! A tool's log: every exchange the civilization routed into the tool, kept.
//!
//! The civilization routes every MCP call and resource read a tool is asked
//! by an agent — from its container, or as it on an
//! [`agents connect`](crate::civilization::endpoints::agents::connect) —
//! and keeps each as it routes it: the ask, with who asked, then its
//! answer, which names the ask by its index. It keeps the run's life
//! as [`lifecycle`](crate::civilization::lifecycle) states it, in the same
//! items an agent's log does — the tool's container up, the tool
//! beginning to have an ask in flight and ceasing to, the container
//! down and why — every
//! notification the tool sent, and the errors the civilization met keeping
//! the tool. The log is the civilization's own word, never the tool's, and
//! outlives every run; it is removed with the tool.
//!
//! Lists — `tools/list` and `resources/list` — are neither kept nor
//! counted in flight: every loop asks them, and they say nothing of
//! what the tool did.
//!
//! [`ItemWrapper`] is one entry, [`Item`] what it holds, and
//! [`ItemType`] the kinds by name. It is read by
//! [`logs`](crate::civilization::endpoints::logs), the subject a tool: one
//! of this civilization's, or another civilization's that an agent lists.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod call;
mod call_error;
mod call_interrupted;
mod call_result;
mod error;
mod item;
mod item_type;
mod item_wrapper;
mod notification;
mod read;
mod read_error;
mod read_interrupted;
mod read_result;

pub use call::*;
pub use call_error::*;
pub use call_interrupted::*;
pub use call_result::*;
pub use error::*;
pub use item::*;
pub use item_type::*;
pub use item_wrapper::*;
pub use notification::*;
pub use read::*;
pub use read_error::*;
pub use read_interrupted::*;
pub use read_result::*;
