//! Whether some tool is made from a template, or an agent template lists
//! it.

use std::collections::HashSet;

use crate::store::tools_templates::Record;

/// Whether some tool of the civilization's is made from the template, or
/// some agent template lists it, given the ids of every one so held —
/// [`in_use::tools_templates`](crate::store::in_use::tools_templates),
/// loaded once per request.
pub fn in_use(held: &HashSet<String>, record: &Record) -> bool {
    held.contains(&record.id)
}
