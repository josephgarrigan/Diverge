//! How much a deployed container is using, asked of its provider.
//!
//! What the four usage requests share — `memory_usage` and
//! `disk_usage` of an agent and of a tool: which of the two counts is
//! asked, and
//! the provider's answer made the civilization's. The rules are
//! [`usage`](diverge_sdk::civilization::usage)'s, and what is here keeps
//! four of them:
//!
//! 1. **The run that is up, as it is handed in.** Nothing here looks
//!    for a container or starts one: a handler that found no run
//!    answered `NotDeployed` and did not come here.
//! 2. **Not a use.** The run is not touched and nothing holds it: a
//!    count asked for puts off no idle container's end.
//! 3. **Nothing asked that the provider's `info` excludes**, as
//!    [`capable`](crate::containers::capable) states of every ask: a
//!    count the capabilities of the run's provider say `false` of —
//!    `memory_usage`, `disk_usage`, each a member of `containers` — is
//!    `Unsupported` at once, and the provider is not asked. A
//!    provider whose `info` the civilization does not hold is asked.
//! 4. **Passed on.** The provider's count is the answer, and its
//!    error is the answer; an ask that got no answer is the civilization's
//!    error, in its words.
//! 5. **`Unsupported` from a provider that was asked is an error.**
//!    Rule 3 let the ask through, so the provider's capabilities held
//!    the count out, or the civilization held none to say otherwise; a
//!    provider that then answers `Unsupported` has answered against
//!    what it said of itself. That is its fault and no `Unsupported`
//!    of the civilization's: the answer is the error, saying so.

use std::fmt::Display;

use diverge_sdk::civilization::usage::Frame;
use diverge_sdk::shared::Identity;
use diverge_sdk::shared::containers::usage::response;

use crate::containers::{AgentRun, ToolRun};
use crate::civilization::Civilization;
use crate::serve::reply;

/// Which of a container's two counts is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The memory it is using.
    Memory,
    /// What it has written to its own disk.
    Disk,
}

/// The count of an agent's run: rules 2 to 5.
pub async fn of_agent(civilization: &Civilization, run: &AgentRun, which: Which) -> Frame {
    if !held_out(civilization, &run.provider, which).await {
        return Frame::Unsupported;
    }
    passed(match which {
        Which::Memory => run.handle.memory_usage().await,
        Which::Disk => run.handle.disk_usage().await,
    })
}

/// The count of a tool's run: rules 2 to 5.
pub async fn of_tool(civilization: &Civilization, run: &ToolRun, which: Which) -> Frame {
    if !held_out(civilization, &run.provider, which).await {
        return Frame::Unsupported;
    }
    passed(match which {
        Which::Memory => run.handle.memory_usage().await,
        Which::Disk => run.handle.disk_usage().await,
    })
}

/// Rule 3: whether `provider` holds the count out, by the `info` the
/// civilization holds of it; `true` where it holds none, and the provider
/// is asked.
async fn held_out(civilization: &Civilization, provider: &Identity, which: Which) -> bool {
    let Some(info) = civilization.live.capabilities(provider).await else {
        return true;
    };
    info.capabilities.containers.as_ref().is_some_and(|containers| match which {
        Which::Memory => containers.memory_usage,
        Which::Disk => containers.disk_usage,
    })
}

/// Rules 4 and 5: the provider's answer, as the civilization's.
fn passed(asked: Result<response::Frame, impl Display>) -> Frame {
    match asked {
        Ok(response::Frame::Usage(usage)) => Frame::Usage(usage),
        // Rule 5.
        Ok(response::Frame::Unsupported) => {
            Frame::Error(reply::failure(&"the provider answered unsupported for a count its capabilities hold out"))
        }
        Ok(response::Frame::Error(error)) => Frame::Error(error),
        Err(error) => Frame::Error(reply::failure(&error)),
    }
}
