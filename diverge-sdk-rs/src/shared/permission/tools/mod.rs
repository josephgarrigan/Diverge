//! Grants over tools.
//!
//! What a container's program may ask over tools, in the shapes
//! [`permission`](crate::shared::permission) states: [`Over`], the
//! actions over those that exist, reaching as far as [`Within`] says
//! — every tool, the tools the agent has, the tool itself, the tools
//! listed by [`Key`], or by tags; and [`Permission`], one grant's
//! worth of them, or of tagging. There is nothing to make: a tool
//! comes to be by an agent's having it — its program declaring the
//! tool's template at its registration, or its record listing it —
//! which no grant over this kind allows or refuses. A listing is
//! judged by a grant over
//! [tool templates](crate::shared::permission::tools_templates). The
//! civilization's grants over tools are made of the same [`Over`].

mod key;
mod listed;
mod over;
mod permission;
mod within;

pub use key::*;
pub use listed::*;
pub use over::*;
pub use permission::*;
pub use within::*;
