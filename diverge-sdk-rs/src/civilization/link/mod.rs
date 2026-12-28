//! A link: one tab of one thing a civilization holds, written as a URI.
//!
//! A program that wants a reader taken somewhere — to an agent's log,
//! a tool's frontend, a tool's console — writes a [`Link`] into what
//! it says: a message, the body of a request, anything a client draws
//! as text. A client that draws the text makes the link something to
//! press, and pressing it opens that tab of that thing. The rules:
//!
//! 1. **The scheme is `diverge`.** A link is `diverge://`, then its
//!    parts, each separated from the next by one `/`: the family, what
//!    names the thing in it, and the tab. Nothing follows the tab: no
//!    `/`, no query, no fragment.
//! 2. **A link names no civilization.** It is read against the civilization it
//!    was shown from: a link in a log, against the civilization the log is
//!    of; a link in a request, against the civilization the request came
//!    from. The same link shown from two civilizations names two things.
//! 3. **A thing is named once and for all**, never by its name: an
//!    agent by its template and its index, as its list item carries
//!    them, and a tool by its template and whose it is. The
//!    forms, each a [`Target`]:
//!
//!    | Link | The thing |
//!    |---|---|
//!    | `diverge://accounts/<issuer>/<subject>/<tab>` | an account |
//!    | `diverge://agents/<template>/<index>/<tab>` | an agent |
//!    | `diverge://tools/<template>/<tab>` | a tool that is nobody's in particular, its image's scope `template` |
//!    | `diverge://tools/<template>/<agent template>/<agent index>/<tab>` | a tool whose image's scope is `instance`, by the agent it is for |
//! 4. **The tab is one of four**, a [`Tab`]: `logs`, `filesystem`,
//!    `console`, `frontend`. Which a thing has is its kind's: an
//!    account `logs` alone; an agent `logs`, `filesystem` and
//!    `console`; a tool all four. A link to a tab its kind has not is
//!    no link.
//! 5. **A part is written percent-encoded.** Every byte of its UTF-8
//!    but the unreserved ones — letters, digits, `-`, `.`, `_`, `~` —
//!    is `%` and two hexadecimal digits, upper case. An index is in
//!    decimal, with no sign and no leading zero. Every link has one
//!    spelling, the one [`Link`]'s `Display` writes; its `FromStr`
//!    reads either case of the hexadecimal digits and nothing else
//!    that `Display` would not write.
//! 6. **A link promises nothing.** That the thing is there, that its
//!    image has a frontend, that the reader may read it: each is
//!    found when the link is pressed, and not before.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod error;
mod link;
mod part;
mod tab;
mod target;

pub use error::*;
pub use link::*;
pub use tab::*;
pub use target::*;

/// The scheme and what follows it: what every link begins with.
pub const PREFIX: &str = "diverge://";
