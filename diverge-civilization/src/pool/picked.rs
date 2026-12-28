//! One connection, picked for one request.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diverge_sdk::wire::client::handle::Handle;

/// How many [`Picked`] are out for one connection now: what keeps a
/// connection that was just picked from reading as empty before the
/// request it was picked for has opened its scope.
#[derive(Debug, Default)]
pub struct Picks(AtomicUsize);

impl Picks {
    /// How many are out.
    pub fn out(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

/// One connection picked for one request: the connection's handle,
/// lent for as long as it takes the request to go out. The rules:
///
/// 1. **Picked immediately before the request, never earlier.** What
///    was the best connection a while ago is not the best now, and a
///    connection picked and then left unused may be closed: a pool
///    keeps a connection only while something is open on it, or a
///    `Picked` of it is out.
/// 2. **Held until the scope is open.** While this lives the
///    connection is in use, whatever the wire says. Once the request
///    is out the wire's own count of open scopes says so instead —
///    see [`Handle::open_scopes`] — and this may be let go. So a
///    request that lasts as long as a container holds nothing of the
///    pool, and nothing has to be given back when it ends.
/// 3. **Never a handle taken out and kept for a later request.** It
///    derefs to the [`Handle`], which is how a request is put on it;
///    a clone of that handle kept past this, and used to open a scope
///    later, is a scope on a connection nothing said was in use. A
///    request made of several scopes keeps this for its whole length.
/// 4. **It says which connection it is**, by the number the pool gave
///    it: what a container's run remembers of where it rides, and
///    nothing that holds the connection.
#[derive(Debug)]
pub struct Picked {
    /// The connection.
    handle: Handle,
    /// Its number in its pool: rule 4.
    connection: u64,
    /// The count this is one of: rule 2.
    picks: Option<Arc<Picks>>,
}

impl Picked {
    /// The connection `handle`, numbered `connection`, picked: counted
    /// in `picks` from now until this is dropped.
    pub fn of(handle: Handle, connection: u64, picks: &Arc<Picks>) -> Picked {
        picks.0.fetch_add(1, Ordering::Relaxed);
        Picked { handle, connection, picks: Some(Arc::clone(picks)) }
    }

    /// Rule 4: the connection's number in its pool.
    pub fn connection(&self) -> u64 {
        self.connection
    }
}

impl Deref for Picked {
    type Target = Handle;

    fn deref(&self) -> &Handle {
        &self.handle
    }
}

impl Drop for Picked {
    fn drop(&mut self) {
        if let Some(picks) = self.picks.take() {
            picks.0.fetch_sub(1, Ordering::Relaxed);
        }
    }
}
