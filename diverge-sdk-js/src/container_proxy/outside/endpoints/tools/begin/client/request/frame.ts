// What a client's request frame carries for a tool container begin.

import { z } from "zod";
import { Image } from "../../../../../../../shared/containers/request/image.js";
import { Which } from "../../../../../../../shared/containers/request/which.js";
import * as tagged_json from "../../../../tagged_json.js";

/**
 * Begin the server's work on a tool container, and hand it its
 * arguments.
 *
 * The arguments are the `arguments` of the request that made the
 * container, typed to the same depth for the same reason — a JSON
 * value, because the image defines what it takes, and what the value
 * may be is what the image's `info` answers. They ride the begin
 * rather than a channel of their own because they are handed over
 * exactly once, first, and never change: the container that has
 * begun is a container that holds its arguments, and `begun` says
 * both.
 *
 * The template rides beside them: the id of the template the
 * container is made from, as the run request named it, handed to the
 * program with them and read by nothing else. Which record of that
 * template the container is rides with it — a tool's is always its
 * `owner`, flat beside `template` — by the same way and for the same
 * reader.
 *
 * The image rides beside them too: the `image` of the request that
 * made the container, verbatim, its references with it — the image
 * the container runs. It is the server's to supply: the provider
 * holds it, having deployed the container from it, and puts it here
 * from the run request it is serving, and nobody is asked for it
 * again. The proxy hands it to the program with the arguments and the
 * template, and reads it for nothing else: it sets nothing under
 * `_meta` on what it relays — who is on either end of a tool call is
 * the civilization's to attest, see `shared.mcp`.
 *
 * Once, and first: the server opens this before any other scope on
 * the connection, and never again on it. A second begin is answered
 * `error` and finished, and the first goes on.
 */
export const Frame = z.intersection(
  z.intersection(
    z.object({
      /** The arguments, as the image defines them. */
      arguments: z.json(),
      /** The template the container is made from, by id. */
      template: z.string(),
    }),
    Which,
  ),
  z.object({
    /** The image the container runs: the digest, and its references, absent when there are none. */
    image: Image,
  }),
);
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: see the table in `outside.endpoints`. */
const TAG = 1;

/**
 * The tag, then the frame as JSON, in the Rust's member order:
 * `arguments`, `template`, `index` or `owner` flat after it, `image`.
 */
export function encode(frame: Frame): Uint8Array {
  return tagged_json.encode(TAG, Frame, frame);
}

/** The frame out of its payload, its tag checked. */
export function decode(bytes: Uint8Array): Frame {
  return tagged_json.decode(TAG, Frame, bytes);
}
