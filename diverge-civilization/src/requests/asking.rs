//! What each open `requests create` scope holds that its row cannot.

use std::collections::HashMap;
use std::sync::Arc;

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::requests::RequestId;
use rmcp::model::ContentBlock;
use tokio::sync::{Mutex, oneshot};

use crate::judge::Standing;

/// Every request whose creator's scope is open, by id: the creator's
/// grants as they were at the create, which every party it is made of
/// is judged by, and the way its answer goes back to the scope. The
/// rows are the store's — see [`store::requests`](crate::store::requests)
/// — and this is what a row cannot hold. The rules:
///
/// 1. **Entered before the row, left after it.** The scope enters its
///    request before it inserts the row and leaves it after the row is
///    deleted, so a row read is a request whose scope is open, or one
///    ending; a row with no entry here is listed to nobody and answered
///    by nobody.
/// 2. **One answer goes back.** [`Asker::answer`] takes the way back
///    once: the answer whose row [`take`](crate::store::requests::take)
///    handed back is the one the scope hears.
/// 3. **Nothing awaited under the lock.**
#[derive(Debug, Default)]
pub struct Asking {
    held: Mutex<HashMap<RequestId, Arc<Asker>>>,
}

/// One request's creator, as its scope holds it.
#[derive(Debug)]
pub struct Asker {
    /// The creator's grants, as they were at the create.
    pub standing: Standing,
    /// The way back to the scope: rule 2.
    back: Mutex<Option<oneshot::Sender<Answered>>>,
}

/// The one answer a request got.
#[derive(Debug)]
pub struct Answered {
    /// The answer, as it was given.
    pub response: Vec<ContentBlock>,
    /// Who gave it.
    pub from: Creator,
}

impl Asking {
    /// Nobody asking.
    pub fn new() -> Self {
        Asking::default()
    }

    /// Rule 1: the request of the id entered, its creator's grants
    /// `standing`; what its answer will come on.
    pub async fn enter(&self, id: RequestId, standing: Standing) -> oneshot::Receiver<Answered> {
        let (back, answered) = oneshot::channel();
        self.held.lock().await.insert(id, Arc::new(Asker { standing, back: Mutex::new(Some(back)) }));
        answered
    }

    /// The creator of the request of the id, while its scope is open.
    pub async fn get(&self, id: &RequestId) -> Option<Arc<Asker>> {
        self.held.lock().await.get(id).cloned()
    }

    /// Rule 1: the request of the id left.
    pub async fn leave(&self, id: &RequestId) {
        self.held.lock().await.remove(id);
    }
}

impl Asker {
    /// Rule 2: `answered` sent back to the scope; whether the scope
    /// heard it — `false` where an answer went back already, or the
    /// scope is gone.
    pub async fn answer(&self, answered: Answered) -> bool {
        match self.back.lock().await.take() {
            Some(back) => back.send(answered).is_ok(),
            None => false,
        }
    }
}
