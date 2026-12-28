//! The channels the caller opens, each served against the proxy on a
//! task of its own.
//!
//! One loop reads the scope's inbox and hands every opened channel
//! to the task that serves it — after the id is out, and not before,
//! so a request the caller sent early waits in the inbox rather than
//! being answered against a container that is not up. The loop also
//! hears the three things that end a scope: the caller's cancel, the
//! container leaving, and the caller going away. A tree, a read and a
//! write are scopes this end opens on the proxy, and a transfer is a
//! read on this proxy wired into a write on another container's; a
//! database half and the family's own exchange are channels on the
//! begin scope. A terminal is a scope on the proxy the
//! caller holds by an id across channels, until it closes it. The
//! container's memory and its own disk, counted, are the two that
//! are no exchange with the proxy at all: the runtime answers them.

pub(crate) mod agent;
pub(crate) mod civilization;
pub(crate) mod door;
pub(crate) mod exec;
pub(crate) mod filetree;
pub(crate) mod postgres;
pub(crate) mod read;
pub(crate) mod terminal;
pub(crate) mod tool;
pub(crate) mod transfer;
pub(crate) mod usage;
pub(crate) mod write;

mod serve;

pub(crate) use serve::*;
