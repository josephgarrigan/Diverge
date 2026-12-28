//! The civilizations a program may dial, a setting at a time: the list,
//! what each of them is, and which is the default. The CLI keeps
//! such a list for itself and the viewer keeps one of its own, member
//! for member the same, so both are worked on here: `diverge cli
//! civilizations …` and `diverge viewer civilizations …`, `diverge cli default …`
//! and `diverge viewer default …`.

use std::path::Path;

use diverge_sdk::shared;
use indexmap::IndexMap;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::Error;
use super::setting::{hold, line, read, write};
use crate::arguments::{Chosen, CivilizationAccounts, Civilizations, CivilizationsCommand, Identity, Text};
use crate::config::{self, Account, Civilization};
use crate::document::{self, Which};
use crate::lifecycle::Program;

/// Settings that hold civilizations by name and name one of them the
/// default: the CLI's own, and the viewer's.
pub trait Book: Serialize + DeserializeOwned {
    /// Which program's settings these are.
    const WHICH: Which;
    /// The program that must not be running on the root while one is
    /// written: the viewer, for the viewer's. The CLI's have none: the
    /// CLI reads its own at every command and holds no lock.
    const PROGRAM: Option<Program>;
    /// What a command of the list says when it was given an index.
    const LISTWISE: &'static str;
    /// What a command of one civilization says when it was given none.
    const ONE: &'static str;
    /// The command that makes another civilization the default.
    const DEFAULT_CIVILIZATION: &'static str;
    /// The command that makes another account a civilization's default.
    const DEFAULT_ACCOUNT: &'static str;

    /// The default civilization's name, and the civilizations.
    fn book(&mut self) -> (&mut String, &mut IndexMap<String, Civilization>);
}

impl Book for config::Config {
    const WHICH: Which = Which::Cli;
    const PROGRAM: Option<Program> = None;
    const LISTWISE: &'static str = "`get`, `add` and `delete` work on the list of civilizations and take no civilization's index before them: `diverge cli civilizations get`";
    const ONE: &'static str = "name the civilization by its index first, as `diverge cli civilizations get` prints it: `diverge cli civilizations 0 address get`";
    const DEFAULT_CIVILIZATION: &'static str = "diverge cli default set <INDEX>";
    const DEFAULT_ACCOUNT: &'static str = "diverge cli civilizations <INDEX> default set <INDEX>";

    fn book(&mut self) -> (&mut String, &mut IndexMap<String, Civilization>) {
        (&mut self.default, &mut self.civilizations)
    }
}

impl Book for config::Viewer {
    const WHICH: Which = Which::Viewer;
    const PROGRAM: Option<Program> = Some(Program::Viewer);
    const LISTWISE: &'static str = "`get`, `add` and `delete` work on the list of civilizations and take no civilization's index before them: `diverge viewer civilizations get`";
    const ONE: &'static str = "name the civilization by its index first, as `diverge viewer civilizations get` prints it: `diverge viewer civilizations 0 address get`";
    const DEFAULT_CIVILIZATION: &'static str = "diverge viewer default set <INDEX>";
    const DEFAULT_ACCOUNT: &'static str = "diverge viewer civilizations <INDEX> default set <INDEX>";

    fn book(&mut self) -> (&mut String, &mut IndexMap<String, Civilization>) {
        (&mut self.default, &mut self.civilizations)
    }
}

/// `diverge cli civilizations …` and `diverge viewer civilizations …`: the
/// civilizations the program may dial, and each of them. The civilizations are
/// kept by name, in an order, and each civilization's accounts likewise;
/// here both are lists in that order, each item with its name as a
/// member, so that they are worked on as every other list is. By
/// these rules:
///
/// - **The list**, with no index before the command. `get` prints
///   each civilization as one JSON line, its `index` and its `name`, and
///   nothing more of it. `add` puts a civilization after the last, with the
///   address given and no account, no default account and no identity
///   of its own; a name that is a civilization's already is refused,
///   [`Error::Listed`]. `delete` takes the index and removes the
///   civilization with its accounts; the default civilization is refused,
///   [`Error::Default`], since a `default` that names no civilization dials
///   none, and which to dial instead is not the delete's to choose.
/// - **One civilization**, with its index before the command. What a civilization
///   is, is read a setting at a time, and there is no reading of a
///   civilization whole:
///   - `address get` prints the string, alone on its line; `address
///     set` writes the one given.
///   - `identity get` prints `{"issuer":"…","subject":"…"}`, or
///     `null` where none is stated; `identity set` takes both and
///     writes the identity whole, and none makes it absent.
///   - `accounts get` prints each account as one JSON line, its
///     `index`, `name`, `issuer` and `subject`. `accounts add` puts
///     one after the last, and refuses a name that is an account's of
///     the civilization already. `accounts delete` takes the index, and
///     refuses the civilization's default account, as the civilizations' delete
///     refuses the default civilization.
///   - `default get` prints the civilization's default account,
///     `{"index":…,"name":"…"}`, or `null` where the civilization has none
///     or names one it does not have; `default set` takes an
///     account's index and writes that account's name.
/// - A command of the list given an index, and a command of one
///   civilization given none, is refused, [`Error::Usage`]; an index the
///   list does not reach is refused, [`Error::NoItem`].
/// - A write is by [`set`]'s rules: the viewer's is refused while
///   the viewer runs on the root; the CLI's takes no lock. Nothing is
///   printed by a write.
pub async fn civilizations<B: Book>(root: &Path, action: Civilizations) -> Result<(), Error> {
    let Civilizations { index, command } = action;
    let listwise = matches!(command, CivilizationsCommand::Get | CivilizationsCommand::Add { .. } | CivilizationsCommand::Delete { .. });
    match (listwise, index) {
        (true, Some(_)) => return Err(Error::Usage(B::LISTWISE)),
        (false, None) => return Err(Error::Usage(B::ONE)),
        _ => {}
    }
    let at = index.unwrap_or_default();
    match command {
        CivilizationsCommand::Get => {
            let mut config = read::<B>(root, B::WHICH).await?;
            let mut text = Vec::new();
            for (index, name) in config.book().1.keys().enumerate() {
                let line = serde_json::json!({"index": index, "name": name});
                serde_json::to_writer(&mut text, &line).map_err(document::Error::Json)?;
                text.push(b'\n');
            }
            write(text).await
        }
        CivilizationsCommand::Add { name, address } => {
            set::<B>(root, |_, civilizations| {
                if let Some(index) = civilizations.get_index_of(&name) {
                    return Err(Error::Listed { list: "civilizations", item: format!("a civilization named `{name}`"), index });
                }
                civilizations.insert(name, Civilization { address, default: None, identity: None, accounts: IndexMap::new() });
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Delete { index } => {
            set::<B>(root, |default, civilizations| {
                let Some((name, _)) = civilizations.get_index(index) else {
                    return Err(Error::NoItem { list: "civilizations", index, count: civilizations.len() });
                };
                if name == default {
                    return Err(Error::Default { what: "civilization", name: name.clone(), index, instead: B::DEFAULT_CIVILIZATION });
                }
                // Shifted, not swapped: every civilization after it moves
                // one index down, and the order is otherwise kept.
                civilizations.shift_remove_index(index);
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Address(Text::Get) => {
            let mut config = read::<B>(root, B::WHICH).await?;
            write(format!("{}\n", one(config.book().1, at)?.address).into_bytes()).await
        }
        CivilizationsCommand::Address(Text::Set { value }) => {
            set::<B>(root, |_, civilizations| {
                one(civilizations, at)?.address = value;
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Identity(Identity::Get) => {
            let mut config = read::<B>(root, B::WHICH).await?;
            line(&one(config.book().1, at)?.identity).await
        }
        CivilizationsCommand::Identity(Identity::Set { issuer, subject }) => {
            set::<B>(root, |_, civilizations| {
                one(civilizations, at)?.identity = Some(shared::Identity { issuer, subject });
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Default(Chosen::Get) => {
            let mut config = read::<B>(root, B::WHICH).await?;
            let civilization = one(config.book().1, at)?;
            let chosen = civilization.default.as_ref().and_then(|name| {
                civilization.accounts.get_index_of(name).map(|index| serde_json::json!({"index": index, "name": name}))
            });
            line(&chosen).await
        }
        CivilizationsCommand::Default(Chosen::Set { index }) => {
            set::<B>(root, |_, civilizations| {
                let civilization = one(civilizations, at)?;
                let Some((name, _)) = civilization.accounts.get_index(index) else {
                    return Err(Error::NoItem { list: "accounts", index, count: civilization.accounts.len() });
                };
                civilization.default = Some(name.clone());
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Accounts(CivilizationAccounts::Get) => {
            let mut config = read::<B>(root, B::WHICH).await?;
            let mut text = Vec::new();
            for (index, (name, account)) in one(config.book().1, at)?.accounts.iter().enumerate() {
                let line = serde_json::json!({"index": index, "name": name, "issuer": account.issuer, "subject": account.subject});
                serde_json::to_writer(&mut text, &line).map_err(document::Error::Json)?;
                text.push(b'\n');
            }
            write(text).await
        }
        CivilizationsCommand::Accounts(CivilizationAccounts::Add { name, issuer, subject }) => {
            set::<B>(root, |_, civilizations| {
                let civilization = one(civilizations, at)?;
                if let Some(index) = civilization.accounts.get_index_of(&name) {
                    return Err(Error::Listed { list: "accounts", item: format!("an account named `{name}`"), index });
                }
                civilization.accounts.insert(name, Account { issuer, subject });
                Ok(())
            })
            .await
        }
        CivilizationsCommand::Accounts(CivilizationAccounts::Delete { index }) => {
            set::<B>(root, |_, civilizations| {
                let civilization = one(civilizations, at)?;
                let Some((name, _)) = civilization.accounts.get_index(index) else {
                    return Err(Error::NoItem { list: "accounts", index, count: civilization.accounts.len() });
                };
                if civilization.default.as_ref() == Some(name) {
                    return Err(Error::Default { what: "account", name: name.clone(), index, instead: B::DEFAULT_ACCOUNT });
                }
                civilization.accounts.shift_remove_index(index);
                Ok(())
            })
            .await
        }
    }
}

/// The civilization at `index` in the list's order, or [`Error::NoItem`]
/// where the list does not reach it.
fn one(civilizations: &mut IndexMap<String, Civilization>, index: usize) -> Result<&mut Civilization, Error> {
    let count = civilizations.len();
    match civilizations.get_index_mut(index) {
        Some((_, civilization)) => Ok(civilization),
        None => Err(Error::NoItem { list: "civilizations", index, count }),
    }
}

/// `diverge cli default get|set` and `diverge viewer default
/// get|set`: which civilization is dialled when none is named. It is kept
/// by name; here it is said by its index among the civilizations, as
/// `civilizations get` prints them:
///
/// - `get` prints `{"index":…,"name":"…"}`, or `null` where the
///   `default` names no civilization there is.
/// - `set` takes an index and writes that civilization's name as the
///   default. An index the list does not reach is refused,
///   [`Error::NoItem`].
pub async fn default<B: Book>(root: &Path, action: Chosen) -> Result<(), Error> {
    match action {
        Chosen::Get => {
            let mut config = read::<B>(root, B::WHICH).await?;
            let (default, civilizations) = config.book();
            let found = civilizations.get_index_of(default.as_str());
            line(&found.map(|index| serde_json::json!({"index": index, "name": default}))).await
        }
        Chosen::Set { index } => {
            set::<B>(root, |default, civilizations| {
                let Some((name, _)) = civilizations.get_index(index) else {
                    return Err(Error::NoItem { list: "civilizations", index, count: civilizations.len() });
                };
                *default = name.clone();
                Ok(())
            })
            .await
        }
    }
}

/// The settings read as their type, changed, and written whole. A
/// change that refuses writes nothing. Where the settings have a
/// program — the viewer's — its lock on the root is taken first and
/// kept until the write is done, and a lock that is held is the
/// program running, [`Error::Stop`]: see [`hold`].
async fn set<B: Book>(
    root: &Path,
    change: impl FnOnce(&mut String, &mut IndexMap<String, Civilization>) -> Result<(), Error>,
) -> Result<(), Error> {
    let held = match B::PROGRAM {
        Some(program) => Some(hold(root, program).await?),
        None => None,
    };
    let mut config = read::<B>(root, B::WHICH).await?;
    let (default, civilizations) = config.book();
    change(default, civilizations)?;
    let yaml = serde_yaml_ng::to_string(&config).map_err(document::Error::Serialize)?;
    document::write(root, B::WHICH, &yaml).await?;
    drop(held);
    Ok(())
}
