//! The requests over requests, served: [`create`], a party making a
//! request of others and waiting for its answer; [`list`], a party
//! listing what is made of it; and [`respond`], a party answering one.
//! What they stand on is the store's rows,
//! [`store::requests`](crate::store::requests), and what each creator's
//! scope holds, [`requests`](crate::requests); whether a party is one a
//! request is made of is [`eligible`]'s.

mod eligible;

pub use eligible::*;

pub mod create;
pub mod list;
pub mod respond;
