// What a server's response frame carries for an info request.

import { z } from "zod";
import { Capabilities } from "./capabilities.js";
import { valueOf } from "../../../../../wire/decode.js";
import { json } from "../../../../../wire/encode.js";

/**
 * What the provider says it is: the revision of the specification it
 * implements — `MAJOR.MINOR.PATCH`, the crate's own — and the
 * capabilities it holds out. On the provider's wire the struct as
 * JSON and nothing in front of it, there being nothing to
 * discriminate; a civilization's record embeds it as it came. A member this
 * version does not know is ignored.
 */
const Members = z.looseObject({
  /** The revision: `MAJOR.MINOR.PATCH`. */
  version: z.string(),
  /** What the provider does. Absent, nothing beyond what every provider serves. */
  capabilities: Capabilities.optional(),
});

/** Parsed, the frame is written as the Rust writes it: `written`. */
export const Frame = Members.overwrite((frame) => written(frame));
export type Frame = z.infer<typeof Frame>;

/**
 * The frame as the Rust's serde writes it: its members in the Rust's
 * order, those this version does not know left out, and every member
 * the Rust writes at its default written at it — `capabilities`
 * always, in it `images` and its `store` always, a containers capability's
 * `memory_usage` and `disk_usage` always, and `expose` always; `containers` only where held out,
 * and `registries` only where not empty. What `decode` reads absent
 * reads as those defaults, as the Rust's `#[serde(default)]` does.
 */
export function written(frame: Frame): Frame {
  const capabilities: Capabilities = frame.capabilities ?? {};
  const { containers, images, expose } = capabilities;
  const registries = images?.registries;
  return {
    version: frame.version,
    capabilities: {
      containers:
        containers === undefined
          ? undefined
          : { platforms: containers.platforms, memory_usage: containers.memory_usage ?? false, disk_usage: containers.disk_usage ?? false },
      images: {
        store: images?.store ?? false,
        registries: registries === undefined || registries.length === 0 ? undefined : registries,
      },
      expose: expose ?? false,
    },
  };
}

/** The struct as JSON, as `written` gives it, and nothing in front of it. */
export function encode(frame: Frame): Uint8Array {
  return json(Frame, frame);
}

/** The frame out of its payload: the JSON, parsed by the schema. */
export function decode(bytes: Uint8Array): Frame {
  return Frame.parse(valueOf(bytes));
}
