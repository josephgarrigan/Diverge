//! A list filter, read as a test of one record.
//!
//! The wire gives each kind one `Filter`, which its `list` request
//! narrows by: a record passes when it passes every member the filter gives, and a filter
//! with no member passes everything. A member that lists candidates
//! passes a record that is any one of them; `all_tags` a record that
//! carries every one; `any_tags` any one; an empty list is absent.
//! [`accounts`], [`providers`],
//! [`civilizations`], [`agents_templates`],
//! [`tools_templates`], [`agents`], [`tools`],
//! [`events`] and [`images`] are the tests.
//!
//! Evaluated here, in the civilization, against records loaded whole, and
//! not translated into the database's own queries: live state — whether a client is connected —
//! where a filter asks for it, and nothing to keep in step with the
//! SQL as kinds are added.

pub mod accounts;
pub mod agents;
pub mod agents_templates;
pub mod events;
pub mod identities;
pub mod images;
pub mod civilizations;
pub mod providers;
pub mod postgres_compartments;
pub mod tools;
pub mod tools_templates;
