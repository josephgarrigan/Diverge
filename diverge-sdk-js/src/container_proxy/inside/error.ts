// What can go wrong between a program and the proxy.

/** Which link failed. */
export type ErrorKind = "mcp_connect" | "mcp_service" | "civilization_dial" | "autonomous" | "autonomous_refused";

const MESSAGES: Record<ErrorKind, string> = {
  mcp_connect: "connecting to the proxy's MCP server failed",
  mcp_service: "an MCP exchange with the proxy failed",
  civilization_dial: "dialing the proxy's civilization failed",
  autonomous: "asking the proxy for a run of the program's own failed",
  autonomous_refused: "the proxy refused a run of the program's own",
};

/**
 * A failure of the client's own link to the proxy. What a tool SAID is
 * never here: the proxy turns a tool's refusal into a result the
 * program reads. Kinds are named for the feature they belong to, so a
 * program handling one knows which connection it was:
 *
 * - `mcp_connect`: dialing or initializing the MCP session failed.
 * - `mcp_service`: an MCP exchange could not be carried — the session
 *   is gone, the proxy answered something this end could not read, or
 *   it answered with a JSON-RPC error, which is the `cause`.
 * - `civilization_dial`: dialing the proxy's `/civilization` failed: the socket,
 *   or the upgrade.
 * - `autonomous`: asking the proxy for a run of the program's own
 *   could not be carried: see `Client.autonomous`.
 * - `autonomous_refused`: the proxy refused a run of the program's
 *   own, with `status`: `404` in a tool container.
 */
export class Error extends globalThis.Error {
  /** Which. */
  readonly kind: ErrorKind;
  /** The status the proxy answered with: `autonomous_refused`'s alone, `undefined` for every other kind. */
  readonly status: number | undefined;

  constructor(kind: ErrorKind, cause?: unknown, status?: number) {
    super(status === undefined ? MESSAGES[kind] : `${MESSAGES[kind]}: ${status}`, cause === undefined ? undefined : { cause });
    this.name = "Error";
    this.kind = kind;
    this.status = status;
  }
}
