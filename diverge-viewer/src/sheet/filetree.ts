// Reading one entity's files: a container's tree, watched live.

import { civilization, shared } from "@diverge/sdk";
import { handle, type Route, relayed } from "../lib/wire";
import { refused, unanswered } from "../lib/words";
import type { Files } from "../world/model";
import type { Following } from "./log";

/** The tree as it stands: the fold every frame goes into. */
export type Root = shared.filetree.response.Root;

/** A frame of a container's watch, as the two families answer it alike. */
type Watched = civilization.endpoints.agents.filetree.server.response.Frame;

/** Open a container's watch, by the family the entity is of, on the civilization `route` reaches. */
function open(files: Files, route: Route) {
  if ("agent" in files) return civilization.endpoints.agents.filetree.client.execute(handle, { agent: files.agent, ...relayed(route) });
  return civilization.endpoints.tools.filetree.client.execute(handle, { tool: files.tool, ...relayed(route) });
}

/**
 * Read `files`, on the civilization `route` reaches.
 *
 * The rules:
 *
 * 1. A container's — an agent's or a tool's — is
 *    watched (its `filetree`): every frame is folded into one root, and
 *    `changed` is told the root and the paths the frame named
 *    (`inserted` and `modified`; a `snapshot` or a `removed` names
 *    none).
 * 2. `not_found`, `unauthorized`, `unauthorized_with_error`, `unauthorized_with_message`, an error, a
 *    watch that ends and a connection that fails each end the read,
 *    said once to `ended` in words, with whether it failed: a refusal,
 *    a read the civilization could not make, or
 *    an error failed; a container not there, or one that
 *    stopped, is a state, not a failure.
 * 3. `stop` cancels a watch, at once if it is open and as soon as it
 *    opens if not;
 *    after it, nothing more is told.
 * 4. The watch is served along `route` (`relayed`).
 */
export function readTree(files: Files, route: Route, changed: (root: Root, touched: string[][]) => void, ended: (why: string, failed: boolean) => void): Following {
  let stopped = false;
  let cancel: { cancel(): Promise<void> } | null = null;
  const fail = (error: unknown) => {
    if (!stopped) ended(error instanceof Error ? error.message : String(error), true);
  };
  void (async () => {
    try {
      // Rule 1.
      const [stream, c] = await open(files, route);
      cancel = c;
      if (stopped) {
        await c.cancel();
        return;
      }
      const root = new shared.filetree.response.Root();
      for await (const frame of stream as AsyncIterable<Watched>) {
        if (stopped) return;
        // Rule 2.
        if (frame === "not_found") return ended("not found", false);
        if (frame === "unauthorized") return ended("this account is not authorized to read the files", true);
        if ("unauthorized_with_error" in frame) return ended(unanswered(frame), true);
        if ("unauthorized_with_message" in frame) return ended(refused(frame), true);
        if ("error" in frame) return ended("the civilization could not read the files", true);
        const f = frame.filetree;
        root.update(f);
        changed(root, f.type === "inserted" || f.type === "modified" ? [f.path] : []);
      }
      // The container stopped, which ends its watch: the tree stays as it last was.
      if (!stopped) ended("the container stopped — this is its tree as it last was", false);
    } catch (error) {
      fail(error);
    }
  })();
  return {
    // Rule 3.
    stop() {
      stopped = true;
      void cancel?.cancel();
    },
  };
}
