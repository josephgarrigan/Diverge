//! What an account, an agent or a tool may do: its authorizer says.
//!
//! Every account, every agent template and every tool template names
//! exactly one [`Authorizer`]: the string `"admin"`, the string
//! `"none"`, or a tool. Every
//! request an account puts to the civilization is put to the account's
//! authorizer first, and every request a container puts is put to that of
//! the template the container was made from. The rules:
//!
//! 1. **Admin, and none.** An [`Authorizer::Admin`] authorizes everything, and
//!    nothing is asked. An account the civilization's configuration names an
//!    administrator is always authorized, whatever its own authorizer
//!    is: no authorizer can shut an administrator out. An
//!    [`Authorizer::None`] authorizes nothing: every request is answered
//!    `Unauthorized`, and nothing is asked. It is for what never asks
//!    the civilization for anything.
//! 2. **A tool.** The civilization starts the tool if it is not up, and asks
//!    its program one question on `POST /authorizer`: who asks, the
//!    request's path and its whole body, credentials included (see
//!    [`authorizer`](crate::shared::containers::authorizer)). The answer is
//!    `true` or `false`, and nothing narrower: an authorized request does
//!    all of what it says. A `false` may carry a message for whoever asks,
//!    of what it may do instead, say.
//! 3. **What comes of it.** `true`: the request is served. `false`: it is
//!    answered `Unauthorized`, or `UnauthorizedWithMessage` where the
//!    answer carries one, passed on as it was written. No answer — the tool would not start, its
//!    program answered with something else, or not at all — is
//!    `UnauthorizedWithError`, with why. Either refusal leaves everything
//!    as it was.
//! 4. **Every request is asked about**, once, before it is relayed or
//!    served, `info` among them. What passes inside a scope already
//!    open is not, nor is what arrives at a public URL.
//! 5. **There is no time limit.** A request waits for its authorizer for
//!    as long as its caller does.
//! 6. **An agent's messages keep their order.** Two messages from one
//!    caller to one agent are delivered in the order they were sent, so
//!    the later waits for the earlier one's authorizer. An authorizer
//!    that itself messages the agent, and waits for what comes of it
//!    before it answers, never answers.
//! 7. **A justification is the caller's word.** Every request may carry
//!    `justification`, a string: why the command is being run. The
//!    authorizer reads it in the body, as sent. It is a claim and proves
//!    nothing. The civilization does not read it, asks for none, and does
//!    nothing differently for it; an authorizer that wants one refuses a
//!    request without one, and may say so. It stays in a relayed request,
//!    for the next civilization's authorizer, and in the command log, as
//!    written, so it is no place for a secret.
//!
//! # Naming one
//!
//! An authorizer is checked where it is named: an account's create and
//! edit, and either kind of template's create. `"admin"` and `"none"` may
//! always be named. The rules of a tool:
//!
//! 1. The tool template is one the civilization has. For an
//!    [`Authorizer::Instance`], the tool is too. Otherwise nothing is made
//!    or changed, and the answer is `AuthorizerNotFound`.
//! 2. For an [`Authorizer::Template`], the tool is made if there is none, as
//!    an attach makes one, and one that may not be made is an error.
//! 3. The template's image is a tool's, its `scope` is the one the form
//!    names, and its document says `authorizer`
//!    ([`Tool::authorizer`](crate::shared::containers::info::Tool::authorizer)).
//!    Otherwise it is an error.
//!
//! Nothing else is asked where one is named. A tool that is there may be
//! named whether or not it can be started: one that cannot be gives no
//! answer when it is asked.
//!
//! # Changing one
//!
//! A template's is part of the template, and of its id: it never
//! changes. An account's is changed by an
//! [`edit`](crate::civilization::endpoints::accounts::edit), which closes
//! the account's connections.
//!
//! # A named tool is held
//!
//! For as long as an account or a template names a tool, the tool is held
//! as it is by an agent attached to it: an eager one is kept running,
//! what it exposes stays open, and it cannot be deleted, nor can the
//! agent that owns it. See [`Named`].
//!
//! One thing lets such an agent be deleted: each that names a tool the
//! agent owns is a tool template that is the agent's alone. A tool was
//! made from it, and every tool made from it is one the agent owns, or
//! one that is no agent's in particular and that the agent has and no
//! other agent does; and no agent template lists it. Those templates and their tools are deleted with
//! the agent, all of it or none, and so are the templates that name
//! those tools, by the same rule.

mod authorizer;
mod named;

pub use authorizer::*;
pub use named::*;
