// Which containers a volume is mounted into: the keys of the agents and
// tools that name it in their mounts, as the board draws them.

import type { daemon } from "@diverge/sdk";
import { toolAt } from "./model";

type Volume = daemon.endpoints.volumes.list.server.response.Volume;

/**
 * The containers of a volume, by the keys the board draws them under:
 * every agent and every tool that names it in its mounts, a tool by its
 * template and its owner (`toolAt`). Another daemon's tool runs there
 * and mounts nothing here, and is never among them.
 */
export function mountsOf(volume: Volume): string[] {
  return [...(volume.agents ?? []).map((a) => `agent:${a.template}:${a.index}`), ...(volume.tools ?? []).map(toolAt)];
}
