// One log as the sheet holds it: its newest entries first read, older
// ones a batch at a time as the reader goes up, and every new one as
// it comes.

import type { civilization } from "@diverge/sdk";
import type { Route } from "../lib/wire";
import type { Subject } from "../world/model";
import { type Entry, type Following, follow, older } from "./log";

/** How many entries one read asks for: the opening one, and each older batch. */
export const BATCH = 25;

/** How near its top, in pixels, the log is scrolled before older entries are asked for. */
const NEAR = 48;

/**
 * The kinds that change nothing the sheet draws, left out of every read:
 * `active`, and, but for an agent's, `inactive`, which ends an agent's
 * tool calls. A batch is then `BATCH` entries there is something to see
 * of, or that close something.
 */
function undrawn(subject: Subject): civilization.endpoints.logs.list.client.request.Types {
  return { exclude: subject.type === "agent" ? ["active"] : ["active", "inactive"] };
}

/**
 * What draws a log: a `Fold` or a `ToolFold`, taking its items in order,
 * and an item sent again drawn in place where it can be (`again`).
 */
export type Drawn<I> = { push(item: I): void; again(item: I): boolean; note(text: string): void; dispose(): void };

/** What a `History` is made with. */
export type Reading<I> = {
  /** The element that scrolls: the log's body, a reversed column whose resting place is its bottom. */
  scroller: HTMLElement;
  /** The element the entries are drawn into. */
  log: HTMLElement;
  /** A line of the sheet's own at the top of the scroller, where a load says it is under way or failed. */
  line: HTMLElement;
  subject: Subject;
  route: Route;
  /** A fresh drawing into `log`, which is empty when it is asked for. */
  make: () => Drawn<I>;
  /** The item an entry holds, in this log's kind; `null` for an entry of another. */
  unwrap: (entry: Entry) => I | null;
  /** Told every item held, as it is first held. */
  seen: (item: I) => void;
  /** Told once the opening read is live, or has ended: the log may be scrolled. */
  loaded: () => void;
};

/**
 * A log, held and drawn.
 *
 * The rules:
 *
 * 1. **The opening read** asks for the last `BATCH` entries and
 *    watches (`follow`): they are drawn as they come, then every new
 *    entry is drawn below them as it is kept.
 * 2. **Older entries come a batch at a time** (`older`): the last
 *    `BATCH` before the oldest entry held, asked for when the log is
 *    scrolled to within `NEAR` of its top.
 * 3. **One load at a time.** A load is under way from the moment it
 *    is asked for until its entries are drawn; while one is, scrolling
 *    asks for nothing. Nothing is asked for before the opening read is
 *    live, either: until then the log does not scroll.
 * 4. **A whole batch or nothing.** A batch is drawn only once all of
 *    it has come. One that fails draws nothing, says so on the line at
 *    the top, and is asked for again by the next scroll to the top;
 *    the opening read goes on untouched.
 * 5. **The start is remembered.** An opening read, or a batch, of
 *    fewer than `BATCH` entries is the last there is: nothing more is
 *    asked for.
 * 6. **A pane is never left unfilled.** Once a read is drawn, a log
 *    too short to scroll, and a batch that drew nothing taller, each
 *    ask for the next batch by themselves — there being nothing to
 *    scroll to ask by — until the pane is full or the start is
 *    reached.
 * 7. **What is read stays put.** The scroller rests at its bottom, so
 *    entries drawn above move nothing on screen; where it was scrolled
 *    to is put back after a redraw.
 * 8. **Folding is always whole.** Every entry held is kept, in the
 *    log's order. A batch is put before them and the whole of it is
 *    drawn again from the first, by a fresh drawing, so that a message,
 *    a call and its answer, or a caller's run cut by a batch's edge is
 *    joined as if read in one piece. An entry that came while the
 *    batch was on its way is among those held, and is drawn with them.
 * 9. **Stopped, nothing more is done**: a batch that comes after
 *    `stop` is dropped.
 * 10. **An entry sent again takes its place.** The civilization sends an
 *    error again each time it counts it, under the same `logs_index`:
 *    the entry held is replaced, and drawn in place (`Drawn.again`), or
 *    the whole log drawn again where it cannot be (rule 8). It is not
 *    a new entry: it counts toward no batch, and is not told to `seen`.
 */
export class History<I extends { logs_index: number }> {
  private held: I[] = [];
  private drawn: Drawn<I>;
  private readonly following: Following;
  /** Rule 3: the opening read is live. */
  private live = false;
  /** Rule 3: a load is under way. */
  private loading = false;
  /** Rule 5: there may be older entries. */
  private more = true;
  /** Rule 9. */
  private stopped = false;
  /** Rule 5: how many entries the opening read sent before it was live. */
  private opening = 0;
  /** Why the opening read ended, if it has: said again under every redraw. */
  private ended: string | null = null;
  private readonly scrolled = () => {
    if (this.near()) void this.older();
  };

  constructor(private readonly reading: Reading<I>) {
    this.drawn = reading.make();
    reading.line.hidden = true;
    reading.scroller.addEventListener("scroll", this.scrolled, { passive: true });
    // Rule 1.
    this.following = follow(
      reading.subject,
      reading.route,
      { last: BATCH, ...undrawn(reading.subject) },
      (entry) => {
        const item = reading.unwrap(entry);
        if (!item) return;
        // Rule 10.
        if (this.again(item)) return;
        if (!this.live) this.opening += 1;
        this.held.push(item);
        this.drawn.push(item);
        reading.seen(item);
      },
      (why) => {
        this.ended = why;
        this.drawn.note(why);
        this.began();
      },
      () => this.began(),
    );
  }

  /** Rule 9: stop the opening read, and take nothing more. */
  stop(): void {
    this.stopped = true;
    this.following.stop();
    this.drawn.dispose();
    this.reading.scroller.removeEventListener("scroll", this.scrolled);
    this.reading.line.hidden = true;
  }

  /** Rules 3, 5 and 6: the opening read is live, or over. */
  private began(): void {
    if (this.live) return;
    this.live = true;
    // Rule 5.
    if (this.opening < BATCH) this.more = false;
    this.reading.loaded();
    this.settle(0);
  }

  /** Rule 2: whether the log is scrolled to within `NEAR` of its top. */
  private near(): boolean {
    const { scroller } = this.reading;
    // A reversed column counts its scroll from the bottom, downwards from nothing.
    return Math.abs(scroller.scrollTop) >= scroller.scrollHeight - scroller.clientHeight - NEAR;
  }

  /** Rule 6: once what was drawn has its height, ask for the next batch where there is nothing to scroll to ask by. */
  private settle(was: number): void {
    requestAnimationFrame(() => {
      if (this.stopped || !this.more) return;
      const { scroller } = this.reading;
      const short = scroller.scrollHeight <= scroller.clientHeight + 1;
      const same = was > 0 && scroller.scrollHeight <= was;
      if (short || same) void this.older();
    });
  }

  /** Rules 2 to 8: one batch of older entries, asked for and drawn. */
  private async older(): Promise<void> {
    // Rules 3, 5 and 9.
    if (this.loading || !this.live || !this.more || this.stopped) return;
    const oldest = this.held[0]?.logs_index;
    if (oldest === undefined || oldest <= 1) {
      this.more = false;
      return;
    }
    const { reading } = this;
    this.loading = true;
    reading.line.classList.remove("failed");
    reading.line.textContent = "loading earlier entries…";
    reading.line.hidden = false;
    const was = reading.scroller.scrollHeight;
    let failed: string | null = null;
    let drew = false;
    try {
      const batch = await older(reading.subject, reading.route, oldest - 1, { last: BATCH, ...undrawn(reading.subject) });
      // Rule 9.
      if (this.stopped) return;
      // Rule 5.
      if (batch.length < BATCH) this.more = false;
      const items = batch.map(reading.unwrap).filter((item): item is I => item !== null);
      if (items.length > 0) {
        // Rule 8.
        this.held = [...items, ...this.held];
        for (const item of items) reading.seen(item);
        this.redraw();
        drew = true;
      }
    } catch (error) {
      failed = error instanceof Error ? error.message : String(error);
    } finally {
      this.loading = false;
    }
    if (this.stopped) return;
    // Rule 4.
    reading.line.hidden = failed === null;
    if (failed !== null) {
      reading.line.classList.add("failed");
      reading.line.textContent = `earlier entries could not be loaded: ${failed}`;
      return;
    }
    // Rule 6.
    this.settle(drew ? was : 0);
    if (!drew && this.more) void this.older();
  }

  /** Rule 10: whether `item` is an entry held, sent again; if so it is put in its place and drawn. */
  private again(item: I): boolean {
    const latest = this.held[this.held.length - 1];
    if (latest === undefined || item.logs_index > latest.logs_index) return false;
    for (let at = this.held.length - 1; at >= 0; at -= 1) {
      const held = this.held[at];
      if (held === undefined || held.logs_index < item.logs_index) return false;
      if (held.logs_index !== item.logs_index) continue;
      this.held[at] = item;
      if (!this.drawn.again(item)) this.redraw();
      return true;
    }
    return false;
  }

  /** Rules 7 and 8: every entry held, drawn again from the first. */
  private redraw(): void {
    const { reading } = this;
    const at = reading.scroller.scrollTop;
    this.drawn.dispose();
    reading.log.replaceChildren();
    this.drawn = reading.make();
    for (const item of this.held) this.drawn.push(item);
    if (this.ended !== null) this.drawn.note(this.ended);
    // Rule 7.
    reading.scroller.scrollTop = at;
  }
}
