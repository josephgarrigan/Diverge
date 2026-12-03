//! What the corpus tool takes as its arguments.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The arguments a corpus is made with.
///
/// One: the domain whose entries it keeps. The domain is not a label
/// the tool invents; it is the urn namespace the corpus admits under —
/// `urn:<collection>:<domain>:<name>`, the collection `kb` where the
/// arguments do not say otherwise — so a corpus of one domain cannot
/// silently hold another's. A determination is of the domain too, and
/// one of another is refused.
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
/// nine — and reading a corpus is not the same authority as writing to
/// it. These lists narrow the writing half, inside the tool, on the
/// attested caller:
///
/// - `admit_callers` — who may append a revision;
/// - `determine_callers` — who may append a receipt;
/// - `roles` — who may take which role in the story machine.
///
/// A pattern is an attested caller label — `agent:<template>#<index>`,
/// `tool:<template>#<index>`, `tool:dependency:<template>` or
/// `client:<subject>` — with `*` standing for any run of characters:
/// `["agent:*"]` is every agent of the daemon that declared the corpus,
/// `["client:captain"]` one person. **A list left absent names nobody**:
/// authority is stated or it is not held, and a corpus that forgot to say
/// who may write refuses every writer rather than admitting them all. A
/// read is never narrowed: a read-only caller given `get`, `revisions`
/// and `determination` cannot write by being admitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
    /// The domain a corpus keeps: the urn namespace its entries are
    /// under. Lower-case letters, digits and single hyphens: `research`,
    /// `specs`, `epics`.
    pub domain: String,
    /// The urn collection a corpus keeps: the second segment of every
    /// urn it admits. `kb` unless the corpus is of another collection —
    /// the estate's task ledger keeps `urn:tm:task:sm-101`, so its
    /// corpus reads collection `tm`, domain `task`.
    #[serde(default = "collection_default")]
    pub collection: String,
    /// Who may `admit`, as attested caller patterns. Absent, no caller:
    /// a write is named or it is not permitted.
    #[serde(default)]
    pub admit_callers: Vec<String>,
    /// Who may `determine`, as attested caller patterns. Absent, no
    /// caller: a write is named or it is not permitted.
    #[serde(default)]
    pub determine_callers: Vec<String>,
    /// Who may take which role, as attested caller patterns. A story
    /// transition names the role it takes, so the machine is data and the
    /// authority is here: `{"conductor": ["agent:conductor#*"]}`. Absent,
    /// no role is taken and no transition is made.
    #[serde(default)]
    pub roles: BTreeMap<String, Vec<String>>,
}

/// The collection a corpus keeps where the arguments do not say: the
/// knowledge corpora's.
fn collection_default() -> String {
    "kb".to_string()
}

impl Arguments {
    /// Why these arguments are not a corpus, or nothing.
    pub fn checked(&self) -> Result<(), String> {
        name_of("the domain", &self.domain)?;
        name_of("the collection", &self.collection)?;
        for (list, patterns) in [("admit_callers", &self.admit_callers), ("determine_callers", &self.determine_callers)] {
            patterns_checked(list, patterns)?;
        }
        for (role, patterns) in &self.roles {
            name_of(&format!("the role {role:?}"), role)?;
            patterns_checked(&format!("roles.{role}"), patterns)?;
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

    /// Whether the caller holds a role. A role the arguments do not name
    /// is held by nobody: authority is stated, never assumed.
    pub fn holds(&self, role: &str, who: &str) -> bool {
        match self.roles.get(role) {
            Some(patterns) => permitted(patterns, who),
            None => false,
        }
    }

    /// Whether the arguments name any role at all.
    pub fn names_roles(&self) -> bool {
        !self.roles.is_empty()
    }

    /// The urn form this corpus admits, for saying what it refused.
    pub fn urn_form(&self) -> String {
        format!("urn:{}:{}:<name>", self.collection, self.domain)
    }
}

/// A domain, a collection or a role, held to one vocabulary: lower-case
/// letters, digits and single hyphens, not starting or ending with one.
fn name_of(what: &str, value: &str) -> Result<(), String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{what} is empty: a corpus keeps one, and it is named"));
    }
    if value.len() > 64 {
        return Err(format!("{what} is {} characters, more than 64", value.len()));
    }
    let mut previous_dash = true;
    for character in value.chars() {
        match character {
            'a'..='z' | '0'..='9' => previous_dash = false,
            '-' if !previous_dash => previous_dash = true,
            '-' => return Err(format!("{what} has two hyphens together: {value}")),
            other => return Err(format!("{what} holds {other}, which is not a lower-case letter, a digit or a hyphen")),
        }
    }
    if previous_dash {
        return Err(format!("{what} ends with a hyphen: {value}"));
    }
    Ok(())
}

/// A list of caller patterns is not empty in its members and holds no
/// whitespace: a caller label has none.
fn patterns_checked(list: &str, patterns: &[String]) -> Result<(), String> {
    for pattern in patterns {
        if pattern.trim().is_empty() {
            return Err(format!("{list} holds an empty pattern: a caller is named, or not listed"));
        }
        if pattern.chars().any(char::is_whitespace) {
            return Err(format!("{list} holds {pattern:?}, which has whitespace: a caller label has none"));
        }
    }
    Ok(())
}

/// Whether a caller is named by a list: `*` stands for any run of
/// characters, and a pattern with no `*` is that caller exactly. An empty
/// list names nobody — every write is fail-closed, so a corpus that does
/// not say who may write refuses to be written to.
fn permitted(patterns: &[String], who: &str) -> bool {
    !patterns.is_empty() && patterns.iter().any(|pattern| named(pattern, who))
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
        Arguments {
            domain: domain.to_string(),
            collection: "kb".to_string(),
            admit_callers: admit.iter().map(|pattern| pattern.to_string()).collect(),
            determine_callers: determine.iter().map(|pattern| pattern.to_string()).collect(),
            roles: Default::default(),
        }
    }

    fn ledger(roles: &[(&str, &[&str])]) -> Arguments {
        Arguments {
            domain: "task".to_string(),
            collection: "tm".to_string(),
            admit_callers: vec!["agent:*".to_string()],
            determine_callers: vec![],
            roles: roles.iter().map(|(role, patterns)| (role.to_string(), patterns.iter().map(|pattern| pattern.to_string()).collect())).collect(),
        }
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

    /// An absent list names nobody: authority is stated or it is not held,
    /// so a corpus that forgot to say who may write refuses every writer.
    /// A named list is exactly what it names, and the two lists are their
    /// own.
    #[test]
    fn a_list_that_names_nobody_permits_nobody() {
        let silent = corpus("research", &[], &[]);
        assert!(!silent.may_admit("agent:anyone#0"), "no admit_callers, no admitting");
        assert!(!silent.may_determine("client:somebody"), "no determine_callers, no determining");
        let closed = corpus("research", &["client:captain"], &["agent:*"]);
        assert!(closed.may_admit("client:captain"));
        assert!(!closed.may_admit("client:someone-else"));
        assert!(closed.may_determine("agent:template-a#3"), "the other list is its own");
        assert!(!closed.may_determine("client:captain"), "and it does not leak into this one");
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

    /// The collection is the urn's second segment, held to the same
    /// vocabulary as the domain: `urn:tm:task:sm-101` is a corpus of
    /// collection `tm` and domain `task`.
    #[test]
    fn a_collection_is_named_like_a_domain() {
        assert!(ledger(&[]).checked().is_ok());
        for collection in ["", "TM", "tm_", "tm--task"] {
            let mut arguments = ledger(&[]);
            arguments.collection = collection.to_string();
            assert!(arguments.checked().is_err(), "{collection:?} should be refused");
        }
        assert_eq!(ledger(&[]).urn_form(), "urn:tm:task:<name>");
    }

    /// A role is held by the callers its patterns name, and by nobody
    /// where the arguments name no role at all.
    #[test]
    fn a_role_is_held_only_by_the_callers_it_names() {
        let arguments = ledger(&[("conductor", &["agent:conductor#*"]), ("worker", &["agent:worker#*"])]);
        assert!(arguments.holds("conductor", "agent:conductor#2"));
        assert!(!arguments.holds("conductor", "agent:worker#2"));
        assert!(!arguments.holds("reviewer", "agent:reviewer#1"), "an unnamed role is held by nobody");
        assert!(arguments.names_roles());
        assert!(!corpus("research", &[], &[]).names_roles());
    }

    /// A role name that is not a name is refused, and so is a role whose
    /// pattern is not a caller label.
    #[test]
    fn a_role_that_is_not_a_name_is_refused() {
        assert!(ledger(&[("Conductor", &["agent:*"])]).checked().is_err());
        assert!(ledger(&[("conductor", &[""])]).checked().is_err());
    }
}
