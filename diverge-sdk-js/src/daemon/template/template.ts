// What an agent is made from, less its name and what its create
// adds.

import { z } from "zod";
import { sha256 } from "../../shared/canonical/index.js";
import { FuseMount } from "../endpoints/agents/create/client/request/fuse_mount.js";
import { Image, hashed as hashedImage } from "../endpoints/agents/create/client/request/image.js";
import { Provider } from "../endpoints/agents/create/client/request/provider.js";
import { skipEmpty } from "../../wire/encode.js";

/** The members every template has, beside its `type`. */
export const members = {
  /** The image: a digest and its references; the id hashes it with the references absent. */
  image: Image,
  /** How much memory the container has beyond what its image says it needs, in BYTES. The limit, a ceiling and not a hint, is the image's own `memory` and this, summed. */
  extra_memory: z.number().int().nonnegative(),
  /** How much the container may WRITE beyond what its image says it needs, in BYTES. The limit, on its own filesystem only, is the image's own `disk` and this, summed. */
  extra_disk: z.number().int().nonnegative(),
  /** What the image is told once, as the image defines it: any JSON, handed to the container and not read here. */
  arguments: z.json(),
  /** The one provider every container made from the template runs on, with the volumes of that provider each mounts. Named only with at least one volume mount; a provider with none is the create's error. Absent, the template names none, and a create may name one. Present, a create or an edit that names a provider of its own is refused. */
  provider: Provider.optional(),
  /** Files of providers' volumes mounted over FUSE into every container made from the template, before the create's own. */
  fuse_file_mounts: skipEmpty(z.array(FuseMount)),
  /** Directories of providers' volumes mounted over FUSE into every container made from the template, before the create's own. */
  fuse_directory_mounts: skipEmpty(z.array(FuseMount)),
};

/** The members every template has, as a get or a list answers it: the same, the `arguments` optional. */
export const shownMembers = {
  ...members,
  /** The template's arguments, where the request said `"arguments": true`. Absent where it said `false`: absent is not shown, and never a template without arguments, which has none. */
  arguments: z.json().optional(),
};

/**
 * A template as an answer carries it: every member of it, the
 * `arguments` only where the request asked for them, which takes the
 * `arguments` action over the template. Without them it is not the
 * bytes the id is the hash of. An answer's shape alone: a template
 * handed to a create is `template`, whose arguments are required.
 */
export function shown<T extends z.ZodRawShape>(type: z.ZodObject<T>) {
  return z.object({ ...type.shape, ...shownMembers });
}

/**
 * Everything an agent is made from that is the same for every one
 * made from it, with `type` — what the family says of itself — flat
 * among the members: the generic of the Rust, as a function of the
 * type schema. `AgentType` is `"type":"agent"` and nothing beside it,
 * so an agent template is `{"type":"agent",…}`. A tool template is
 * not this shape: it is a `shared.containers.dependencies.Template`,
 * which carries no `type`, so the two hash apart however alike the
 * rest.
 */
export function template<T extends z.ZodRawShape>(type: z.ZodObject<T>) {
  return z.object({ ...type.shape, ...members });
}

/** A template of any type, as `hashed` and `id` take one: what every template has, whatever its `type`. */
export interface Template {
  readonly image: Image;
  readonly provider?: Provider | undefined;
  readonly fuse_file_mounts?: readonly FuseMount[] | undefined;
  readonly fuse_directory_mounts?: readonly FuseMount[] | undefined;
  readonly [member: string]: unknown;
}

/** A FUSE mount as an id hashes it: an empty `route` absent. */
function hashedMount(mount: FuseMount): FuseMount {
  const { route, ...rest } = mount;
  return route === undefined || route.length === 0 ? rest : { ...rest, route };
}

/** A list of FUSE mounts as an id hashes it: absent when empty. */
export function hashedMounts(mounts: readonly FuseMount[] | undefined): FuseMount[] | undefined {
  return mounts === undefined || mounts.length === 0 ? undefined : mounts.map(hashedMount);
}

/** A provider as an id hashes it: empty `volume_mounts` absent. */
export function hashedProvider(provider: Provider | undefined): Provider | undefined {
  if (provider === undefined) {
    return undefined;
  }
  const { volume_mounts, ...rest } = provider;
  return volume_mounts === undefined || volume_mounts.length === 0 ? rest : { ...rest, volume_mounts };
}

/**
 * The template as its id hashes it: the same, with the image's
 * references absent, and every member the daemon leaves out when
 * empty left out — the provider's `volume_mounts`, either list of
 * FUSE mounts, a FUSE mount's `route` — so that an empty list and an
 * absent one are one template. A template that names no provider and
 * no mount hashes as it did before those members were.
 */
export function hashed<T extends Template>(template: T): T {
  const { provider, fuse_file_mounts, fuse_directory_mounts, ...rest } = template;
  const named = {
    provider: hashedProvider(provider),
    fuse_file_mounts: hashedMounts(fuse_file_mounts),
    fuse_directory_mounts: hashedMounts(fuse_directory_mounts),
  };
  const present = Object.fromEntries(Object.entries(named).filter(([, value]) => value !== undefined));
  return { ...rest, ...present, image: hashedImage(template.image) } as T;
}

/** The template's id: sixty-four lowercase hexadecimal characters. */
export function id(template: Template): Promise<string> {
  return sha256(hashed(template));
}
