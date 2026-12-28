// Why a string is no link.

/** Which rule of `link` a string does not keep. */
export type LinkErrorKind = "scheme" | "family" | "parts" | "part" | "index" | "tab" | "no_such_tab";

/**
 * Why a string is no `Link`, by the rule of `link` it does not keep:
 * it does not begin with `diverge://` (rule 1); its first part is no
 * family (rule 3); its family is not followed by the parts that
 * family takes (rule 3); a part is empty, or is not written as rule 5
 * writes it; an index is not a decimal number written one way (rule
 * 5); its last part is no tab (rule 4); or its tab is one its kind
 * has not (rule 4). `value` is what was read — the family, the part,
 * the index, the tab — and, for
 * `no_such_tab`, `tab` is the tab its `value`, the family, has not.
 */
export class LinkError extends Error {
  /** Which. */
  readonly kind: LinkErrorKind;
  /** What was read: the family, the part, the index, or the tab; absent for `scheme`. */
  readonly value: string | undefined;
  /** For `no_such_tab`, the tab. */
  readonly tab: string | undefined;

  constructor(kind: LinkErrorKind, value?: string, tab?: string) {
    super(LinkError.#message(kind, value, tab));
    this.name = "LinkError";
    this.kind = kind;
    this.value = value;
    this.tab = tab;
  }

  static #message(kind: LinkErrorKind, value: string | undefined, tab: string | undefined): string {
    switch (kind) {
      case "scheme":
        return "a link begins with `diverge://`";
      case "family":
        return `\`${value}\` is no family a link names`;
      case "parts":
        return `a link to \`${value}\` does not have these parts`;
      case "part":
        return `\`${value}\` is not a part of a link as one is written`;
      case "index":
        return `\`${value}\` is not an index`;
      case "tab":
        return `\`${value}\` is no tab`;
      case "no_such_tab":
        return `nothing of \`${value}\` has a \`${tab}\` tab`;
    }
  }
}
