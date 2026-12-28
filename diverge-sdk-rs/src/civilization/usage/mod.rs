//! How much a deployed container is using: the civilization's one answer to
//! a poll.
//!
//! Four requests ask it — `memory_usage` and `disk_usage` of an
//! [agent](crate::civilization::endpoints::agents) and of a
//! [tool](crate::civilization::endpoints::tools)
//! — and each is answered with one [`Frame`]. The rules, the same for
//! all four:
//!
//! 1. **The container that runs now, and no other.** The civilization asks
//!    the provider of the container the thing is deployed in. A thing
//!    with no container running is
//!    [`NotDeployed`](Frame::NotDeployed): nothing is started for the
//!    question, and nothing is kept up for it.
//! 2. **Not a use.** The question is no use of the container: it does
//!    not put off the end of one that is idle.
//! 3. **The provider's count, passed on.** The civilization keeps nothing of
//!    it: no last answer, no peak, no mean. What is counted, and how,
//!    is the provider's: see
//!    [`usage`](crate::shared::containers::usage).
//! 4. **A provider that does not count is not asked.** The civilization
//!    reads the provider's capabilities, and says
//!    [`Unsupported`](Frame::Unsupported) of a count they do not hold
//!    out. A provider whose capabilities hold the count out and which
//!    answers that it does not is an [`Error`](Frame::Error), never
//!    `Unsupported`.
//! 5. **The `usage` action** of the thing's kind of grant allows both
//!    questions.

mod frame;

pub use frame::*;
pub use crate::shared::containers::usage::response::Usage;
