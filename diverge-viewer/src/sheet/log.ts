// Reading one log, an agent's or a tool's: following it from its last
// entries on, and reading a batch of the ones before.

import { civilization } from "@diverge/sdk";
import { handle, type Route, relayed } from "../lib/wire";
import { refused, unanswered } from "../lib/words";
import type { Subject } from "../world/model";

/** One entry of a log, in its subject's kind. */
export type Entry = civilization.endpoints.logs.Entry;

/** A log being followed, until `stop`. */
export type Following = { stop(): void };

/** Where a read begins and what it leaves out: the last so-many entries, of the kinds let through. */
export type Reach = { last: number } & civilization.endpoints.logs.list.client.request.Types;

/**
 * Follow `subject`'s log, on the civilization `route` reaches.
 *
 * The rules:
 *
 * 1. The log is asked with `watch` (the `logs list` read), of the
 *    civilization `route` reaches (`relayed`): the last entries `reach` asks
 *    for, in order, then every new one as it is kept, each handed to
 *    `entry`.
 * 2. `watch` — the history sent, the read now live — is told to
 *    `live`, once, and handed to nothing else.
 * 3. `unauthorized`, `unauthorized_with_error`, `unauthorized_with_message`, an error, a stream that ends and a connection that
 *    fails each end the following, said once to `ended` in words.
 * 4. `stop` cancels the scope, at once if it is open and as soon as it
 *    opens if not; after it, nothing more is handed on and `ended` is
 *    not called.
 */
export function follow(subject: Subject, route: Route, reach: Reach, entry: (entry: Entry) => void, ended: (why: string) => void, live: () => void): Following {
  let stopped = false;
  let cancel: { cancel(): Promise<void> } | null = null;
  void (async () => {
    try {
      // Rule 1.
      const [stream, c] = await civilization.endpoints.logs.list.client.execute(handle, { of: subject, watch: true, ...reach, ...relayed(route) });
      cancel = c;
      if (stopped) {
        await c.cancel();
        return;
      }
      for await (const frame of stream) {
        if (stopped) return;
        // Rule 2.
        if (frame === "watch") {
          live();
          continue;
        }
        // Rule 3.
        if (frame === "unauthorized") return ended("this account is not authorized to read the log");
        if ("unauthorized_with_error" in frame) return ended(unanswered(frame));
        if ("unauthorized_with_message" in frame) return ended(refused(frame));
        if ("error" in frame) return ended("the civilization could not read the log");
        entry(frame.item);
      }
      if (!stopped) ended("the log ended");
    } catch (error) {
      if (!stopped) ended(error instanceof Error ? error.message : String(error));
    }
  })();
  return {
    // Rule 4.
    stop() {
      stopped = true;
      void cancel?.cancel();
    },
  };
}

/**
 * One batch of `subject`'s log, on the civilization `route` reaches: the
 * last entries `reach` asks for at or before `to`, in the log's
 * order, once every one of them has come.
 *
 * The rules:
 *
 * 1. One read with no `watch`, of `last` and `logs_index_to` together:
 *    it ends by itself once what it holds is sent.
 * 2. It is whole or it throws: `unauthorized`, `unauthorized_with_error`, `unauthorized_with_message`, an error and a connection
 *    that fails are each thrown in words, and nothing is handed back.
 * 3. Fewer entries than `reach.last` is the start of the log reached.
 */
export async function older(subject: Subject, route: Route, to: number, reach: Reach): Promise<Entry[]> {
  // Rule 1.
  const [stream] = await civilization.endpoints.logs.list.client.execute(handle, { of: subject, logs_index_to: to, ...reach, ...relayed(route) });
  const entries: Entry[] = [];
  for await (const frame of stream) {
    if (frame === "watch") continue;
    // Rule 2.
    if (frame === "unauthorized") throw new Error("this account is not authorized to read the log");
    if ("unauthorized_with_error" in frame) throw new Error(unanswered(frame));
    if ("unauthorized_with_message" in frame) throw new Error(refused(frame));
    if ("error" in frame) throw new Error("the civilization could not read the log");
    entries.push(frame.item);
  }
  return entries;
}
