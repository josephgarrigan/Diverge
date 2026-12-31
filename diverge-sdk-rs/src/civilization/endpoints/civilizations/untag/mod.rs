//! Taking tags off a civilization.
//!
//! One request, one answer. A client names a civilization's record by its ID
//! and the tags to take off it; the civilization answers that the tags are off
//! it, that no record has the ID, unauthorized, or that it failed, and the
//! scope finishes. A tag the record did not hold is not a failure. A tag
//! is a string of the caller's choosing, compared and not read; what a
//! civilization holds is a set of them, which its list item reports.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the civilization answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
