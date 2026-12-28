//! One tool template, as the store holds it.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::tools::templates::list::server::response::Listed;
use diverge_sdk::civilization::endpoints::tools::templates::{Shown, Template};

/// A live tool template row: the template whole, its id, its tags,
/// and who first made it.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The id: the template's hash.
    pub id: String,
    /// The template, as it was handed in.
    pub template: Template,
    /// Its tags, sorted bytewise.
    pub tags: Vec<String>,
    /// When the first create made it.
    pub created: DateTime<Utc>,
    /// Who first made it.
    pub creator: Creator,
}

impl Record {
    /// The template as a list reports it, with its arguments only
    /// where `arguments` says the caller asked for them and may see
    /// them.
    pub fn report(&self, arguments: bool) -> Listed {
        Listed {
            id: self.id.clone(),
            created: self.created,
            creator: self.creator.clone(),
            tags: self.tags.clone(),
            template: Shown::of(&self.template, arguments),
        }
    }
}
