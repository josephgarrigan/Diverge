//! The request, made.

use serde::{Deserialize, Serialize};

use crate::civilization::endpoints::requests::RequestId;

/// The request exists: the parties it is made of list it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Created {
    /// What it is known by, drawn at random by the civilization: what each
    /// party lists it under, and answers it by.
    pub id: RequestId,
}
