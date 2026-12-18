//! Three-phase run lock: Idle, Running, Settling.

use std::pin::pin;
use std::sync::Mutex;

use tokio::sync::Notify;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Running,
    Settling,
}

static PHASE: Mutex<Phase> = Mutex::new(Phase::Idle);
static SETTLED: Notify = Notify::const_new();

#[must_use = "dropping the claim releases the run lock"]
pub struct Claim(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Busy;

impl Claim {
    pub async fn take() -> Result<Self, Busy> {
        loop {
            let notified = SETTLED.notified();
            let mut notified = pin!(notified);
            notified.as_mut().enable();
            {
                let mut phase = PHASE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                match *phase {
                    Phase::Idle => {
                        *phase = Phase::Running;
                        return Ok(Claim(()));
                    }
                    Phase::Running => return Err(Busy),
                    Phase::Settling => {}
                }
            }
            notified.await;
        }
    }

    pub fn settling(&self) {
        let mut phase = PHASE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *phase = Phase::Settling;
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        {
            let mut phase = PHASE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            *phase = Phase::Idle;
        }
        SETTLED.notify_waiters();
    }
}
