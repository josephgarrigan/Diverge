//! The civilization's identities: those its database keeps, and the tags on
//! every one of them.
//!
//! [`Kept`] is the identities signed in at the civilization, each a row, as
//! the SDK keeps them fresh; [`names`] lists them. An identity may be a
//! file of the root's instead, which has no row among those. The tags a
//! client puts on one, of either kind, are kept apart by its issuer and its
//! subject — the one row there is per tagged identity. [`of_identity`] and
//! [`all`] load; [`set_tags`] writes an identity's tags whole, and an
//! identity whose tags are all taken off has no row; [`delete`] deletes an
//! identity and its tags at once, and [`lock`] has two requests over one
//! identity wait for each other. An identity whose file is gone from the
//! host keeps its tags, and is listed as missing; and one signed in again under the same issuer and
//! subject finds those tags on it: it is the same identity.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod kept;
mod tags;

pub use kept::*;
pub use tags::*;
