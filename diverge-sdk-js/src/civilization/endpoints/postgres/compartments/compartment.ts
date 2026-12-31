// One compartment, as a request names it and the civilization answers it.

import { z } from "zod";
import { Container } from "../container.js";
import { bytes } from "../../../../shared/canonical/bytes.js";
import type { Scope } from "../../../../container_proxy/inside/postgres.js";

export { Scope } from "../../../../container_proxy/inside/postgres.js";

/**
 * What kind of container a compartment is of. Snake case on the wire:
 * `"agent"`, `"tool"`: the `type` of the container's image's document.
 */
export const Kind = z.enum(["agent", "tool"]);
export type Kind = z.infer<typeof Kind>;

/**
 * One compartment: what a container's connection reaches on the
 * listener of its scope, `instance`, `template` or `image`.
 * Externally tagged on the wire, snake case, the member naming which
 * of the three it is:
 *
 * - `{"instance":{"agent":{…}}}` or
 *   `{"instance":{"tool":{"template":…,"owner":{"agent":{…}}}}}`:
 *   one container's own, see `Container`.
 * - `{"template":{"kind":…,"template":…}}`: every container's made
 *   from one template, the template by id.
 * - `{"image":{"digest":…}}`: every container's of one image, the
 *   image by digest.
 *
 * # Whose each is
 *
 * | container | `instance` | `template` | `image` |
 * |---|---|---|---|
 * | an agent | the agent | its agent template | its image |
 * | a tool whose owner is an agent | the tool: its template and that agent | its tool template | its image |
 * | a tool whose owner is `template` | none: the connection is refused | its tool template | its image |
 *
 * A request names an agent either way, by name or by template and index;
 * the civilization answers the form that always names, template and
 * index. A filter matches the answered form alone.
 */
export const Compartment = z.union([
  /** One container's own: see `Container`. A tool's owner is an agent, never `"template"`: a tool that is nobody's in particular has none. */
  z.strictObject({ instance: Container }),
  /** Every container's made from one template. */
  z.strictObject({
    template: z.strictObject({
      /** What the template makes. */
      kind: Kind,
      /** The template, by id. */
      template: z.string(),
    }),
  }),
  /** Every container's of one image. */
  z.strictObject({
    image: z.strictObject({
      /** The image, by digest. */
      digest: z.string(),
    }),
  }),
]);
export type Compartment = z.infer<typeof Compartment>;

/** The digits of base 36, in order of their value. */
const BASE36 = "0123456789abcdefghijklmnopqrstuvwxyz";

/**
 * How many base-36 digits a 128-bit number takes at most: 36 to the
 * 25th exceeds 2 to the 128th, and 36 to the 24th does not.
 */
const BASE36_WIDTH = 25;

/**
 * The compartment's name in Postgres: its database's, and its owner
 * role's. `d`, then the first sixteen bytes of the SHA-256 of the
 * compartment's canonical bytes (`shared.canonical.bytes`) — an agent
 * in it by its template and index — as one 128-bit number written in
 * base 36, `0`–`9` then `a`–`z`, to twenty-five digits, zeros leading.
 * Twenty-six bytes of `[a-z0-9]`: stable, safe to write as a bare
 * identifier — the `d` makes it begin with a letter, which an unquoted
 * name must and a base-36 number may not — and short enough that `_`
 * and a role's name of up to `ROLE_MAX_LEN` bytes still fit Postgres's
 * sixty-three.
 * The civilization names the compartment by it, and a container computes it
 * from what it was registered with, see `roleName`. The Rust's
 * `Compartment::name`; a promise, since the SHA-256 is Web Crypto's.
 */
export async function name(compartment: Compartment): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes(compartment) as Uint8Array<ArrayBuffer>));
  let value = 0n;
  for (const byte of digest.subarray(0, 16)) {
    value = (value << 8n) | BigInt(byte);
  }
  let digits = "";
  for (let place = 0; place < BASE36_WIDTH; place++) {
    digits = BASE36[Number(value % 36n)]! + digits;
    value /= 36n;
  }
  return `d${digits}`;
}

/** Which of a container's three scopes this is. The Rust's `Compartment::scope`. */
export function scope(compartment: Compartment): Scope {
  return "instance" in compartment ? "instance" : "template" in compartment ? "template" : "image";
}
