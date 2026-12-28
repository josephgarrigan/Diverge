//! Grants over tools.
//!
//! What a role may allow over tools, in two of the shapes
//! [`grant`](crate::civilization::grant)
//! states: [`Over`], the actions over those that exist — defined once
//! in [`shared::permission`](crate::shared::permission) and
//! re-exported — and [`Permission`], one grant's worth of them, or of
//! tagging. There is no making shape: a tool comes to
//! be by an agent's having it, declared at its registration or listed
//! on its record, and nothing on the wire makes one. A listing is
//! judged by a grant over
//! [tool templates](crate::civilization::grant::tools_templates).

mod permission;

pub use crate::shared::permission::tools::Over;
pub use permission::*;
