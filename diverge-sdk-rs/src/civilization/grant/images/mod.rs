//! Grants over images: the civilization's Stores, provider by provider.
//!
//! An image is no record of the civilization's: a request names one by its
//! digest. What the civilization does hold is a Store on each provider that
//! keeps one — the images pushed or merged there — and that is
//! what a grant over images reaches. On the wire an object of the
//! [`Action`]s held and how far they reach:
//!
//! ```json
//! {"images": {"actions": ["push", "list"], "within": "any"}}
//! {"images": {"actions": ["push", "merge"], "within": {"identities": [{"issuer": "…", "subject": "…"}]}}}
//! {"images": {"actions": ["list"], "within": {"all_tags": ["shared"]}}}
//! ```
//!
//! `within` is `"any"`, or a
//! [`Reach`](crate::civilization::grant::providers::Reach): the providers
//! named by identity, those whose records carry some tags, or both.
//! The rules:
//!
//! 1. **Every action is judged by the provider.** `build`, `push`,
//!    `get` and `delete` by the provider the request names; `publish`
//!    by the provider it is done on, named or picked from those the
//!    grant reaches; `list` by the provider each
//!    image is on, so the list sends the Stores some grant reaches.
//! 2. **Nothing of the image is judged**: not its digest, not when it
//!    came to be owned. A build has no digest when it is judged, and a
//!    grant that reached some images of a Store and not others would
//!    narrow nothing a build could not undo.
//! 3. **The Store is the civilization's.** A grant narrows which providers'
//!    Stores an account may see, add to and delete from, never whose
//!    images: every
//!    account reaching a provider reaches the same Store there.
//! 4. **Reading is elsewhere.**
//!    [`images::read`](crate::civilization::endpoints::images::read) is held
//!    by `read` over providers and `relay` over civilizations, and by no
//!    action here.
//!
//! [`Action`] is defined once in
//! [`shared::permission`](crate::shared::permission) and re-exported;
//! [`Permission`] is the object as a type.

mod permission;

pub use crate::shared::permission::images::Action;
pub use permission::*;
