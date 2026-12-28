// The prefix a tool's MCP tools are merged under.

/**
 * The separator between a prefix and the name the tool itself knows:
 * the one character a prefix never holds.
 */
export const SEPARATOR = "_";

/**
 * A tool server's own name — its `serverInfo.name`, as it answered
 * `server/discover` or `initialize` — folded to the prefix its tools
 * are merged under in an agent's list; `null` for a name with nothing
 * left, which names no tool. Its resources are merged as the server
 * gave them, under no prefix, and no prompt is merged.
 *
 * The rules:
 *
 * 1. **Lowercase.** Every ASCII letter is made lowercase.
 * 2. **`[a-z0-9]` is kept; anything else is `-`.** The `SEPARATOR`
 *    among them, so a prefix never holds it and an exposed name
 *    splits at its first.
 * 3. **A run of `-` is one, and none leads or trails.**
 * 4. **Nothing left is no prefix.** There is no name stood in for it:
 *    a server that names itself by nothing a prefix keeps is refused
 *    where its name is first read.
 *
 * Two tools whose names fold alike are told apart by the caller that
 * merges them: the first keeps the prefix, and each one after takes
 * `<prefix>-2`, `<prefix>-3`, in the order they were given to the
 * agent.
 */
export function fold(name: string): string | null {
  let folded = "";
  let dash = true;
  for (const character of name) {
    const code = character.charCodeAt(0);
    // An ASCII letter made lowercase; every other character as it is.
    const lower = character.length === 1 && code >= 0x41 && code <= 0x5a ? String.fromCharCode(code + 0x20) : character;
    if (/^[a-z0-9]$/.test(lower)) {
      folded += lower;
      dash = false;
    } else if (!dash) {
      folded += "-";
      dash = true;
    }
  }
  folded = folded.replace(/-+$/, "");
  return folded.length === 0 ? null : folded;
}

/** The exposed name of a tool's MCP tool: `<prefix>_<name>`. */
export function exposed(prefix: string, name: string): string {
  return `${prefix}${SEPARATOR}${name}`;
}

/**
 * An exposed name split at its first separator: the prefix, and the
 * name the tool itself knows. `null` for a name with no separator.
 */
export function split(exposed: string): [prefix: string, name: string] | null {
  const at = exposed.indexOf(SEPARATOR);
  return at === -1 ? null : [exposed.slice(0, at), exposed.slice(at + SEPARATOR.length)];
}
