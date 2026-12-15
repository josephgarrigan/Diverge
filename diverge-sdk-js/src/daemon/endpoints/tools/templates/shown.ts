// A tool template as a get or a list answers it: with its
// arguments, or without them.

import { z } from "zod";
import { Mount } from "../../../../shared/containers/dependencies/mount.js";
import { Image } from "../../../../shared/containers/request/image.js";
import { skipEmpty } from "../../../../wire/encode.js";
import { Expose } from "../../../expose/expose.js";
import { FuseMount } from "../../agents/create/client/request/fuse_mount.js";
import { Provider } from "../../agents/create/client/request/provider.js";

/**
 * A tool `Template` as an answer carries it: every member of it, the
 * `arguments` only where the request asked for them.
 *
 * A template's arguments are what its image is told, and an image
 * may be told a credential: so whether an answer carries them is the
 * request's to say — its `arguments` member, `true` or `false`,
 * required — and the caller's to be allowed, by the `arguments`
 * action over the tool or the template the answer is of. Asked for
 * and allowed, `arguments` is the template's own, verbatim; not asked for, the member is absent, and
 * what is left is not the bytes the id is the hash of. Every other
 * member is the template's, as it was made.
 *
 * This is an answer's shape alone. What a create is given and a
 * program declares is a `Template`, whose arguments are required.
 */
export const Shown = z.object({
  /** The image: a digest and its references. See `Image`. */
  image: Image,
  /** The template's `extra_memory`, in bytes. */
  extra_memory: z.number().int().nonnegative(),
  /** The template's `extra_disk`, in bytes. */
  extra_disk: z.number().int().nonnegative(),
  /** The template's `arguments`, where the request said `"arguments": true`. Absent where it said `false`: absent is not shown, and never a template without arguments, which has none. */
  arguments: z.json().optional(),
  /** The template's `provider`, with its volume mounts. Absent, the template names none. */
  provider: Provider.optional(),
  /** The template's `fuse_file_mounts`. Absent when empty. */
  fuse_file_mounts: skipEmpty(z.array(FuseMount)),
  /** The template's `fuse_directory_mounts`. Absent when empty. */
  fuse_directory_mounts: skipEmpty(z.array(FuseMount)),
  /** The template's `agent_fuse_file_mounts`. Absent when empty. */
  agent_fuse_file_mounts: skipEmpty(z.array(Mount)),
  /** The template's `agent_fuse_directory_mounts`. Absent when empty. */
  agent_fuse_directory_mounts: skipEmpty(z.array(Mount)),
  /** The template's `expose`. Absent when empty. */
  expose: skipEmpty(z.array(Expose)),
});
export type Shown = z.infer<typeof Shown>;
