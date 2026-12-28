// A civilization connection the container's program opened, carried to the
// caller's civilization.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { Civilization } from "../../../../client/civilization.js";
import * as client from "../../../../../shared/containers/civilization/client/frame.js";
import * as server from "../../../../../shared/containers/civilization/server/frame.js";
import { encoded, type Encoders } from "../encoders.js";
import { conduit } from "./conduit.js";
import { respond } from "./send.js";

/**
 * The pair: the half this end opens is built first — a family that
 * cannot open one refuses the connection without a session having
 * been made for it. The session is offered the connection; declined,
 * the provider's channel is finished with nothing. Taken, this end
 * opens its half, whose frames — the program's — the session reads,
 * while every server frame the civilization sends goes out on the provider's
 * channel until the session's stream ends; then the finish.
 */
export function answer(handle: Handle, scope: number, channel: number, connectionId: number, session: Civilization, encoders: Encoders): Promise<void> {
  return conduit(
    handle,
    scope,
    channel,
    encoders.civilization_half(connectionId),
    client.decode,
    (fromProgram) => session.connect(connectionId, fromProgram),
    (frame) => respond(handle, scope, channel, encoded(server.encode, frame)),
  );
}
