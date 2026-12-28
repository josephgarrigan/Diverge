//! A link, written and read.

use std::fmt;
use std::str::FromStr;

use crate::shared::Identity;

use super::{Agent, LinkError, PREFIX, Tab, Target, part};

/// One tab of one thing: see [`link`](super) for the rules. Its
/// `Display` writes the one spelling a link has, and its `FromStr`
/// reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    /// The thing.
    pub target: Target,
    /// The tab of it.
    pub tab: Tab,
}

impl Link {
    /// The link to the tab of the thing, or `None` where a thing of
    /// that kind has no such tab: rule 4.
    pub fn new(target: Target, tab: Tab) -> Option<Link> {
        target.has(tab).then_some(Link { target, tab })
    }
}

impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{PREFIX}{}/", self.target.family())?;
        match &self.target {
            Target::Account(identity) => {
                part::write(f, &identity.issuer)?;
                f.write_str("/")?;
                part::write(f, &identity.subject)?;
            }
            Target::Agent(agent) => {
                part::write(f, &agent.template)?;
                write!(f, "/{}", agent.index)?;
            }
            Target::Tool { template, agent } => {
                part::write(f, template)?;
                if let Some(agent) = agent {
                    f.write_str("/")?;
                    part::write(f, &agent.template)?;
                    write!(f, "/{}", agent.index)?;
                }
            }
        }
        write!(f, "/{}", self.tab.name())
    }
}

impl FromStr for Link {
    type Err = LinkError;

    fn from_str(written: &str) -> Result<Link, LinkError> {
        let rest = written.strip_prefix(PREFIX).ok_or(LinkError::Scheme)?;
        let parts: Vec<&str> = rest.split('/').collect();
        let (family, named, tab) = match parts.as_slice() {
            [family, named @ .., tab] => (*family, named, *tab),
            _ => return Err(LinkError::Family(rest.to_string())),
        };
        let (family, target) = match family {
            "accounts" => {
                let [issuer, subject] = named else {
                    return Err(LinkError::Parts("accounts"));
                };
                let identity = Identity {
                    issuer: part::read(issuer)?,
                    subject: part::read(subject)?,
                };
                ("accounts", Target::Account(identity))
            }
            "agents" => {
                let [template, index] = named else {
                    return Err(LinkError::Parts("agents"));
                };
                let agent = Agent {
                    template: part::read(template)?,
                    index: part::index(index)?,
                };
                ("agents", Target::Agent(agent))
            }
            "tools" => {
                let (template, agent) = match named {
                    [template] => (template, None),
                    [template, agent, index] => {
                        let agent = Agent {
                            template: part::read(agent)?,
                            index: part::index(index)?,
                        };
                        (template, Some(agent))
                    }
                    _ => return Err(LinkError::Parts("tools")),
                };
                let target = Target::Tool {
                    template: part::read(template)?,
                    agent,
                };
                ("tools", target)
            }
            other => return Err(LinkError::Family(other.to_string())),
        };
        let tab = Tab::named(tab).ok_or_else(|| LinkError::Tab(tab.to_string()))?;
        if !target.has(tab) {
            return Err(LinkError::NoSuchTab { family, tab: tab.name() });
        }
        Ok(Link { target, tab })
    }
}
