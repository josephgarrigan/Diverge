// Why a run ended unexpectedly.

import { z } from "zod";

/**
 * Why a run ended without anyone asking it to, as its `undeployed`
 * says: the connection the run was on ended, one of those the civilization
 * keeps to the run's provider, whether or not it has others to that
 * provider still; the provider was disabled, and every connection to
 * it closed; the provider's record was edited so that it no longer
 * admits the connection the run was on, and that connection closed;
 * the civilization stopped; the civilization ended without stopping and kept the
 * run's end at its next start; the container exited on its own; or
 * the run's stream failed — the `error` kept before says how.
 */
export const Reason = z.enum(["provider_lost", "provider_disabled", "provider_edited", "civilization_stopped", "civilization_died", "exited", "failed"]);
export type Reason = z.infer<typeof Reason>;
