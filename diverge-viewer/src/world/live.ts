// A civilization followed — ours, or one along a route: the eight lists the
// world is drawn from, kept open for as long as the board is up, and
// the names of the agents' and tools' images as each is first seen.

import { civilization, shared } from "@diverge/sdk";
import { handle, type Route, relayed } from "../lib/wire";
import { unanswered, unauthorized } from "../lib/words";
import { askImages } from "./names";
import type { Snapshot } from "./snapshot";
import type { Watching } from "./watch";

type Event = civilization.endpoints.events.Event;
type Image = shared.containers.request.Image;

/** How long, in milliseconds, before a list that ended is opened again. */
const AGAIN = 5000;
/** The longest wait, in milliseconds, before an image whose ask failed is asked again. */
const AGAIN_MOST = 300000;

/** How one list is opened, told apart and read. */
type Spec<T, F> = {
  name: string;
  open: () => Promise<[AsyncIterable<F>, { cancel(): Promise<void> }]>;
  key: shared.listing.Keyed<T>;
  change: (frame: F) => shared.listing.Change<T> | null;
};

/** One list kept: what it holds, whether it has been whole once, and whether the account is refused it. */
type Kept<T> = { listing: shared.listing.Listing<T>; listed: boolean; unauthorized: boolean };

const e = civilization.endpoints;

/**
 * Follow the civilization `route` reaches: `changed` is handed the world as
 * it stands, and `event` every change of the events list.
 *
 * The rules:
 *
 * 1. The seven lists — accounts, agents, agent templates, tools,
 *    events, providers, civilizations — are each kept
 *    open and folded into a listing. A list that ends, fails or is
 *    refused is opened again `AGAIN` milliseconds later, until `stop`.
 * 2. A list opened again tells every item it holds once more, and
 *    never what was removed while it was closed: the items it does not
 *    tell again before its `listed` are taken out then.
 * 3. A list the account is not authorized to read is empty, and named among the
 *    `unauthorized`.
 * 4. Every image an agent or a tool runs — an agent template's, and a
 *    tool's template's, which its list item carries — is asked its name
 *    once, and whether it serves a frontend, the first time it is seen
 *    (`askImages`); an answer is one more
 *    change. An ask that failed — the image's provider restarting,
 *    no source connected yet — is asked again, first `AGAIN`
 *    milliseconds later and then twice as long each time, to at most
 *    `AGAIN_MOST`, until it is answered or `stop`.
 * 5. `changed` is first told once every list has been whole once, and
 *    then after every change, no more than once a frame, so a burst is
 *    one rebuild.
 * 6. `event` is told every change of the events list after the world
 *    that holds it was handed on, so a pulse finds its pair drawn.
 * 7. Every request — each list, each image asked — is served along
 *    `route` (`relayed`): by our own civilization for `[]`, its frames carrying
 *    no `relay`; else by the civilization at the route's end, through each
 *    before it.
 * 8. `failed` is told why the world is not whole yet, or `null` once
 *    nothing stands in its way: while any list has never been whole,
 *    the last failure of each such list — a list that could not be
 *    opened, one that failed, one that ended with no word — as
 *    `<list>: <why>`, joined; told only when what it says changes, and
 *    never again once every list has been whole once.
 */
export function follow(route: Route, changed: (world: Snapshot) => void, event: (change: shared.listing.Change<Event>) => void, failed: (reason: string | null) => void = () => {}): Watching {
  let stopped = false;
  // Rule 8: each list's last failure, while it has never been whole.
  const failures = new Map<string, string>();
  let told: string | null = null;
  const tellFailed = () => {
    const reason = failures.size === 0 ? null : [...failures].map(([name, why]) => `${name}: ${why}`).join("; ");
    if (reason === told) return;
    told = reason;
    failed(reason);
  };
  const cancels = new Set<{ cancel(): Promise<void> }>();
  const names = new Map<string, string>();
  const frontends = new Set<string>();
  const asked = new Set<string>();
  // Rule 4: how long a digest whose ask failed waits before it is asked again.
  const waits = new Map<string, number>();
  const waiting: shared.listing.Change<Event>[] = [];
  let frame = 0;

  const kept = <T>(key: shared.listing.Keyed<T>): Kept<T> => ({ listing: new shared.listing.Listing<T>(key), listed: false, unauthorized: false });
  const accounts = kept(e.accounts.list.server.response.key);
  const agents = kept(e.agents.list.server.response.key);
  const agentTemplates = kept(e.agents.templates.list.server.response.key);
  const tools = kept(e.tools.list.server.response.key);
  const events = kept(e.events.key);
  const providers = kept(e.providers.list.server.response.key);
  const civilizations = kept(e.civilizations.list.server.response.key);
  const all: [string, { listed: boolean; unauthorized: boolean }][] = [
    ["accounts", accounts],
    ["agents", agents],
    ["agent templates", agentTemplates],
    ["tools", tools],
    ["events", events],
    ["providers", providers],
    ["civilizations", civilizations],
  ];

  /** The world as it stands. */
  const world = (): Snapshot => ({
    accounts: [...accounts.listing.items],
    agents: [...agents.listing.items],
    tools: [...tools.listing.items],
    agentTemplates: [...agentTemplates.listing.items],
    events: [...events.listing.items],
    providers: [...providers.listing.items],
    civilizations: [...civilizations.listing.items],
    unauthorized: all.filter(([, list]) => list.unauthorized).map(([name]) => name),
    names: new Map(names),
    frontends: new Set(frontends),
  });

  /** Rule 4: the images not yet asked, asked. */
  const ask = () => {
    const images: Image[] = [
      ...agentTemplates.listing.items.map((listed) => listed.template.image),
      ...tools.listing.items.map((tool) => tool.template.image),
    ].filter((image) => !asked.has(image.digest));
    if (images.length === 0) return;
    for (const image of images) asked.add(image.digest);
    void askImages(images, route).then(({ found, failed }) => {
      if (stopped) return;
      for (const [digest, image] of found) {
        names.set(digest, image.name);
        if (image.frontend) frontends.add(digest);
        waits.delete(digest);
      }
      // Rule 4: a failed ask, forgotten after its wait, is asked again by the next rebuild.
      for (const digest of failed) {
        const wait = waits.get(digest) ?? AGAIN;
        waits.set(digest, Math.min(wait * 2, AGAIN_MOST));
        setTimeout(() => {
          if (stopped) return;
          asked.delete(digest);
          soon();
        }, wait);
      }
      if (found.size > 0) soon();
    });
  };

  /** Rules 5 and 6: one rebuild on the next frame, then the events it waited for. */
  const soon = () => {
    if (frame !== 0 || stopped) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      if (stopped || !all.every(([, list]) => list.listed)) return;
      ask();
      changed(world());
      for (const change of waiting.splice(0)) event(change);
    });
  };

  /** Rules 1 to 3: one list, kept open. */
  const keep = <T, F>(spec: Spec<T, F>, list: Kept<T>, tell?: (change: shared.listing.Change<T>) => void) => {
    void (async () => {
      while (!stopped) {
        let cancel: { cancel(): Promise<void> } | null = null;
        try {
          const [stream, c] = await spec.open();
          cancel = c;
          cancels.add(c);
          // Stopped while it opened: cancelled now, not at its first frame.
          if (stopped) {
            await c.cancel();
            break;
          }
          // Rule 2: what this opening tells before its `listed`.
          let told: shared.listing.Key[] | null = [];
          for await (const frame of stream) {
            if (stopped) break;
            if (unauthorized(frame)) {
              // Rule 3.
              list.listing.items = [];
              list.unauthorized = true;
              list.listed = true;
              // Rule 8.
              failures.delete(spec.name);
              tellFailed();
              soon();
              break;
            }
            const change = spec.change(frame);
            if (change === null) {
              // Rule 8: an answer that is no change is the list's failure, in its own words.
              if (!list.listed) {
                failures.set(spec.name, typeof frame === "string" ? frame : typeof frame === "object" && frame !== null && "unauthorized_with_error" in frame ? unanswered(frame) : JSON.stringify(frame));
                tellFailed();
              }
              break;
            }
            if (change.kind === "listed") {
              if (told !== null) {
                const keys = told;
                list.listing.items = list.listing.items.filter((item) => keys.some((key) => shared.listing.sameKey(key, spec.key(item))));
                told = null;
              }
              list.unauthorized = false;
              list.listed = true;
              // Rule 8.
              failures.delete(spec.name);
              tellFailed();
              soon();
              continue;
            }
            if (told !== null && change.kind !== "removed") told.push(spec.key(change.item));
            list.listing.push(change);
            tell?.(change);
            soon();
          }
          // Rule 8: a list that ended before it was ever whole, with no word of why.
          if (!list.listed && !stopped && !failures.has(spec.name)) {
            failures.set(spec.name, "ended with no answer");
            tellFailed();
          }
        } catch (error) {
          // Rule 1: opened again below. Rule 8: why, while it has never been whole.
          if (!list.listed && !stopped) {
            failures.set(spec.name, error instanceof Error ? error.message : String(error));
            tellFailed();
          }
        }
        if (cancel) cancels.delete(cancel);
        if (!stopped) await new Promise((wake) => setTimeout(wake, AGAIN));
      }
    })();
  };

  // Rule 7: every list along the route.
  keep({ name: "accounts", open: () => e.accounts.list.client.execute(handle, { ...relayed(route) }), key: e.accounts.list.server.response.key, change: e.accounts.list.server.response.change }, accounts);
  keep({ name: "agents", open: () => e.agents.list.client.execute(handle, { ...relayed(route) }), key: e.agents.list.server.response.key, change: e.agents.list.server.response.change }, agents);
  keep(
    { name: "agent templates", open: () => e.agents.templates.list.client.execute(handle, { arguments: false, ...relayed(route) }), key: e.agents.templates.list.server.response.key, change: e.agents.templates.list.server.response.change },
    agentTemplates,
  );
  keep({ name: "tools", open: () => e.tools.list.client.execute(handle, { arguments: false, ...relayed(route) }), key: e.tools.list.server.response.key, change: e.tools.list.server.response.change }, tools);
  keep({ name: "events", open: () => e.events.list.client.execute(handle, { ...relayed(route) }), key: e.events.key, change: e.events.list.server.response.change }, events, (change) => {
    // Rule 6, once the list was whole: what it told before is the baseline, not a pulse.
    if (events.listed) waiting.push(change);
  });
  keep({ name: "providers", open: () => e.providers.list.client.execute(handle, { ...relayed(route) }), key: e.providers.list.server.response.key, change: e.providers.list.server.response.change }, providers);
  keep({ name: "civilizations", open: () => e.civilizations.list.client.execute(handle, { ...relayed(route) }), key: e.civilizations.list.server.response.key, change: e.civilizations.list.server.response.change }, civilizations);

  return {
    stop() {
      stopped = true;
      if (frame !== 0) cancelAnimationFrame(frame);
      for (const cancel of cancels) void cancel.cancel();
    },
  };
}
