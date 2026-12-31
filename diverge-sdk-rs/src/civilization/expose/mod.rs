//! Exposing a tool's frontend or API to the public.
//!
//! A tool template names what of a tool made from it is to be
//! reached at a public
//! URL, as a list of [`Expose`]: one door of the tool's program, and
//! optionally the provider that serves the URL and the last part of
//! the URL. The civilization keeps each one open on a provider that offers
//! [`expose`](crate::provider::endpoints::expose), and answers every
//! request the provider forwards by sending it to the tool's door, as
//! it sends a frontend request or an API request of its own clients.
//! What each came to is an [`Exposure`], which a get and a list of the
//! tool answer. The rules:
//!
//! 1. **An exposure is open for as long as something has its tool**: an
//!    agent, by its template or attached, or an account or a template that names it
//!    its authorizer; the tool's container running or not. The civilization
//!    holds it open for all of that time, and asks for it again whenever it
//!    is not and may be: at its own start, when a provider connects or
//!    goes, and when the exposure ends by itself.
//! 2. **The provider** is the one the entry names, and no other. Of
//!    an entry that names none it is picked once: one at random among
//!    the providers that are connected and offer `expose`. The pick is
//!    kept for as long as that provider is connected, and on no
//!    record: when the provider goes another is picked, and a civilization
//!    started again picks anew, so the URL of such an entry changes.
//!    Where no provider will do, the exposure is not open.
//! 3. **The path** is the one the entry names; else thirty-two
//!    lowercase hexadecimal characters, the beginning of a hash of
//!    the door and of what names the tool once and for all — its
//!    template and its owner, an owning agent by its template and its
//!    index. The same tool has the same path at every start. Only a
//!    tool that is nobody's in particular — its image's scope is
//!    `template` — may have a path named: one that is each agent's own
//!    would be many at one address, and no agent is given a tool of an
//!    `instance` image whose template names one. Its template is made
//!    all the same, as the scope is the image's to state.
//! 4. **A request wakes the tool.** A request to an exposure is a
//!    frontend request or an API request: a tool that is down is
//!    started for it, and held up for as long as the request lasts.
//! 5. **The caller is the public.** Every such request reaches the tool's
//!    program with the caller
//!    [`Public`](crate::shared::mcp::attestation::Caller::Public), and no
//!    other. What the public may do is the program's to decide: no
//!    authorizer is asked about it.
//! 6. **An exposure that is not open is shown closed**, its reason in
//!    its [`Exposure`]: a provider that does not offer `expose`, or
//!    none connected, or one that refuses the path. What follows of
//!    it is rule 9.
//! 7. **No two alike in one list.** Two entries of one list are alike
//!    where they are at the same path — both name it, or both name
//!    none through the same door — and their providers may be the
//!    same: both name the same one, or either names none. A list with
//!    two alike is the error of whatever names it.
//! 8. **No two at one place, in all the civilization.** Rule 7's test holds
//!    across every exposure of every tool there is, whether anything has the
//!    tool or not. A tool that would be at a place another has is not made,
//!    and what would have made it is refused, whole: an attach, an agent's
//!    create, or the naming of an authorizer. A tool has its places
//!    from its making until its delete, so deleting it is what frees them.
//! 9. **A tool that is not exposed has failed.** A tool is open in
//!    all of it where every exposure of its is open.
//!    - An attach of a tool with an exposure that does not open
//!      is refused: the agent is not given it.
//!    - A tool's container is started only so. One that is not is not
//!      started, by a request, by an agent, or by its being eager.
//!    - An agent is deployed only where every tool it is served is
//!      so, running or not.
//!    - A tool that is running when an exposure of its closes is not
//!      stopped, and the agents that use it go on: it is the next
//!      start, and the next deployment, that fail.
//! 10. **Only a door the image has.** An entry's door is one the
//!    document of the template's image states: its `frontend`, or its
//!    `api`. A tool whose template exposes a door its image does not
//!    state is not made, and what would have made it is refused, as in
//!    rule 8. Its template is made all the same, as
//!    the doors are the image's to state.

mod door;
mod expose;
mod exposure;

pub use door::*;
pub use expose::*;
pub use exposure::*;
