//! Whether a request may be served: the caller's authorizer, asked.
//!
//! Every account, every agent template and every tool template names one
//! [`Authorizer`](diverge_sdk::civilization::authorizer::Authorizer), and
//! the rules of one are stated there. What the civilization does about
//! them is here. [`authorize`] is the one step every request passes
//! before it is relayed or served. [`fit`] and [`name`] are the check
//! made where an authorizer is named, before the transaction that names
//! it and inside it; [`settle`] is what follows once that transaction,
//! or one that names it no more, has committed. [`going`] is what an
//! agent's delete takes with it where tools of its own are named.
//!
//! Which tool each names is kept in
//! [`store::tools::named`](crate::store::tools::named), and holds the
//! tool as an agent attached to it does.
//!
//! Its own files are flattened into it, so everything is named through
//! this module and not through the file it lives in.

mod authorize;
mod fit;
mod going;
mod name;
mod settle;

pub use authorize::*;
pub use fit::*;
pub use going::*;
pub use name::*;
pub use settle::*;
