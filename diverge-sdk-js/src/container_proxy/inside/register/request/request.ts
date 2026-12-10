// The arguments, the template, which record of it the container is,
// and the image, as the request that made the container carried them.

import { z } from "zod";
import { Image } from "../../../../shared/containers/request/image.js";
import { Which } from "../../../../shared/containers/request/which.js";
import { Kind } from "../../../../daemon/endpoints/postgres/compartments/compartment.js";

/**
 * What the program is handed once: the `arguments` of the request that
 * made the container, typed to the same depth for the same reason — a
 * JSON value, because the image defines what it takes, and what the
 * value may be is the image's `/.diverge/DIVERGE.md`, which the proxy
 * reads and the program is never asked for — the id of the template the
 * container was made from, so that a program knows which template it is
 * an instance of — which record of that template it is, so that a
 * program can name itself, and what is its own, in whatever it asks of
 * the caller — and the image the container runs, so that a program
 * knows which image it runs as. The image is the provider's to supply:
 * it is the `image` of the request that made the container, which the
 * provider deployed the container from and carries to the proxy on its
 * begin, and the proxy hands it on here.
 *
 * Which record it is sits flat beside `template`: an agent's or a
 * standalone tool's `index`, or a dependency tool's `owner`. With the
 * template it is the record's own name: an agent names its own
 * `instance` dependency tool by the dependency's template and the owner
 * `{"agent":{"template":…,"index":…}}` that these two members make.
 */
export const Request = z.intersection(
  z.intersection(
    z.object({
      /** The arguments, as the image defines them. */
      arguments: z.json(),
      /**
       * The template the container was made from, by id: an agent's agent
       * template, a tool's tool template, or a dependency's dependency
       * tool template — each the lowercase hexadecimal SHA-256 of the
       * template's canonical bytes, as the caller that made the container
       * names it.
       */
      template: z.string(),
    }),
    Which,
  ),
  z.object({
    /**
     * The image the container runs: its manifest digest, and the
     * references under which its bytes may be fetched, absent when
     * there are none — verbatim, as the provider carried it.
     */
    image: Image,
    /**
     * What kind of container it is: `agent`, `standalone_tool` or
     * `dependency_tool`, which the proxy knows from the begin it was
     * given and which record of the template the container is. With
     * the members before it, it is everything the container's
     * compartments are named from, see `roleName`.
     */
    kind: Kind,
  }),
);
export type Request = z.infer<typeof Request>;
