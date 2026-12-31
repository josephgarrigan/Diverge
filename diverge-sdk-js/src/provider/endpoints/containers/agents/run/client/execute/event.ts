// One thing the agent's main stream says: a chunk, or the proxy's
// word that a loop began or ended.

import type { AgenticLoopChunk } from "../../server/response/chunk.js";

/**
 * What a reader of an agent's conversation gets, one at a time: the
 * four things the main stream carries after its opening, as the
 * response `Frame` carries them — a chunk the agent produced, or the
 * proxy's own `active` before a loop's first chunk and `inactive`
 * after its last, and `too_large` in the place of a chunk that was not
 * sent.
 *
 * One type for both layers: the provider reads it off the proxy's
 * begin stream, and the caller reads it off the run's, so a relay
 * between the two is a match with four arms and no translation.
 */
export type Event =
  /** One chunk of the agent's conversation, within a loop. */
  | { readonly chunk: AgenticLoopChunk }
  /** A loop began: every chunk until the matching `inactive` is this loop's. */
  | "active"
  /** A loop ended, however it ended. The agent is quiet until the next message. */
  | "inactive"
  /** One chunk over `MAX_VALUE_SIZE`, which was not sent. The conversation goes on. */
  | "too_large";
