// What is done with images.

import { z } from "zod";

/**
 * The actions over images, each the endpoint of the same name under `images`.
 * Snake case on the wire: `"push"`, `"get"`, `"list"`, `"delete"`, `"publish"`, `"merge"`. Reading an
 * image is none of them: `images.read` is held over the providers and
 * the civilizations it asks.
 *
 * - `push`: Push an image into the civilization's Store on a provider, as `images.push` does.
 * - `get`: Get one image in a Store of the civilization's, as `images.get` does.
 * - `list`: List the images in the civilization's Stores, as `images.list` does; the list sends what the grant reaches.
 * - `delete`: Delete an image in a Store of the civilization's, or some of its platforms, as `images.delete` does.
 * - `publish`: Publish images to a registry from a provider, as `images.publish` does: judged by the provider the publish is done on.
 * - `merge`: Make one image of one or more in a Store of the civilization's, as `images.merge` does: judged by the provider the image is made on.
 */
export const Action = z.enum(["push", "get", "list", "delete", "publish", "merge"]);
export type Action = z.infer<typeof Action>;
