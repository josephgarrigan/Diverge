//! Grants over the civilization's identities.
//!
//! The identities are those the civilization is signed in with, each one
//! subject at one issuer, in its database or among its host's files; the
//! civilization keeps their tags. What a container's program may ask over them, in
//! the shapes [`permission`](crate::shared::permission) states:
//! [`Make`], the action that brings one to the civilization; [`Over`], the
//! actions over those there, reaching all, those listed, or by tags; and [`Permission`], one
//! grant's worth of either, or of tagging. The civilization's grants over
//! identities are made of the same [`Make`] and [`Over`]. No token is
//! ever answered.

mod listed;
mod make;
mod over;
mod permission;

pub use listed::*;
pub use make::*;
pub use over::*;
pub use permission::*;
