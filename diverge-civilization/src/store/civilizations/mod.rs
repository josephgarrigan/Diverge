//! The remote civilizations this civilization reaches: one record per account of
//! ours on one of them.
//!
//! A record names the remote by the identity it answers a handshake as,
//! our account there by the one of its identities this civilization presents,
//! and is keyed by the
//! [`CivilizationId`](diverge_sdk::civilization::endpoints::civilizations::CivilizationId) those
//! two hash to — kept as a `BIGINT`, see [`to_column`]; it carries the
//! address the remote is dialled at, a
//! description, tags, when it was added and by whom, and only the
//! address, the description and the tags ever change. Several records may name the
//! same remote.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod civilizations;

pub use civilizations::*;
