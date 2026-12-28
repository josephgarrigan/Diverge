// What goes out on the supervisor's stdout.

import { z } from "zod";

/**
 * The one line the supervisor's stdout ever carries, written when the
 * postmaster accepts: `{"type":"ready","url":"…"}`. `url` is where the
 * cluster is and how to reach it as its superuser:
 * `postgresql://postgres:<password>@127.0.0.1:<port>`, the password
 * percent-encoded, and no database named — the civilization names its own.
 */
export const Ready = z.object({
  type: z.literal("ready"),
  /** Where the cluster is, as its superuser. */
  url: z.string(),
});
export type Ready = z.infer<typeof Ready>;

/** The line for a cluster whose superuser password is `password`, on `port`: the Rust's `Ready::new`. */
export function newReady(password: string, port: number): Ready {
  return { type: "ready", url: `postgresql://postgres:${percentEncode(password)}@127.0.0.1:${port}` };
}

/** `password` as a URL's userinfo may carry it: unreserved bytes as they are, every other UTF-8 byte as `%XX`. */
function percentEncode(password: string): string {
  let encoded = "";
  for (const byte of new TextEncoder().encode(password)) {
    const unreserved = (byte >= 0x30 && byte <= 0x39) || (byte >= 0x41 && byte <= 0x5a) || (byte >= 0x61 && byte <= 0x7a) || byte === 0x2d || byte === 0x2e || byte === 0x5f || byte === 0x7e;
    encoded += unreserved ? String.fromCharCode(byte) : `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
  }
  return encoded;
}
