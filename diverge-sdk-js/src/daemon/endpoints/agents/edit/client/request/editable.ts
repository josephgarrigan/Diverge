// The agent as a patch sees it.

import { z } from "zod";
import { Identity } from "../../../../../agent_log/identity.js";
import { FuseMount } from "../../../create/client/request/fuse_mount.js";
import { VolumeMount } from "../../../create/client/request/volume_mount.js";
import { Listing } from "./listing.js";

/**
 * The members of an agent an edit may change, as one JSON document
 * — and what its result must be again: every member present, a
 * member the patch takes away read as absent or empty, and no
 * member this type does not have. Every member is the agent's own,
 * what its create named beside its template: the template's provider
 * and the template's mounts are not in this document, and no patch
 * reaches them: an edit adds to what the template says, and takes
 * away only what the agent added.
 *
 * # The tools
 *
 * `tools` is the one member a create does not name: an agent is made
 * with none, and given them by an edit. It is an object, keyed by
 * tool template, so that one tool is added by one `add` and taken by
 * one `remove`, each naming its own key and reading nothing of the
 * rest: `{"op":"add","path":"/tools/<id>","value":{}}`,
 * `{"op":"remove","path":"/tools/<id>"}`. It is the one member that
 * changes while the agent's container runs, whatever the agent is
 * doing: see `edit` for how each change is made.
 *
 * # What is not here
 *
 * The template, the index, who made the agent and when: none of them
 * changes after the create. Nor is what the agent's program declares:
 * the tools it has as dependencies are its registration's to say.
 */
export const Editable = z.strictObject({
  /** The name, or `null` for none. */
  name: z.string().nullable(),
  /** The agent's own provider, where its template names none, or `null` for none. A result that names one, the template naming one, is the edit's error. */
  provider: Identity.nullable(),
  /** Volumes of the provider in effect mounted into the container after the template's own, in order. With no provider in effect, an entry is the edit's error. */
  volume_mounts: z.array(VolumeMount),
  /** Files of providers' volumes served live over FUSE, after the template's own. */
  fuse_file_mounts: z.array(FuseMount),
  /** Directories of providers' volumes served live over FUSE, after the template's own. */
  fuse_directory_mounts: z.array(FuseMount),
  /** The tools the agent's record lists, each keyed by the id of the tool template it is made from, its value where it runs: `{}` for a tool of this daemon, or another daemon. See `Listing`. One tool to a template: the same template is not listed here and on another daemon at once, or on two. */
  tools: z.record(z.string(), Listing),
});
export type Editable = z.infer<typeof Editable>;
