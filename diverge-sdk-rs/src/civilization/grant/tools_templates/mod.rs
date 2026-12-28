//! Grants over tool templates.
//!
//! What a role may allow over tool templates, in four of the shapes
//! [`grant`](crate::civilization::grant) states: [`Make`], the actions that
//! bring one into being, [`Over`], the actions over those that
//! exist, and [`Attach`], the actions that give an agent the tool made
//! from one and take it — all defined once in
//! [`shared::permission`](crate::shared::permission) and re-exported;
//! and [`Permission`], one grant's worth of any of them, or of tagging.

mod permission;

pub use crate::shared::permission::tools_templates::{Attach, Make, Over};
pub use permission::*;
