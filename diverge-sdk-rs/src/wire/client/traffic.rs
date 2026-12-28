//! What a connection has carried, and what it has open.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// What one connection has carried since it was opened, as its
/// [`Handle`](super::handle::Handle) counts it: every frame this end
/// wrote and every frame it read, whatever the frame — a request, a
/// response, a channel's, a finish, a credit, a cancel — each counted
/// once, with its own encoded length. The handshake's frames precede
/// the handle, and are not among them.
///
/// The four only grow. What a connection is carrying NOW is the
/// difference between two readings, which is the reader's to take:
/// this states totals, and no rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Traffic {
    /// The frames this end has read.
    pub frames_in: u64,
    /// The frames this end has written.
    pub frames_out: u64,
    /// The bytes of the frames this end has read.
    pub bytes_in: u64,
    /// The bytes of the frames this end has written.
    pub bytes_out: u64,
}

/// One connection's counters, shared by the handle that writes and the
/// router that reads. The rules:
///
/// 1. **Read without the connection's lock.** A writer that is stuck
///    holds that lock for as long as it is stuck, and what the
///    connection has carried, and whether anything is open on it, is
///    asked exactly then. So every count here is an atomic, and
///    reading one waits on nothing.
/// 2. **A frame is counted where it passes**: outbound once it is
///    written, inbound as it is read, decoded or not.
/// 3. **A scope is counted from its minting to its finish.** Up when
///    this end claims the number; down when the router reads the
///    scope's finish, or when the request that would have opened it
///    never went out. A connection that ended keeps whatever it
///    counted: nothing asks it again.
#[derive(Debug, Default)]
pub(super) struct Meter {
    frames_in: AtomicU64,
    frames_out: AtomicU64,
    bytes_in: AtomicU64,
    bytes_out: AtomicU64,
    scopes: AtomicUsize,
}

impl Meter {
    /// Rule 2: one frame of `bytes` read.
    pub(super) fn read(&self, bytes: usize) {
        self.frames_in.fetch_add(1, Ordering::Relaxed);
        self.bytes_in.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    /// Rule 2: one frame of `bytes` written.
    pub(super) fn wrote(&self, bytes: usize) {
        self.frames_out.fetch_add(1, Ordering::Relaxed);
        self.bytes_out.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    /// Rule 3: a scope minted.
    pub(super) fn opened(&self) {
        self.scopes.fetch_add(1, Ordering::Relaxed);
    }

    /// Rule 3: a scope finished, or never asked for.
    pub(super) fn closed(&self) {
        // Never below nothing: a finish for a scope counted out
        // already changes no count.
        let _ = self.scopes.try_update(Ordering::Relaxed, Ordering::Relaxed, |open| open.checked_sub(1));
    }

    /// The totals, as of now.
    pub(super) fn traffic(&self) -> Traffic {
        Traffic {
            frames_in: self.frames_in.load(Ordering::Relaxed),
            frames_out: self.frames_out.load(Ordering::Relaxed),
            bytes_in: self.bytes_in.load(Ordering::Relaxed),
            bytes_out: self.bytes_out.load(Ordering::Relaxed),
        }
    }

    /// The scopes open, as of now.
    pub(super) fn scopes(&self) -> usize {
        self.scopes.load(Ordering::Relaxed)
    }
}
