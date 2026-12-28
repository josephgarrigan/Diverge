//! What the civilization says it is.

use serde::{Deserialize, Serialize};

/// What the civilization says it is: its version.
///
/// ```json
/// {"version":"1.1.2"}
/// ```
///
/// A member this version does not know is ignored, so a newer civilization's
/// answer is read rather than refused.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Info {
    /// The civilization's version, `MAJOR.MINOR.PATCH`: the revision of the
    /// protocol it speaks.
    pub version: String,
}
