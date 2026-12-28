// Everything a caller answers a running container with, in one
// value.

import type { Civilization } from "./civilization.js";
import type { McpServer } from "./mcp_server.js";
import type { OciStore } from "./oci_store.js";
import type { PostgresDialer } from "./postgres_dialer.js";
import type { Registrar } from "./registrar.js";

/**
 * The five things a provider opens channels back into a caller for
 * while a container runs, assembled once.
 *
 * A run's `execute` takes one of these and answers every
 * server-opened channel through it: the image's pieces from `oci`,
 * the container's registration — its dependencies deployed, its
 * permissions held — from `registrar`, the container's database
 * connections through `postgres`, its civilization connection through
 * `civilization`, and its tool calls through `mcp`. Every ask is answered on its own, as it comes:
 * answers may be given in any order, and an agent making several
 * calls at once is the ordinary case. A caller that serves nothing of
 * a kind implements that interface as the empty answer: `undefined`,
 * a denial, an empty iterable, an error.
 */
export interface Answerers {
  /** Whether the caller holds an image, and under what name, its manifests and blobs, and the proof that it holds it. */
  readonly oci: OciStore;
  /** The container's registration: its dependencies run, its permissions held. */
  readonly registrar: Registrar;
  /** The database the container dials. */
  readonly postgres: PostgresDialer;
  /** The messages of the container's civilization connection. */
  readonly civilization: Civilization;
  /** The MCP servers the container calls. */
  readonly mcp: McpServer;
}
