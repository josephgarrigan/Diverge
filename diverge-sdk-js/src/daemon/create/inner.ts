// The members an agent's create names beside its name.

import { z } from "zod";
import { Identity } from "../agent_log/identity.js";
import { FuseMount } from "../endpoints/agents/create/client/request/fuse_mount.js";
import { VolumeMount } from "../endpoints/agents/create/client/request/volume_mount.js";
import { skipEmpty } from "../../wire/encode.js";

/**
 * Everything a create names beside the name: the template, and what
 * the container has beyond its template — a provider where the
 * template names none, volume mounts on the provider in effect, and
 * FUSE mounts. Flattened into an agent's create, so its members are
 * the request's own. What is named here is added beside
 * the template's and replaces none of it: the provider in effect is
 * the template's where it names one, else this one; the mounts in
 * effect are the template's, in order, and these after them.
 */
export const Inner = z.object({
  /** The template the container is made from, by its id. */
  template: z.string(),
  /** The one provider the container runs on, where its template names none. Present where the template names one, it is the create's error. Absent, and the template naming none, whichever the daemon chooses at each start. */
  provider: Identity.optional(),
  /** Volumes of the provider in effect, made visible inside the container after the template's own, in order. With no provider in effect, an entry is the create's error. */
  volume_mounts: skipEmpty(z.array(VolumeMount)),
  /** Files of providers' volumes served LIVE across the daemon, mounted one each over FUSE, after the template's own. */
  fuse_file_mounts: skipEmpty(z.array(FuseMount)),
  /** Directories of providers' volumes served LIVE across the daemon, mounted one each over FUSE, after the template's own. */
  fuse_directory_mounts: skipEmpty(z.array(FuseMount)),
});
export type Inner = z.infer<typeof Inner>;
