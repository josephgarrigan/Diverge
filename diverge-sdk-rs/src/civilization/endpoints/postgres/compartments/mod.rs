//! The compartments of the database: the three a container reaches,
//! listed, tagged, made early, connected to and deleted.
//!
//! A container's driver names one of three databases, `instance`,
//! `template` or `image`, and each is a [`Compartment`]: one login
//! role and one database of the same name, owned by the role, on the
//! civilization's Postgres server, reached by every container the
//! compartment is of and by no other. A compartment is made by the
//! first connection that names it: its record, its role and its
//! database together. Until then it is on no
//! record, is not listed, and cannot be tagged or deleted; a
//! container that never names one of its three leaves that one
//! unmade. Only the compartment a connection names is made by it.
//!
//! # How each goes
//!
//! 1. **An agent's `instance`** goes with the agent's delete.
//! 2. **A tool's `instance`** goes with the tool: when nothing has the
//!    tool any more — no agent declares it or lists it and no connect
//!    is open on it — or with the delete of the agent that owns it. A
//!    tool that is nobody's in particular has none.
//! 3. **A `template`** goes with its template's delete, an agent
//!    template's or a tool template's, and by nothing else: a tool
//!    template's stays as the tools made from the template come and
//!    go.
//! 4. **An `image`** goes by [`delete`] alone: an agent's image's
//!    only while no agent template there is contains the image; a
//!    tool's image's only while no tool template there is contains
//!    the image.
//!
//! Whether a [`delete`] would be allowed now is each item's
//! `deletable`: `false` for the compartments of rules 1 to 3, always.
//! A delete of a compartment a container holds a connection through
//! is `InUse`.
//!
//! [`list`] lists them, narrowed; [`get`] answers one; [`tag`] and
//! [`untag`] change one's tags; [`delete`] removes one.
//!
//! # Reaching one from outside its container
//!
//! Two requests are for whoever works on the data itself — moving
//! what an old compartment holds into a new one, say. [`create`] makes
//! a compartment before any connection has, so that it can be tagged
//! and filled first. [`connect`] is one Postgres connection into a
//! compartment, the one a container's driver is given, held by the
//! caller: every statement the compartment's role may run. Each is an
//! action of the compartments [grant](crate::civilization::grant) of its own
//! name.

mod compartment;

pub use compartment::*;

pub mod connect;
pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;
