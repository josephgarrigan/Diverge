// The image, pushed.

import { z } from "zod";
import { Source } from "../../../../../../shared/containers/response/source.js";

/** The image pushed into the civilization's Store on the provider, as the provider gave it. */
export const Pushed = z.object({
  /** The manifest digest of the image as the provider holds it, `<algorithm>:<hex>`: what a template's image names. */
  digest: z.string(),
  /** Its size in BYTES, as the provider counts it against the Store's capacity. */
  bytes: z.number().int().nonnegative(),
  /** Where the provider took it from: a registry it uses, or the client, who proved it holds it. Never `store`. Of a push made of several, the last to end's. */
  source: Source,
  /** Every platform the push named, all now held. */
  platforms: z.array(z.string()),
});
export type Pushed = z.infer<typeof Pushed>;
