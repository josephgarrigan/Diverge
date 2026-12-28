//! The tab a link opens.

/// One tab of a thing: rule 4 of [`link`](super).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    /// Its log.
    Logs,
    /// Its container's files.
    Filesystem,
    /// A shell in its container.
    Console,
    /// Its frontend.
    Frontend,
}

impl Tab {
    /// Every tab, in the order a client shows them.
    pub const ALL: [Tab; 4] = [Tab::Logs, Tab::Filesystem, Tab::Console, Tab::Frontend];

    /// The tab's word, as a link writes it.
    pub fn name(self) -> &'static str {
        match self {
            Tab::Logs => "logs",
            Tab::Filesystem => "filesystem",
            Tab::Console => "console",
            Tab::Frontend => "frontend",
        }
    }

    /// The tab a word names, or `None` for a word that is none of the
    /// four.
    pub fn named(name: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|tab| tab.name() == name)
    }
}
