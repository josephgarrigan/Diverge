// The compartments a sheet's container reaches, as they come and go.

import { civilization, shared } from "@diverge/sdk";
import { handle, type Route, relayed } from "../lib/wire";
import { unauthorized } from "../lib/words";
import type { Compartment } from "../world/model";

const list = civilization.endpoints.postgres.compartments.list;

/** A compartment as the list has it: what it is, its kind, when it was made, how many are connected to it. */
export type Listed = civilization.endpoints.postgres.compartments.list.server.response.Listed;

/** Which of a container's three a compartment is. */
export type Scope = "instance" | "template" | "image";

/** The three, in the order the tabs show them. */
export const SCOPES: readonly Scope[] = ["instance", "template", "image"];

/** How long, in milliseconds, before a list that ended is opened again. */
const AGAIN = 5000;

/** Which of the three `compartment` is. */
export function scopeOf(compartment: Compartment): Scope {
  if ("instance" in compartment) return "instance";
  if ("template" in compartment) return "template";
  return "image";
}

/**
 * A container's compartments, followed.
 *
 * The rules:
 *
 * 1. One list is kept open, of exactly the compartments asked about —
 *    those that exist; one that does not is not listed — on the civilization
 *    `route` reaches. It tells `changed` what is listed, by scope, once
 *    the list is whole and after every change from then on.
 * 2. A list that ends or fails is opened again `AGAIN` later, until
 *    `stop`; what it tells again before its `listed` is what there is,
 *    and anything it does not is gone.
 * 3. A list the account may not read lists nothing: no compartment is
 *    shown.
 */
export class CompartmentWatch {
  private stopped = false;
  private cancel: { cancel(): Promise<void> } | null = null;

  constructor(
    compartments: Compartment[],
    route: Route,
    private readonly changed: (listed: Map<Scope, Listed>) => void,
  ) {
    void this.keep(compartments, route);
  }

  /** Stop following: nothing more is told. */
  stop(): void {
    this.stopped = true;
    void this.cancel?.cancel();
  }

  private tell(listing: shared.listing.Listing<Listed>): void {
    if (!this.stopped) this.changed(new Map(listing.items.map((listed) => [scopeOf(listed.compartment), listed])));
  }

  /** Rules 1 to 3. */
  private async keep(compartments: Compartment[], route: Route): Promise<void> {
    const listing = new shared.listing.Listing<Listed>(list.server.response.key);
    while (!this.stopped) {
      try {
        const [stream, cancel] = await list.client.execute(handle, { compartments, ...relayed(route) });
        this.cancel = cancel;
        if (this.stopped) {
          await cancel.cancel();
          break;
        }
        // Rule 2: what this opening tells before its `listed`.
        let told: shared.listing.Key[] | null = [];
        for await (const frame of stream) {
          if (this.stopped) break;
          if (unauthorized(frame)) {
            // Rule 3.
            listing.items = [];
            this.tell(listing);
            break;
          }
          const change = list.server.response.change(frame);
          if (change === null) break;
          if (change.kind === "listed") {
            if (told !== null) {
              const keys = told;
              listing.items = listing.items.filter((item) => keys.some((key) => shared.listing.sameKey(key, list.server.response.key(item))));
              told = null;
            }
            this.tell(listing);
            continue;
          }
          if (told !== null && change.kind !== "removed") told.push(list.server.response.key(change.item));
          listing.push(change);
          if (told === null) this.tell(listing);
        }
      } catch {
        // Rule 2: opened again below.
      }
      this.cancel = null;
      if (!this.stopped) await new Promise((wake) => setTimeout(wake, AGAIN));
    }
  }
}
