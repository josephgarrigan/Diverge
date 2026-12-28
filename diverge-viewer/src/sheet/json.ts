// A JSON value, shown so it reads: pretty, each line hanging under its
// own indent, strings that hold JSON opened up, and escaped newlines
// broken. The idea is the old viewer's `JsonBlock`.

/** How deep strings holding JSON are opened. */
const DEPTH = 4;

/** `value` with every string that holds a JSON object or array parsed, `depth` levels down. */
function opened(value: unknown, depth: number): unknown {
  if (depth <= 0) return value;
  if (typeof value === "string") {
    const t = value.trim();
    if ((t.startsWith("{") && t.endsWith("}")) || (t.startsWith("[") && t.endsWith("]"))) {
      try {
        return opened(JSON.parse(t), depth - 1);
      } catch {
        return value;
      }
    }
    return value;
  }
  if (Array.isArray(value)) return value.map((v) => opened(v, depth));
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, opened(v, depth)]));
  }
  return value;
}

/**
 * The pieces of a line of pretty-printed JSON that are coloured, each
 * tried in this order where the last ended: a key — a string a colon
 * follows; a string; a number; `true`, `false` or `null`; a mark — a
 * bracket, a comma or a colon. What lies between two pieces is space,
 * and is left as it is.
 */
const PIECES = /("(?:[^"\\]|\\.)*")(?=\s*:)|("(?:[^"\\]|\\.)*")|(-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|(true|false|null)|([{}[\],:])/g;

/** The class a piece wears, by its place among the groups of `PIECES`. */
const KINDS = ["key", "string", "number", "word", "mark"] as const;

/** Rule 4: an escaped newline or tab, shown as one. */
const shown = (text: string) => text.replaceAll("\\n", "\n").replaceAll("\\t", "    ");

/** Rule 5: `line` in its pieces, each a span of its kind, and what lies between them bare. */
function pieces(line: string): Node[] {
  const nodes: Node[] = [];
  let at = 0;
  for (const match of line.matchAll(PIECES)) {
    const index = match.index ?? at;
    if (index > at) nodes.push(document.createTextNode(shown(line.slice(at, index))));
    const span = document.createElement("span");
    span.className = KINDS[match.slice(1).findIndex((group) => group !== undefined)] ?? "mark";
    span.textContent = shown(match[0]);
    nodes.push(span);
    at = index + match[0].length;
  }
  if (at < line.length) nodes.push(document.createTextNode(shown(line.slice(at))));
  return nodes;
}

/**
 * A block showing `value`.
 *
 * The rules:
 *
 * 1. Strings holding a JSON object or array are parsed and shown as
 *    JSON, `DEPTH` levels down.
 * 2. The value is pretty-printed, two spaces an indent, one element a
 *    line.
 * 3. A line that wraps hangs two characters under its own indent.
 * 4. An escaped newline or tab inside a string is shown as one: the
 *    line breaks there, and the rest keeps the line's indent.
 * 5. Each line is drawn in its pieces (`PIECES`), each in a colour of
 *    the theme by its kind: a key, a string, a number, one of `true`,
 *    `false` and `null`, and a mark. Wherever it stands — the template
 *    tab, a card's arguments, a response, a message — it is coloured
 *    the same, but for where what holds it is red for having failed:
 *    there the whole block is that red, as the words beside it are.
 */
export function jsonBlock(value: unknown): HTMLElement {
  const block = document.createElement("div");
  block.className = "json";
  // Rules 1 and 2.
  const text = JSON.stringify(opened(value, DEPTH), null, 2) ?? String(value);
  for (const line of text.split("\n")) {
    const indent = line.length - line.trimStart().length;
    const row = document.createElement("div");
    // Rule 3.
    row.style.paddingLeft = `${indent + 2}ch`;
    row.style.textIndent = "-2ch";
    // Rules 4 and 5.
    row.append(...pieces(line.trimStart()));
    block.append(row);
  }
  return block;
}
