//! The civilization's state made whole at its start, after a civilization that
//! ended without stopping.
//!
//! A civilization that is stopped takes every run down and says so in its
//! log, frees what the run held, and only then lets the root go. One
//! that is killed does none of it. What it leaves is whole all the same,
//! since every write of more than one row is one transaction and every
//! append to a log one statement; what is wrong with it is a log whose
//! owner is gone, or a row that speaks of a run that lived in memory
//! alone. [`run`] mends all of that, once, before the civilization is built:
//! before any provider is dialled and before the port is listened on, so
//! nothing is live beside a log that is not mended. It is the same pass
//! after a clean stop, where it finds nothing to do.
//!
//! # The rules, in order
//!
//! 1. **A log with no record is removed** — see [`orphans`]. A delete
//!    commits its transaction and then removes the log, so a death
//!    between the two leaves the log.
//! 2. **Every run a log still holds deployed is closed** — see
//!    [`standing`] and [`close`]. Its open asks are answered
//!    interrupted, `inactive` is kept where it was working, and
//!    `undeployed` is kept with the reason
//!    [`CivilizationDied`](diverge_sdk::civilization::lifecycle::Reason::CivilizationDied):
//!    what the run's own end would have kept, in its order.
//! 3. **The record of a run so closed is told it went down**: its
//!    `last_deployed`, and its `last_active` where it was working,
//!    are now. Rules 2 and 3 are one transaction for each run, many
//!    runs at once.
//!
//! # A failure
//!
//! The store refusing, or a log that cannot be read, is the pass's
//! failure and the start's: the civilization does not run beside a log
//! that says a run is up that is not.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod close;
mod error;
mod orphans;
mod run;

pub use close::*;
pub use error::*;
pub use orphans::*;
pub use run::*;
