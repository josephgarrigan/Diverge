//! Why a tool call did not do what it was asked.

use std::fmt;

/// A tool call's failure, said to the calling agent as the tool's error
/// result: the request was the corpus's to serve, and the agent should
/// read why it was not done.
#[derive(Debug)]
pub enum Failure {
    /// The tool's parameters are not what it takes.
    Parameters(String),
    /// The corpus holds no entry by this urn, or no determination for
    /// this subject.
    NoEntry(String),
    /// The daemon attested no caller this tool can read: a receipt
    /// names who acted, and a request that names itself is nobody.
    NoCaller,
    /// The caller may reach the tool but not write to it: the corpus's
    /// arguments name who may admit and who may determine, and this
    /// caller is not among them.
    Forbidden(String),
    /// The database could not be reached, or refused a statement.
    Store(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Parameters(why) => write!(f, "the parameters are not what this tool takes: {why}"),
            Failure::NoEntry(what) => write!(f, "the corpus holds no {what}"),
            Failure::NoCaller => write!(f, "the daemon attested no caller for this request, so there is no one to record"),
            Failure::Forbidden(why) => write!(f, "{why}"),
            Failure::Store(why) => write!(f, "the corpus could not be read or written: {why}"),
        }
    }
}

impl std::error::Error for Failure {}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        Failure::Store(error.to_string())
    }
}
