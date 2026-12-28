// Why a patch could not be applied.

/**
 * Why one operation failed: the pointer is not one — no leading `/`,
 * or an escape that is neither `~0` nor `~1`; nothing is at the path,
 * and the operation needs something there; a token names a place in
 * a list that is not an index of it — not a number, past its end, or
 * `-` where only an `add` may say it; the path goes into something
 * that is neither an object nor a list; what is at the path is not
 * the value tested for; a `move` would put a value inside itself; or
 * the whole document cannot be removed or moved.
 */
export type Kind =
  | { readonly kind: "pointer"; readonly path: string }
  | { readonly kind: "missing"; readonly path: string }
  | { readonly kind: "index"; readonly path: string }
  | { readonly kind: "container"; readonly path: string }
  | { readonly kind: "test"; readonly path: string }
  | { readonly kind: "descendant"; readonly from: string; readonly path: string }
  | { readonly kind: "root" };

/** A `Kind` in words. */
function describe(kind: Kind): string {
  switch (kind.kind) {
    case "pointer":
      return `\`${kind.path}\` is not a JSON pointer`;
    case "missing":
      return `nothing is at \`${kind.path}\``;
    case "container":
      return `\`${kind.path}\` goes into something that is neither an object nor a list`;
    case "index":
      return `\`${kind.path}\` names no index of the list`;
    case "test":
      return `what is at \`${kind.path}\` is not the value tested for`;
    case "descendant":
      return `\`${kind.from}\` cannot be moved into \`${kind.path}\`, which is inside it`;
    case "root":
      return "the whole document cannot be removed or moved";
  }
}

/**
 * The operation that failed, by its place in the patch, and why.
 * Nothing was applied.
 */
export class Error extends globalThis.Error {
  /** Which operation, counted from `0`. */
  readonly index: number;
  /** Its name, as `op` spells it. */
  readonly operation: string;
  /** Why. */
  readonly kind: Kind;

  constructor(index: number, operation: string, kind: Kind) {
    super(`#${index} ${operation}: ${describe(kind)}`);
    this.name = "PatchError";
    this.index = index;
    this.operation = operation;
    this.kind = kind;
  }
}
