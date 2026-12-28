//! Create request data.
//!
//! What a caller hands the civilization to create an agent under a name, in
//! one [`Inner`](crate::civilization::create::Inner)
//! flattened into the [`Frame`]:
//! the [`Frame`] names the
//! [`template`](crate::civilization::endpoints::agents::templates) the
//! agent is made from, and the agent's name. [`Image`] is the shape an agent template and a tool template
//! name their image by — a digest, and the [`Reference`]s under which
//! its bytes may be fetched — defined here. The civilization's own
//! definitions, not the provider's container request: what a civilization
//! asks a provider for on an agent's behalf is the civilization's to
//! compose, and the two will part.

mod frame;
mod image;
mod reference;

pub use frame::*;
pub use image::*;
pub use reference::*;
