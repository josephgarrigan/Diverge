//! What the corpus tool takes as its arguments.

use serde::{Deserialize, Serialize};

/// The arguments a corpus is made with.
///
/// One: the domain whose entries it keeps. The domain is not a label
/// the tool invents; it is the urn namespace the corpus admits under —
/// `urn:kb:<domain>:<name>` — so a corpus of one domain cannot silently
/// hold another's. A determination is of the domain too, and one of
/// another is refused.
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
///
/// # Who may write
///
/// The daemon judges *access*: whether an attested caller may reach this
/// tool at all, from the one grant this image's document declares. It has
/// no per-MCP-method grant, so a caller it admits may call any of the
/// five — and reading a corpus is not the same authority as writing to
/// it. These two lists narrow the writing half, inside the tool, on the
/// attested caller:
///
/// - `admit_callers` — who may append a revision;
/// - `determine_callers` — who may append a receipt.
///
/// A pattern is an attested caller label — `agent:<template>#<index>`,
/// `tool:<template>#<index>`, `tool:dependency:<template>` or
/// `client:<subject>` — with `*` standing for any run of characters:
/// `["agent:*"]` is every agent of the daemon that declared the corpus,
/// `["client:captain"]` one person. A list left absent permits every
/// caller the daemon lets reach the tool, which is the old behaviour. A
/// read is never narrowed: a read-only caller given `get`, `revisions`
/// and `determination` cannot write by being admitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
    /// The domain a corpus keeps: the urn namespace its entries are
    /// under. Lower-case letters, digits and single hyphens: `research`,
    /// `specs`, `epics`.
    pub domain: String,
    /// Who may `admit`, as attested caller patterns. Absent, every caller
    /// the daemon lets reach the tool.
    #[serde(default)]
    pub admit_callers: Vec<String>,
    /// Who may `determine`, as attested caller patterns. Absent, every
    /// caller the daemon lets reach the tool.
    #[serde(default)]
    pub determine_callers: Vec<String>,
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
        for (list, patterns) in [("admit_callers", &self.admit_callers), ("determine_callers", &self.determine_callers)] {
            for pattern in patterns {
                if pattern.trim().is_empty() {
                    return Err(format!("{list} holds an empty pattern: a caller is named, or not listed"));
                }
                if pattern.chars().any(char::is_whitespace) {
                    return Err(format!("{list} holds {pattern:?}, which has whitespace: a caller label has none"));
                }
            }
        }
        Ok(())
    }

    /// Whether the caller may append a revision.
    pub fn may_admit(&self, who: &str) -> bool {
        permitted(&self.admit_callers, who)
    }

    /// Whether the caller may append a receipt.
    pub fn may_determine(&self, who: &str) -> bool {
        permitted(&self.determine_callers, who)
    }
}

/// Whether a caller is named by a list: `*` stands for any run of
/// characters, and a pattern with no `*` is that caller exactly. An empty
/// list permits every caller the daemon lets reach the tool.
fn permitted(patterns: &[String], who: &str) -> bool {
    patterns.is_empty() || patterns.iter().any(|pattern| named(pattern, who))
}

/// One pattern against one caller label.
fn named(pattern: &str, who: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == who;
    }
    let mut rest = who;
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if index == 0 {
            match rest.strip_prefix(part) {
                Some(tail) => rest = tail,
                None => return false,
            }
        } else if index == parts.len() - 1 {
            return rest.len() >= part.len() && rest.ends_with(part);
        } else {
            match rest.find(part) {
                Some(at) => rest = &rest[at + part.len()..],
                None => return false,
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus(domain: &str, admit: &[&str], determine: &[&str]) -> Arguments {
        Arguments { domain: domain.to_string(), admit_callers: admit.iter().map(|pattern| pattern.to_string()).collect(), determine_callers: determine.iter().map(|pattern| pattern.to_string()).collect() }
    }

    /// A domain of the shape the registry uses is a corpus.
    #[test]
    fn a_plain_domain_is_accepted() {
        for domain in ["research", "specs", "epics"] {
            assert!(corpus(domain, &[], &[]).checked().is_ok(), "{domain} should be accepted");
        }
    }

    /// Everything that is not a domain is refused, and said why.
    #[test]
    fn everything_else_is_refused() {
        for domain in ["", " ", "KB-Research", "kb_research", "kb--research", "-kb", "kb-", "kb research"] {
            assert!(corpus(domain, &[], &[]).checked().is_err(), "{domain:?} should be refused");
        }
    }

    /// A member the type does not have does not decode, so a
    /// misspelled setting is never silently ignored.
    #[test]
    fn an_unknown_member_does_not_decode() {
        assert!(serde_json::from_value::<Arguments>(serde_json::json!({ "domain": "research", "colour": "blue" })).is_err());
    }

    /// An empty list is every caller the daemon admits; a named list is
    /// exactly what it names, and the two lists are their own.
    #[test]
    fn an_unlisted_caller_is_every_caller() {
        let open = corpus("research", &[], &[]);
        assert!(open.may_admit("agent:anyone#0") && open.may_admit("client:somebody"));
        let closed = corpus("research", &["client:captain"], &[]);
        assert!(closed.may_admit("client:captain"));
        assert!(!closed.may_admit("client:someone-else"));
        assert!(closed.may_determine("client:someone-else"), "the other list is its own");
    }

    /// A `*` is any run of characters, and a pattern with none is exact.
    #[test]
    fn a_star_is_a_run_and_nothing_else_is() {
        assert!(named("agent:*", "agent:template-a#3"));
        assert!(named("agent:*#3", "agent:template-a#3"));
        assert!(!named("agent:*#4", "agent:template-a#3"));
        assert!(named("*#3", "agent:template-a#3"));
        assert!(named("client:captain", "client:captain"));
        assert!(!named("client:captain", "client:captainn"));
        assert!(!named("client:captain", "client:Captain"));
        assert!(named("*", "tool:dependency:notes"));
    }

    /// A pattern that is empty or holds whitespace is not a caller label,
    /// and is refused before a registration lands.
    #[test]
    fn a_pattern_that_is_not_a_label_is_refused() {
        assert!(corpus("research", &[""], &[]).checked().is_err());
        assert!(corpus("research", &["agent:two words"], &[]).checked().is_err());
        assert!(corpus("research", &[], &[" "]).checked().is_err());
    }
}
