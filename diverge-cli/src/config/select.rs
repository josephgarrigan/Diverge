//! Which civilization, and which account of it.

use super::{Account, Config, Civilization, Error};

/// The civilization and the account a run is: what the command line named,
/// else the document's defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selected<'a> {
    /// The civilization's name in the document.
    pub civilization_name: &'a str,
    /// The civilization.
    pub civilization: &'a Civilization,
    /// The account's name under the civilization.
    pub account_name: &'a str,
    /// The account.
    pub account: &'a Account,
}

/// The civilization `civilization` names, else the document's default, and the
/// account `account` names under it, else the civilization's default. A
/// name the document does not have is [`Error::NoCivilization`] or
/// [`Error::NoAccount`]; no account named, and none the civilization's
/// default, is [`Error::NoDefaultAccount`].
pub fn select<'a>(
    config: &'a Config,
    civilization: Option<&'a str>,
    account: Option<&'a str>,
) -> Result<Selected<'a>, Error> {
    let (civilization_name, civilization) = self::civilization(config, civilization)?;
    let Some(account_name) = account.or(civilization.default.as_deref()) else {
        return Err(Error::NoDefaultAccount(civilization_name.to_string()));
    };
    let Some(account) = civilization.accounts.get(account_name) else {
        return Err(Error::NoAccount {
            civilization: civilization_name.to_string(),
            account: account_name.to_string(),
        });
    };
    Ok(Selected {
        civilization_name,
        civilization,
        account_name,
        account,
    })
}

/// The civilization `civilization` names, else the document's default, by name,
/// with no account chosen: [`Error::NoCivilization`] for a name the document
/// does not have.
pub fn civilization<'a>(
    config: &'a Config,
    civilization: Option<&'a str>,
) -> Result<(&'a str, &'a Civilization), Error> {
    let name = civilization.unwrap_or(&config.default);
    match config.civilizations.get(name) {
        Some(found) => Ok((name, found)),
        None => Err(Error::NoCivilization(name.to_string())),
    }
}
