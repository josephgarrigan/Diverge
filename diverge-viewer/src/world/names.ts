// What each tool's image calls itself — the `name` of its
// `/.diverge/DIVERGE.md`, as the civilization's `images read` answers it — and whether
// it serves a frontend.

import { civilization, shared } from "@diverge/sdk";
import { handle, type Route, relayed } from "../lib/wire";

type Image = shared.containers.request.Image;

const read = civilization.endpoints.images.read;

/**
 * The name of every image, by digest.
 *
 * The rules:
 *
 * 1. Each digest is asked once, however many tools run it, and all
 *    are asked at once side by side.
 * 2. An image whose answer is its document is named by the document's
 *    `name`.
 * 3. An image that ships none, that no source the account reaches
 *    holds, that the account may not ask about, or whose ask failed
 *    has no name
 *    here: the world names its tools some other way. A failure to ask
 *    one image fails no other and not the snapshot. An image that
 *    ships none is settled; every other is a failure, which may pass —
 *    a provider restarting, a source not yet connected — and
 *    `askImages` says which failed, for the caller to ask again.
 * 4. Every image is asked of the civilization `route` reaches (`relayed`): the
 *    one whose tools run it.
 * 5. Each ask is one read scope, held for its one question — the
 *    image's document — and cancelled after it, answered or not.
 */
export async function imageNames(images: Image[], route: Route): Promise<Map<string, string>> {
  const found = await imageInfo(images, route);
  return new Map([...found].map(([digest, info]) => [digest, info.name]));
}

/** An image as the world names it: its document's `name`, and whether its program serves a frontend, which only a tool's may. */
export type ImageInfo = { name: string; frontend: boolean };

/** Every image's name and frontend, by digest, by the rules of `imageNames`. */
export async function imageInfo(images: Image[], route: Route): Promise<Map<string, ImageInfo>> {
  return (await askImages(images, route)).found;
}

/** What asking came to: each image that named itself, and the digests whose ask failed (rule 3). */
export type Asked = { found: Map<string, ImageInfo>; failed: string[] };

/** Every image asked, by the rules of `imageNames`: what was found, and what failed and may be asked again. */
export async function askImages(images: Image[], route: Route): Promise<Asked> {
  // Rule 1.
  const unique = new Map<string, Image>();
  for (const image of images) if (!unique.has(image.digest)) unique.set(image.digest, image);
  const asked = await Promise.all(
    [...unique.values()].map(async (image): Promise<[string, ImageInfo | null | "failed"]> => {
      try {
        // Rule 4.
        const held = await read.client.execute(handle, { image, ...relayed(route) });
        // Rule 5.
        try {
          const info = await held.info();
          // Rule 2; rule 3 for an image that ships none, which is settled.
          return [image.digest, info === undefined ? null : { name: info.name, frontend: info.type !== "agent" && info.frontend === true }];
        } finally {
          await held.cancel().catch(() => undefined);
        }
      } catch {
        // Rule 3: a failure, which may pass.
        return [image.digest, "failed"];
      }
    }),
  );
  const found = new Map<string, ImageInfo>();
  const failed: string[] = [];
  for (const [digest, answer] of asked) {
    if (answer === "failed") failed.push(digest);
    else if (answer !== null) found.set(digest, answer);
  }
  return { found, failed };
}
