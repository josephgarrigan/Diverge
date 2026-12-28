// What narrows a list of events.

import { z } from "zod";
import { Party } from "../../../../../../civilization/endpoints/events/party.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over events: every member optional, and every one given
 * a condition an event passes or does not. A member that lists
 * candidates matches any one of them; an empty list is absent, and
 * matches everything. The graph records no time, so there is no date
 * range.
 */
export const Filter = z.object({
  /** Any one of these on either side, as the sender or as the receiver. */
  parties: skipEmpty(z.array(Party)),
  /** Sent by any one of these. */
  senders: skipEmpty(z.array(Party)),
  /** Received by any one of these. */
  receivers: skipEmpty(z.array(Party)),
});
export type Filter = z.infer<typeof Filter>;
