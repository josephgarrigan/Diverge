//! The body: one item, tagged by its `type`.
//!
//! The provider protocol's enqueue carries the same:
//! [`Item`](crate::shared::containers::enqueue::request::Item), a
//! batch of chat messages or one structured decision. This is what the
//! proxy makes of what it holds: the chat batches at the head of its
//! queue joined into one item — every message of every one, in order,
//! each under its key, the same `{"key": "…", "content": […]}` pairs a
//! [`run`](crate::container_proxy::inside::agent::run) carries — or the
//! one decision at the head, as it came.

mod request;

pub use request::*;
