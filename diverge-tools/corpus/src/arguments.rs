//! What the corpus tool takes as its arguments.

use serde::{Deserialize, Serialize};

/// The arguments a corpus is made with.
///
/// One: the domain whose entries it keeps. The domain is not a label
/// the tool invents; it is the urn namespace the corpus admits under —
/// `urn:kb:<domain>:<name>` — so a corpus of one domain cannot silently
/// hold another's.
///
/// # How it runs
///
/// As a standalone tool of the `template` scope: one corpus serves
/// every agent that declares it, which is the point — a place or a
/// corpus that each agent kept privately would answer a different
/// question for each of them.
///
/// # What it holds
///
/// Two families, one discipline. An **entry** is a urn and its
/// revisions: `admit` appends one, and the head is where the entry
/// stands now. A **determination** is what may happen, and every change
/// of answer is a receipt — never an edit, never a delete. Both chains
/// link each row to the one before it by hash, so a rewrite is visible
/// even to whoever owns the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
    /// The domain a corpus keeps: the urn namespace its entries are
    /// under. Lower-case letters, digits and single hyphens: `research`,
    /// `specs`, `epics`.
    pub domain: String,
}

impl Arguments {
    /// Why these arguments are not a corpus, or nothing.
    pub fn checked(&self) -> Result<(), String> {
        let domain = self.domain.trim();
        if domain.is_empty() {
            return Err("the domain is empty: a corpus keeps one domain, and it is named".to_string());
        }
        if domain.len() > 64 {
            return Err(format!("the domain is {} characters, more than 64", domain.len()));
        }
        let mut previous_dash = true;
        for character in domain.chars() {
            match character {
                'a'..='z' | '0'..='9' => previous_dash = false,
                '-' if !previous_dash => previous_dash = true,
                '-' => return Err(format!("the domain has two hyphens together: {domain}")),
                other => return Err(format!("the domain holds {other}, which is not a lower-case letter, a digit or a hyphen")),
            }
        }
        if previous_dash {
            return Err(format!("the domain ends with a hyphen: {domain}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A domain of the shape the registry uses is a corpus.
    #[test]
    fn a_plain_domain_is_accepted() {
        for domain in ["research", "specs", "epics"] {
            assert!(Arguments { domain: domain.to_string() }.checked().is_ok(), "{domain} should be accepted");
        }
    }

    /// Everything that is not a domain is refused, and said why.
    #[test]
    fn everything_else_is_refused() {
        for domain in ["", " ", "KB-Research", "kb_research", "kb--research", "-kb", "kb-", "kb research"] {
            assert!(Arguments { domain: domain.to_string() }.checked().is_err(), "{domain:?} should be refused");
        }
    }

    /// A member the type does not have does not decode, so a
    /// misspelled setting is never silently ignored.
    #[test]
    fn an_unknown_member_does_not_decode() {
        assert!(serde_json::from_value::<Arguments>(serde_json::json!({ "domain": "research", "colour": "blue" })).is_err());
    }
}
