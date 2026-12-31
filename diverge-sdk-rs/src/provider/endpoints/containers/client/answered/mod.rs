//! What one client-opened channel's frames decode to.
//!
//! [`Answered`] is the trait; the rest are its implementors for the
//! answers every scope shares — the shared `postgres`, `info`,
//! `enqueue`, the five MCP
//! frames, the close of an MCP session and an authorizer's answer. The three answers each family envelopes in a type of its
//! own — `filetree`, `read`, `write_path` — have their implementors
//! beside that family's `execute`.

mod answered;
mod authorizer;
mod civilization;
mod enqueue;
mod info;
mod mcp_call_tool;
mod mcp_close_session;
mod mcp_list_resources;
mod mcp_list_tools;
mod mcp_notifications;
mod mcp_read_resource;
mod postgres;
mod terminal;
mod usage;

pub use answered::*;
pub use authorizer::*;
pub use civilization::*;
pub use enqueue::*;
pub use info::*;
pub use mcp_call_tool::*;
pub use mcp_close_session::*;
pub use mcp_list_resources::*;
pub use mcp_list_tools::*;
pub use mcp_notifications::*;
pub use mcp_read_resource::*;
pub use postgres::*;
pub use terminal::*;
pub use usage::*;
