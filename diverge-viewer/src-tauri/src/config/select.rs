//! Which civilization, and which account of it.

use super::{Account, Config, Civilization, Error};

/// The civilization and the account a start is: what its arguments named,
/// else the defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    /// The civilization's name, which the window's title shows.
    pub civilization_name: String,
    /// The civilization.
    pub civilization: Civilization,
    /// The account.
    pub account: Account,
}

/// The civilization `civilization` names, else the default civilization, and the
/// account `account` names under it, else the civilization's default
/// account — as the CLI chooses for a `run`. A name the settings do
/// not have is [`Error::NoCivilization`] or [`Error::NoAccount`]; no
/// account named, and none the civilization's default, is
/// [`Error::NoDefaultAccount`].
pub fn select(config: &Config, civilization: Option<&str>, account: Option<&str>) -> Result<Selected, Error> {
    let civilization_name = civilization.unwrap_or(&config.default);
    let Some(civilization) = config.civilizations.get(civilization_name) else {
        return Err(Error::NoCivilization(civilization_name.to_string()));
    };
    let Some(account_name) = account.or(civilization.default.as_deref()) else {
        return Err(Error::NoDefaultAccount(civilization_name.to_string()));
    };
    let Some(account) = civilization.accounts.get(account_name) else {
        return Err(Error::NoAccount { civilization: civilization_name.to_string(), account: account_name.to_string() });
    };
    Ok(Selected { civilization_name: civilization_name.to_string(), civilization: civilization.clone(), account: account.clone() })
}
