//! Whose log it is, and what its entries are.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::agent_log as agent_log;
use diverge_sdk::civilization::command_log;
use diverge_sdk::civilization::tool_log;
use diverge_sdk::shared;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::containers::ToolKey;
use crate::store::{AccountId, AgentId};

/// One entry of a log, as the wire sends it: an item with its place
/// and its time.
///
/// An error is the one item an entry is counted again on: the same
/// error kept again, with nothing between, as
/// [Repeats](agent_log::Error#repeats) states. A book whose items hold
/// no error has none to count.
pub trait Entry: Serialize + DeserializeOwned + Clone + PartialEq + Send + Sync + 'static {
    /// What the entry holds.
    type Item: Serialize + DeserializeOwned + Send + Sync + 'static;

    /// The entry read back: `item` as it was kept, numbered
    /// `logs_index`, kept at `created`.
    fn read(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self;

    /// The entry numbered `logs_index`, kept at `created`: an error
    /// kept once, so its `count` is `1` and its `latest` is `created`.
    fn wrap(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self;

    /// Its number in the log.
    fn logs_index(&self) -> u64;

    /// What it holds.
    fn item(&self) -> &Self::Item;

    /// The kind of `item`, as its `type` names it on the wire.
    fn kind(item: &Self::Item) -> &'static str;

    /// The error `item` is, where it is one.
    fn error_of(item: &Self::Item) -> Option<&shared::error::Error>;

    /// The error the entry holds, where it holds one.
    fn error(&self) -> Option<&shared::error::Error>;

    /// The entry's error counted `more` times again, the last of them
    /// kept at `latest`. Nothing, for an entry that holds no error.
    fn count(&mut self, more: u64, latest: DateTime<Utc>);
}

/// An agent's log's error item, `error` whole: its `count` and
/// `latest` are the append's to set, as [`Entry::wrap`] does.
pub fn agent_error(error: shared::error::Error) -> agent_log::Item {
    agent_log::Item::Error(agent_log::Error { r#type: Default::default(), error, count: 1, latest: DateTime::UNIX_EPOCH })
}

/// A tool's log's error item, `error` whole: its `count` and `latest`
/// are the append's to set, as [`Entry::wrap`] does.
pub fn tool_error(error: shared::error::Error) -> tool_log::Item {
    tool_log::Item::Error(tool_log::Error { error, count: 1, latest: DateTime::UNIX_EPOCH })
}

/// Whether `item` is counted on `latest`, the log's latest entry,
/// rather than kept as an entry of its own: both errors, and the same
/// error, member for member — rule 1 of
/// [Repeats](agent_log::Error#repeats).
pub fn repeats<E: Entry>(latest: &E, item: &E::Item) -> bool {
    matches!((latest.error(), E::error_of(item)), (Some(kept), Some(new)) if kept == new)
}

impl Entry for agent_log::ItemWrapper {
    type Item = agent_log::Item;

    fn read(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self {
        agent_log::ItemWrapper { logs_index, created, item }
    }

    fn wrap(logs_index: u64, created: DateTime<Utc>, mut item: Self::Item) -> Self {
        if let agent_log::Item::Error(error) = &mut item {
            error.count = 1;
            error.latest = created;
        }
        agent_log::ItemWrapper { logs_index, created, item }
    }

    fn logs_index(&self) -> u64 {
        self.logs_index
    }

    fn item(&self) -> &Self::Item {
        &self.item
    }

    fn kind(item: &Self::Item) -> &'static str {
        agent_log::ItemType::of(item).name()
    }

    fn error_of(item: &Self::Item) -> Option<&shared::error::Error> {
        match item {
            agent_log::Item::Error(error) => Some(&error.error),
            _ => None,
        }
    }

    fn error(&self) -> Option<&shared::error::Error> {
        Self::error_of(&self.item)
    }

    fn count(&mut self, more: u64, latest: DateTime<Utc>) {
        if let agent_log::Item::Error(error) = &mut self.item {
            error.count = error.count.saturating_add(more);
            error.latest = latest;
        }
    }
}

/// A command log holds no error.
impl Entry for command_log::ItemWrapper {
    type Item = command_log::Item;

    fn read(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self {
        command_log::ItemWrapper { logs_index, created, item }
    }

    fn wrap(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self {
        command_log::ItemWrapper { logs_index, created, item }
    }

    fn logs_index(&self) -> u64 {
        self.logs_index
    }

    fn item(&self) -> &Self::Item {
        &self.item
    }

    fn kind(item: &Self::Item) -> &'static str {
        command_log::ItemType::of(item).name()
    }

    fn error_of(_item: &Self::Item) -> Option<&shared::error::Error> {
        None
    }

    fn error(&self) -> Option<&shared::error::Error> {
        None
    }

    fn count(&mut self, _more: u64, _latest: DateTime<Utc>) {}
}

impl Entry for tool_log::ItemWrapper {
    type Item = tool_log::Item;

    fn read(logs_index: u64, created: DateTime<Utc>, item: Self::Item) -> Self {
        tool_log::ItemWrapper { logs_index, created, item }
    }

    fn wrap(logs_index: u64, created: DateTime<Utc>, mut item: Self::Item) -> Self {
        if let tool_log::Item::Error(error) = &mut item {
            error.count = 1;
            error.latest = created;
        }
        tool_log::ItemWrapper { logs_index, created, item }
    }

    fn logs_index(&self) -> u64 {
        self.logs_index
    }

    fn item(&self) -> &Self::Item {
        &self.item
    }

    fn kind(item: &Self::Item) -> &'static str {
        tool_log::ItemType::of(item).name()
    }

    fn error_of(item: &Self::Item) -> Option<&shared::error::Error> {
        match item {
            tool_log::Item::Error(error) => Some(&error.error),
            _ => None,
        }
    }

    fn error(&self) -> Option<&shared::error::Error> {
        Self::error_of(&self.item)
    }

    fn count(&mut self, more: u64, latest: DateTime<Utc>) {
        if let tool_log::Item::Error(error) = &mut self.item {
            error.count = error.count.saturating_add(more);
            error.latest = latest;
        }
    }
}

/// Whose log it is, and what its entries are. Every log is rows of the
/// one table `diverge.logs`: see the store's schema.
pub trait Book: Copy + Send + Sync + 'static {
    /// What one entry is.
    type Entry: Entry;

    /// Which table the owner is a row of, as the rows' `owner_type`
    /// names it.
    const OWNER_TYPE: &'static str;

    /// The owner's row id.
    fn owner(self) -> i64;
}

/// An agent's log.
impl Book for AgentId {
    type Entry = agent_log::ItemWrapper;

    const OWNER_TYPE: &'static str = "agent";

    fn owner(self) -> i64 {
        self.0
    }
}

/// A tool's log.
impl Book for ToolKey {
    type Entry = tool_log::ItemWrapper;

    const OWNER_TYPE: &'static str = "tool";

    fn owner(self) -> i64 {
        self.0
    }
}

/// An account's command log.
impl Book for AccountId {
    type Entry = command_log::ItemWrapper;

    const OWNER_TYPE: &'static str = "account";

    fn owner(self) -> i64 {
        self.0
    }
}
