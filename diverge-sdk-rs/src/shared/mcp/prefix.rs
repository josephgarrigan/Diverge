//! The prefix a tool's MCP tools are merged under.

/// The separator between a prefix and the name the tool itself knows:
/// the one character a prefix never holds.
pub const SEPARATOR: char = '_';

/// A tool server's own name — its `serverInfo.name`, as it answered
/// `server/discover` or `initialize` — folded to the prefix its tools
/// are merged under in an agent's list; `None` for a name with nothing
/// left, which names no tool. Its resources are merged as the server
/// gave them, under no prefix, and no prompt is merged.
///
/// The rules:
///
/// 1. **Lowercase.** Every ASCII letter is made lowercase.
/// 2. **`[a-z0-9]` is kept; anything else is `-`.** The
///    [`SEPARATOR`] among them, so a prefix never holds it and an
///    exposed name splits at its first.
/// 3. **A run of `-` is one, and none leads or trails.**
/// 4. **Nothing left is no prefix.** There is no name stood in for it:
///    a server that names itself by nothing a prefix keeps is refused
///    where its name is first read.
///
/// Two tools whose names fold alike are told apart by the caller that
/// merges them: the first keeps the prefix, and each one after takes
/// `<prefix>-2`, `<prefix>-3`, in the order they were given to the
/// agent.
pub fn fold(name: &str) -> Option<String> {
    let mut folded = String::with_capacity(name.len());
    let mut dash = true;
    for character in name.chars() {
        let lower = character.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            folded.push(lower);
            dash = false;
        } else if !dash {
            folded.push('-');
            dash = true;
        }
    }
    let kept = folded.trim_end_matches('-').len();
    folded.truncate(kept);
    (!folded.is_empty()).then_some(folded)
}

/// The exposed name of a tool's MCP tool: `<prefix>_<name>`.
pub fn exposed(prefix: &str, name: &str) -> String {
    format!("{prefix}{SEPARATOR}{name}")
}

/// An exposed name split at its first separator: the prefix, and the
/// name the tool itself knows. `None` for a name with no separator.
pub fn split(exposed: &str) -> Option<(&str, &str)> {
    exposed.split_once(SEPARATOR)
}
