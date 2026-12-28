//! Why a string is no link.

use std::fmt;

/// Why a string is no [`Link`](super::Link), by the rule of
/// [`link`](super) it does not keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// It does not begin with `diverge://`: rule 1.
    Scheme,
    /// Its first part is no family: rule 3.
    Family(String),
    /// Its family is not followed by the parts that family takes:
    /// rule 3.
    Parts(&'static str),
    /// A part is empty, or is not written as rule 5 writes it.
    Part(String),
    /// An index is not a decimal number written one way: rule 5.
    Index(String),
    /// Its last part is no tab: rule 4.
    Tab(String),
    /// Its tab is one its kind has not: rule 4.
    NoSuchTab {
        /// The family.
        family: &'static str,
        /// The tab.
        tab: &'static str,
    },
}

impl fmt::Display for LinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LinkError::Scheme => write!(f, "a link begins with `diverge://`"),
            LinkError::Family(family) => write!(f, "`{family}` is no family a link names"),
            LinkError::Parts(family) => write!(f, "a link to `{family}` does not have these parts"),
            LinkError::Part(part) => write!(f, "`{part}` is not a part of a link as one is written"),
            LinkError::Index(index) => write!(f, "`{index}` is not an index"),
            LinkError::Tab(tab) => write!(f, "`{tab}` is no tab"),
            LinkError::NoSuchTab { family, tab } => write!(f, "nothing of `{family}` has a `{tab}` tab"),
        }
    }
}

impl std::error::Error for LinkError {}
