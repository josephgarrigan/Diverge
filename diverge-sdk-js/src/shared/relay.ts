// A request served through other civilizations: the member every request of
// the civilization's wire may carry.

import { z } from "zod";
import { CivilizationId } from "../civilization/endpoints/civilizations/id.js";

/**
 * Where a request is served: through other civilizations, by the IDs of this
 * civilization's records of them, and of each next civilization's records in turn,
 * see `civilizations`. Every request carries this as an optional member,
 * `relay`, an array of IDs; absent or empty, the request is served by
 * the civilization it was sent to. A civilization that reads a request with `relay`
 * takes the first ID off, has the caller's authorizer authorize the whole
 * of the request, `relay` included, and puts the request on a connection to the remote, one
 * of those it keeps to the record, as the account the record names, with
 * the rest as its `relay`, nothing of the client it read the request from
 * going with it, carrying every frame both ways until the remote
 * finishes. The requests a civilization reads off one connection for one remote
 * are put there in the order it read them, and read there in that order.
 * The remote's scope ends with the request: when the remote finishes it,
 * when the client cancels it, and when the client is gone; the connection
 * goes on carrying whatever else is on it. The remote judges the next
 * ID, and the request, as that account's. An ID is the hash of what its
 * record reaches and as whom, so no civilization along the route can re-point
 * a hop: it holds the record the ID names, or none, and refuses. A relay
 * the civilization will not make is answered as the request's own `unauthorized`,
 * `unauthorized_with_message`, `unauthorized_with_error` or `error`.
 */
export const Relay = z.array(CivilizationId);
export type Relay = z.infer<typeof Relay>;
