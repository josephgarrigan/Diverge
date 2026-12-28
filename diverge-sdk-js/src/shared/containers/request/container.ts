// Asking for a container.

import { z } from "zod";
import { Image } from "./image.js";
import { Owner } from "../../../civilization/key/owner.js";

/** The members before `Which`, in the Rust's order. */
const head = {
  /** The image: a digest and its references. Handed to the container at its registration, verbatim. */
  image: Image,
  /** The template the container is made from, by id: the caller's word for what this container is an instance of. */
  template: z.string(),
};

/** The members after `Which`, in the Rust's order. */
const tail = {
  /** How much memory the container may have, in BYTES: a ceiling, not a hint. */
  memory: z.number().int().nonnegative(),
  /** How much the container may WRITE to its own filesystem, in BYTES. */
  disk: z.number().int().nonnegative(),
  /** What the image is told once, as the image defines it, for the container's life. */
  arguments: z.json(),
};

/**
 * Ask a provider to create a container. Everything here is what a
 * caller may CHOOSE, the same for every kind of container; what it may
 * not — the container's name, its ports, its entrypoint, its
 * environment — is not here at all. `Which` is flat beside `template`:
 * `index` for an agent's, `owner` for a tool's. A parsed value's members come out in the Rust's
 * order, `Which` right after `template`; JSON objects compare equal in
 * any order, and nothing hashes a container, so the order is the
 * Rust's for likeness alone.
 */
export const Container = z.union([
  z.object({ ...head, index: z.number().int().nonnegative(), ...tail }),
  z.object({ ...head, owner: Owner, ...tail }),
]);
export type Container = z.infer<typeof Container>;
