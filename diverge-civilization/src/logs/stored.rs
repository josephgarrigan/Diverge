//! An item as the database keeps it, and back.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// `item` as its row keeps it, beside its type. The rules, which are
/// those of the table — see `diverge.logs` in the store's schema:
///
/// 1. **Without its `type`**, which is a column of its own.
/// 2. **Without U+0000**, which the database reads in no JSON: each one,
///    in any string and in any member's name, is U+FFFD instead.
pub fn stored<I: Serialize>(item: &I) -> Result<Value, serde_json::Error> {
    let mut value = serde_json::to_value(item)?;
    if let Value::Object(members) = &mut value {
        members.remove("type");
    }
    Ok(cleaned(value))
}

/// The item of the type `kind` that `kept` is the text of: what
/// [`stored`] made of it, its `type` first among its members again.
pub fn restored<I: DeserializeOwned>(kind: &str, kept: &str) -> Result<I, serde_json::Error> {
    // The text of a JSON object, so it begins with a brace; and `kind`
    // is one of the database's own names for a type, so it needs no
    // escape.
    let members = kept.trim_start().trim_start_matches('{').trim_start();
    let comma = if members.starts_with('}') { "" } else { "," };
    serde_json::from_str(&format!("{{\"type\":\"{kind}\"{comma}{members}"))
}

/// Rule 2 of [`stored`].
fn cleaned(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(clean(text)),
        Value::Array(values) => Value::Array(values.into_iter().map(cleaned).collect()),
        Value::Object(members) => Value::Object(members.into_iter().map(|(name, value)| (clean(name), cleaned(value))).collect()),
        other => other,
    }
}

/// `text` with every U+0000 as U+FFFD.
fn clean(text: String) -> String {
    if text.contains('\0') { text.replace('\0', "\u{FFFD}") } else { text }
}
