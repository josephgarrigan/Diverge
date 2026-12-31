// The board scene: every entity as a node on a bold crossing of the
// theme's grid, dragged to whichever free one its owner wants. It
// follows the civilization: what is made appears, what changes is
// redrawn, what is deleted goes. One board per tab of the window: Home,
// our own civilization, and each civilization opened along a route.

import * as Phaser from "phaser";
import { HOME_ID, forgetAll, keep, kept } from "../lib/keep";
import { type Cell, cellKey, nearestFree, toPoint } from "../grid/cells";
import { type Edge, edges } from "../grid/edges";
import { type Links, makeLinks } from "../grid/links";
import { type Here, makeHere } from "../grid/here";
import { type Lit, makeLit } from "../grid/live";
import { makeNodes, type Node, type Nodes, setAt, setDim, setShown, where } from "../grid/nodes";
import { place, placeOne } from "../grid/place";
import { type Pulses, pulses } from "../grid/pulses";
import type { Route } from "../lib/wire";
import { notice } from "../lib/notice";
import { naming } from "../requests/hub";
import { Sheet, type Tab, tabsOf } from "../sheet/sheet";
import { names } from "../world/link";
import { follow } from "../world/live";
import { accountKey, agentKey, civilizationKey, type Entity, formOf, type Kind, type Model, model, providerKey, providerLive, toolKey } from "../world/model";
import type { Snapshot } from "../world/snapshot";
import type { Watching } from "../world/watch";
import { controls } from "./camera";
import { ACTIVE, type Bounds, type Counts, FOCUS, GO, type Going, HOVER, KINDS, type Kinds, LINES, type Lines, OPEN, type Opening, OUTLINE, OUTLINER, type Outline, SELECTED, STATUS, type Status } from "./status";


/** How long the view takes to bring a node the outliner chose to its middle, in milliseconds. */
const PAN = 400;

/**
 * The board: Home, started by the backdrop, which starts the UI scene
 * over itself; or a civilization's, added by the tab strip (`tabs`) with the
 * route to it (`Opening`).
 *
 * The rules:
 *
 * 1. The civilization the board's route reaches is followed (`follow`): its
 *    lists kept open, the world handed on as it changes. Until every
 *    list has been whole once, the board waits.
 * 2. Every entity is a node at its first place (`place`), every edge
 *    (`edges`) — call, attachment, creator — a line under them, side by
 *    side in lanes, each bowed (`makeLinks`). A node dragged takes its
 *    lines, its corners and its pulses with it. The outliner shows and
 *    hides each type of line (`LINES`) and each kind of node (`KINDS`),
 *    made-by lines hidden at first (rule 7 shows a node's own); a hidden node
 *    takes its lines and pulses with it, and closes its sheet if it was
 *    open.
 * 3. Every later world is drawn against the board (`apply`): an entity
 *    new to it is a node at its own place (`placeOne`), one gone from it
 *    is removed with its lines — its sheet closed if it was open — and
 *    one still in it is relabelled; the lines are the world's edges
 *    now. A node that stays keeps where it stands. The outliner's counts
 *    are the world's.
 * 4. Every node is lit as the world says (`light`): bright or faint,
 *    traced while it works; pulses run as the events tell
 *    (`pulses`), after the world that holds their line is drawn.
 * 5. Clicking any node opens its sheet — its tabs, those it has, or
 *    none: a provider's or a civilization's is its header alone — and puts the gold corners round it (`makeHere`); clicking another swaps the sheet and the corners;
 *    clicking the same one again, or the sheet's ✕, closes it.
 * 6. A node stands on a bold crossing of the grid, one node to a
 *    crossing, and is moved by dragging it and by nothing else: the
 *    board never arranges itself. Where it was put is kept (`keep`),
 *    as its crossing's column and row, by the ID of the civilization
 *    the board shows (`cellsName`) and the node's key: written once a
 *    drag has ended, never while one goes on, and read when the board
 *    is first drawn and when a node comes later. A node with no
 *    crossing kept stands where `place` and `placeOne` stand it; one
 *    whose kept crossing another node has taken since stands on the
 *    free crossing nearest it. Places kept in pixels, from before the
 *    grid, are deleted (`forgetAll`) and nothing is made of them.
 * 7. The hovered node, else the one whose sheet is open, is focused:
 *    its lines stay bright, its made-by lines show — who made it and
 *    what it made — and the rest are faint (`Links.focus`), and every
 *    node it has no line to is dimmed (`setDim`). A row hovered
 *    in the outliner (`HOVER`) focuses its node as hovering it does.
 * 8. The outliner is told every node (`OUTLINE`) with its brightness,
 *    as each world is drawn, and the node whose sheet is open
 *    (`SELECTED`). A row chosen in it (`FOCUS`) brings its node, if
 *    shown, to the view's middle over `PAN`, and opens its sheet as
 *    clicking it would — or keeps it open, if it is open already. The
 *    view neither pans nor zooms for a press or a wheel over the
 *    outliner (`OUTLINER`).
 * 9. Its route (`Opening.route`, `[]` for Home) is on every request it
 *    and its sheet make; a civilization's sheet opens that civilization's tab
 *    (`OPEN`) with the route one hop longer, and its name added.
 * 10. Only the board shown (`ACTIVE`) speaks to the outliner: what it
 *    would write of `STATUS`, `OUTLINE` and `SELECTED` is kept (`say`)
 *    and written only while it is shown, and all of it again when it
 *    wakes; `FOCUS`, `HOVER` and pulses are its alone. Which
 *    lines and kinds are shown (`LINES`, `KINDS`) is every board's
 *    alike, set by the first. Put to sleep, it closes its sheet; its
 *    lists stay open and its world current. Shut down — its tab closed —
 *    its lists close and its sheet leaves the page.
 * 11. Its sheet says which board it is of, so a `diverge://` link in
 *    what the sheet draws is read against this board's civilization.
 * 12. A link relative to this board (`GO`, sent once the strip has
 *    shown it) is gone to (`go`): the node whose subject the link
 *    names (`names`) is selected as a click selects it, and its sheet
 *    opened on the tab the link names. A board not drawn yet, a thing
 *    that is not on it, a node the outliner hides, and a tab the thing
 *    has not, are each said (`notice`), and nothing is done.
 */
export class Board extends Phaser.Scene {
  private sheet: Sheet | null = null;
  /** Every listed node's brightness, by key: deployed or connected. */
  private readonly bright = new Map<string, boolean>();
  private here: Here | null = null;
  /** The zoom the nodes' names were last fitted to. */
  private fitted = 0;
  private selected: string | null = null;
  private hovered: string | null = null;
  private nodes: Nodes | null = null;
  private links: Links | null = null;
  private edges: Edge[] = [];
  private images = new Map<string, string>();
  private following: Watching | null = null;
  private lit: Lit | null = null;
  private pulses: Pulses | null = null;
  /** What each node was last lit with, so a world that changes nothing about it relights nothing. */
  private readonly litWith = new Map<string, string>();
  /** Rule 9: the route to the civilization this board shows, and each civilization's name along it. */
  private route: Route = [];
  private labels: string[] = [];
  /** Rule 6: the crossing each node was last put on, by its key, as `[col, row]`: what was kept, and what this run has added. */
  private cells = new Map<string, [number, number]>();
  /** Rule 10: the last of each value the board would tell the outliner, by registry key. */
  private readonly said = new Map<string, unknown>();

  constructor(key = "board") {
    super(key);
  }

  /** Rule 9: Home, unless a route is given. */
  init(data: Partial<Opening>) {
    this.route = data.route ?? [];
    this.labels = data.labels ?? [];
  }

  create() {
    // Rule 6: the places kept in pixels, from before the grid.
    forgetAll("places:");
    this.say(STATUS, { kind: "waiting", reason: null } satisfies Status);
    // Rule 10: set by the first board, shared by the rest.
    if (this.registry.get(LINES) === undefined) this.registry.set(LINES, { call: true, attachment: true, creator: true, ...(kept<Partial<Lines>>("lines") ?? {}) } satisfies Lines);
    if (this.registry.get(KINDS) === undefined) this.registry.set(KINDS, { account: true, agent: true, tool: true, provider: true, civilization: true, ...(kept<Partial<Kinds>>("kinds") ?? {}) } satisfies Kinds);
    this.say(OUTLINE, [] satisfies Outline);
    this.say(SELECTED, null);
    if (this.route.length === 0) this.scene.launch("ui");
    const show = (_parent: unknown, value: Lines) => {
      this.links?.show(value);
      this.refocus();
    };
    this.registry.events.on(`changedata-${LINES}`, show);
    const shown = (_parent: unknown, value: Kinds) => this.showKinds(value);
    this.registry.events.on(`changedata-${KINDS}`, shown);
    // Rule 10: the outliner's words are the shown board's alone.
    const focus = (key: string) => this.awake() && this.focus(key);
    this.game.events.on(FOCUS, focus);
    const hoverKey = (key: string | null) => this.awake() && this.hoverKey(key);
    this.game.events.on(HOVER, hoverKey);
    // Rule 12: a link relative to this board, which the strip has shown.
    const go = (going: Going) => going.board === this.scene.key && this.go(going);
    this.game.events.on(GO, go);
    // Rule 10: asleep, the sheet closed; awake, the outliner told it all again.
    const slept = () => {
      if (this.selected !== null) {
        this.sheet?.close();
        this.deselect();
      }
      this.hovered = null;
      this.refocus();
    };
    this.events.on("sleep", slept);
    const woke = () => {
      for (const [key, value] of this.said) this.registry.set(key, value);
    };
    this.events.on("wake", woke);
    // The window resized: what was at the middle of the view stays at
    // its middle. A camera made wider keeps its left edge where it
    // was, which would slide the world sideways by half the change.
    const resized = (_game: unknown, _base: unknown, _display: unknown, wasWide: number, wasTall: number) => {
      const camera = this.cameras.main;
      camera.scrollX -= (camera.width - wasWide) / 2;
      camera.scrollY -= (camera.height - wasTall) / 2;
    };
    this.scale.on("resize", resized);
    this.events.once("shutdown", () => {
      this.scale.off("resize", resized);
      this.game.events.off(FOCUS, focus);
      this.game.events.off(HOVER, hoverKey);
      this.game.events.off(GO, go);
      this.events.off("sleep", slept);
      this.events.off("wake", woke);
      this.following?.stop();
      this.sheet?.dispose();
      this.sheet = null;
      this.registry.events.off(`changedata-${LINES}`, show);
      this.registry.events.off(`changedata-${KINDS}`, shown);
    });
    // Rules 1 and 9.
    this.following = follow(
      this.route,
      (world) => (this.nodes ? this.apply(world) : this.draw(world)),
      (change) => this.pulses?.told(change),
      // While nothing is drawn yet: why not, for the outliner to say.
      (reason) => {
        if (!this.nodes) this.say(STATUS, { kind: "waiting", reason } satisfies Status);
      },
    );
  }

  /** Rule 10: whether this board is the one shown. */
  private awake(): boolean {
    return this.registry.get(ACTIVE) === this.scene.key;
  }

  /** Rule 10: a value for the outliner, kept, and written while this board is shown. */
  private say(key: string, value: unknown) {
    this.said.set(key, value);
    if (this.awake()) this.registry.set(key, value);
  }

  /**
   * Rule 6: a drag ended. Every node's crossing now is taken over what
   * was kept, and kept: a node that is gone keeps the crossing it had,
   * for when it is back.
   */
  private dropped() {
    const nodes = this.nodes;
    if (!nodes) return;
    for (const node of nodes.byKey.values()) this.cells.set(node.entity.key, [node.cell.col, node.cell.row]);
    keep(this.cellsName(), () => Object.fromEntries(this.cells));
  }

  /**
   * Rule 6: where a node that is not on the board yet stands, given the
   * crossings already `taken`, which it is added to. The rules:
   *
   * 1. A node with a crossing kept stands there, or, when another node
   *    has taken it since, on the free crossing nearest it.
   * 2. A node with none kept stands where a node that comes later does
   *    (`placeOne`), beside or below the ones already standing.
   */
  private standOne(entity: Entity, standing: { kind: Kind; cell: Cell }[], taken: Set<string>): Cell {
    const was = this.cells.get(entity.key);
    // Rule 1, else rule 2.
    const cell = was ? nearestFree(toPoint({ col: was[0], row: was[1] }), taken) : placeOne(entity.kind, standing, taken);
    taken.add(cellKey(cell));
    standing.push({ kind: entity.kind, cell });
    return cell;
  }

  /**
   * Rule 6: the crossings kept, put over the first places `at`. The
   * world now is not the world they were kept of. The rules:
   *
   * 1. With no node that has a crossing kept, every node stands at its
   *    first place, as on a board never touched.
   * 2. Else the nodes with one kept stand first, each on it or the
   *    free crossing nearest it (`standOne`), and then the nodes with
   *    none, each where a node that comes later does, so none lands on
   *    another.
   * 3. A crossing kept of a node that is not here is left kept, for
   *    when the node is back.
   */
  private restore(entities: Entity[], at: Map<string, Cell>) {
    // Rule 1.
    if (!entities.some((entity) => this.cells.has(entity.key))) return;
    // Rule 2.
    const standing: { kind: Kind; cell: Cell }[] = [];
    const taken = new Set<string>();
    const ordered = [...entities.filter((e) => this.cells.has(e.key)), ...entities.filter((e) => !this.cells.has(e.key))];
    for (const entity of ordered) at.set(entity.key, this.standOne(entity, standing, taken));
  }

  /**
   * Rule 6: what this board's crossings are kept under: the ID of the
   * civilization it shows. A civilization's tab is its record's ID, the last of
   * its route; Home is `HOME_ID`. So a board is kept by which civilization
   * it is and as whom, whichever viewer or tab shows it.
   */
  private cellsName(): string {
    return `cells:${this.route[this.route.length - 1] ?? HOME_ID}`;
  }

  /** Rule 2: the first world. */
  private draw(read: Snapshot) {
    const made = model(read);
    this.images = made.images;
    // What a tool that makes a request of us is called, in the requests panel.
    naming(this.scene.key, made.images);
    const placed = place(made.entities);
    // Rule 6: a node with a crossing kept stands on it.
    this.cells = new Map(Object.entries(kept<Record<string, [number, number]>>(this.cellsName()) ?? {}));
    this.restore(made.entities, placed.at);
    this.here = makeHere(this);
    const nodes = makeNodes(this, made.entities, placed.at, () => this.moved(), () => this.dropped(), (entity) => this.select(entity), (node) => this.hover(node), (node) => this.unhover(node));
    this.nodes = nodes;
    this.edges = edges(read, made);
    this.links = makeLinks(this, nodes, this.edges);
    this.links.show(this.registry.get(LINES) as Lines);
    this.showKinds(this.registry.get(KINDS) as Kinds);
    this.lit = makeLit(this, nodes);
    this.pulses = pulses(this, nodes, this.links, read.events, () => this.awake());
    // Rule 9: a civilization's sheet opens its tab, one hop further along.
    this.sheet = new Sheet(
      this.scene.key,
      () => this.deselect(),
      (key) => this.bright.get(key) === true,
      (id, label) => this.game.events.emit(OPEN, { route: [...this.route, id], labels: [...this.labels, label] } satisfies Opening),
    );
    this.light(read, made);
    // The view's middle may reach the first columns and every node shown wherever it stands now.
    const reach = () => {
      const e = { left: 0, top: 0, right: placed.width, bottom: placed.height };
      for (const node of nodes.byKey.values()) {
        if (!node.image.visible) continue;
        const p = where(node);
        e.left = Math.min(e.left, p.x);
        e.top = Math.min(e.top, p.y);
        e.right = Math.max(e.right, p.x);
        e.bottom = Math.max(e.bottom, p.y);
      }
      return e;
    };
    // Rule 8: a press or a wheel over the outliner is the outliner's.
    const blocks = (x: number, y: number) => {
      const b = this.registry.get(OUTLINER) as Bounds | undefined;
      return b !== undefined && (b.held || (x >= b.x && x <= b.x + b.width && y >= b.y && y <= b.y + b.height));
    };
    controls(this, placed.width, placed.height, () => nodes.dragging(), reach, blocks);
    this.count(read, made);
  }

  /** Rule 3: a later world, drawn against the board. */
  private apply(read: Snapshot) {
    const nodes = this.nodes;
    const links = this.links;
    if (!nodes || !links) return;
    const made = model(read);
    this.images = made.images;
    // What a tool that makes a request of us is called, in the requests panel.
    naming(this.scene.key, made.images);
    const now = new Map(made.entities.map((entity) => [entity.key, entity]));
    // Gone: its sheet closed, its focus let go, its light forgotten, the node removed.
    for (const key of [...nodes.byKey.keys()]) {
      if (now.has(key)) continue;
      if (this.selected === key) {
        this.sheet?.close();
        this.deselect();
      }
      if (this.hovered === key) this.hovered = null;
      this.lit?.forget(key);
      this.litWith.delete(key);
      this.bright.delete(key);
      nodes.remove(key);
    }
    // New: a node at its own place, shown as its kind is; still there: relabelled.
    const kinds = this.registry.get(KINDS) as Kinds;
    const standing = [...nodes.byKey.values()].map((node) => ({ kind: node.entity.kind, cell: node.cell }));
    const taken = nodes.taken();
    for (const entity of made.entities) {
      if (nodes.byKey.has(entity.key)) {
        nodes.update(entity);
        continue;
      }
      // Rule 6: on the crossing it was put on before, if it was and it is free; else its own.
      setShown(nodes.add(entity, this.standOne(entity, standing, taken)), kinds[entity.kind]);
    }
    this.edges = edges(read, made);
    links.setEdges(this.edges);
    this.light(read, made);
    // The open provider's capacity, as this world has it: its sheet follows it.
    const open = this.selected ? now.get(this.selected) : undefined;
    if (open?.capacity) this.sheet?.capacity(open.key, open.capacity);
    this.moved();
    this.refocus();
    this.count(read, made);
  }

  /**
   * Rule 4: every node lit as the world says — accounts bright while
   * connected; agents and tools while deployed, a provider while
   * connected, a civilization while the civilization is connected to
   * it; the trace running
   * while it works — and the open sheet's dot told. A node whose light
   * did not change is not lit again, so its breath runs on.
   */
  private light(read: Snapshot, made: Model) {
    const lit = this.lit;
    if (!lit) return;
    const bright = new Map<string, boolean>();
    for (const a of read.accounts) bright.set(accountKey(a), a.connected);
    for (const a of read.agents) bright.set(agentKey(a), a.deployed);
    for (const t of read.tools) bright.set(toolKey(t), t.deployed);
    for (const p of read.providers) bright.set(providerKey(p), providerLive(p).on);
    for (const d of read.civilizations) bright.set(civilizationKey(d), d.connections > 0);
    for (const entity of made.entities) {
      const on = bright.get(entity.key);
      const signature = JSON.stringify([entity.live?.kind ?? null, entity.live?.on ?? null, on ?? null]);
      if (this.litWith.get(entity.key) === signature) continue;
      this.litWith.set(entity.key, signature);
      lit.set(entity.key, entity.live ?? null, on);
      if (on !== undefined && this.bright.get(entity.key) !== on) {
        this.bright.set(entity.key, on);
        this.sheet?.told(entity.key, on);
      }
    }
  }

  /** Rule 3: the outliner's counts, as the world has them; rule 8: the outliner's nodes. */
  private count(read: Snapshot, made: Model) {
    this.say(OUTLINE, made.entities.map((e) => ({ key: e.key, kind: e.kind, form: formOf(e), label: e.label, bright: this.bright.get(e.key) === true })) satisfies Outline);
    const counts: Counts = { account: 0, agent: 0, tool: 0, provider: 0, civilization: 0, call: 0, attachment: 0, creator: 0 };
    for (const e of made.entities) counts[e.kind]++;
    for (const e of this.edges) counts[e.type]++;
    this.say(STATUS, { kind: "drawn", counts, unauthorized: read.unauthorized } satisfies Status);
  }

  /** Rule 2: a node moved; its links and its corners follow. */
  private moved() {
    this.links?.redraw();
    const node = this.selected === null ? undefined : this.nodes?.byKey.get(this.selected);
    if (node) this.here?.move(where(node).x, where(node).y);
  }

  /** Every frame: when the zoom has changed, each node's name is fitted again, so it stays one size on screen. */
  update() {
    const zoom = this.cameras.main.zoom;
    if (zoom === this.fitted || !this.nodes) return;
    this.fitted = zoom;
    for (const node of this.nodes.byKey.values()) setAt(node, node.image.x, node.image.y);
  }

  /** Rule 2: show the kinds shown, and hide the rest with their lines; a hidden node's sheet closes. */
  private showKinds(kinds: Kinds) {
    const nodes = this.nodes;
    if (!nodes) return;
    for (const node of nodes.byKey.values()) setShown(node, kinds[node.entity.kind]);
    const selected = this.selected === null ? undefined : nodes.byKey.get(this.selected);
    if (selected && !selected.image.visible) {
      this.sheet?.close();
      this.selected = null;
      this.say(SELECTED, null);
      this.here?.hide();
    }
    const hovered = this.hovered === null ? undefined : nodes.byKey.get(this.hovered);
    if (hovered && !hovered.image.visible) this.hovered = null;
    this.links?.redraw();
    this.refocus();
  }

  /** Rule 7: the pointer came onto a node, so it is focused. */
  private hover(node: Node) {
    if (this.hovered === node.entity.key) return;
    this.hovered = node.entity.key;
    this.refocus();
  }

  /** Rule 7: the pointer left a node. */
  private unhover(node: Node) {
    if (this.hovered !== node.entity.key) return;
    this.hovered = null;
    this.refocus();
  }

  /**
   * Rule 12: go where a link says — the node it names selected, its
   * sheet on the tab it names. What stops it is said and nothing is
   * done: a board not drawn yet, a thing that is not on it, a node the
   * outliner hides, a tab that thing has not.
   */
  private go(going: Going) {
    const { target, tab } = going.link;
    if (!this.nodes) return notice("This civilization's board is not drawn yet.");
    const node = [...this.nodes.byKey.values()].find((one) => one.entity.subject !== undefined && names(target, one.entity.subject));
    if (!node) return notice("Nothing on this civilization is what that link names.");
    const entity = node.entity;
    if (!node.image.visible) return notice(`${entity.label} is hidden: the outliner does not show its kind.`);
    const which: Tab = tab === "filesystem" ? "files" : tab;
    if (!tabsOf(entity).includes(which)) return notice(`${entity.label} has no ${tab} tab.`);
    if (this.selected === entity.key) {
      this.centre(node);
      this.sheet?.choose(which);
      return;
    }
    this.select(entity, which);
  }

  /** Rule 5. With `tab`, its sheet opens on that tab. */
  private select(entity: Entity, tab?: Tab) {
    if (this.selected === entity.key) {
      this.sheet?.close();
      this.deselect();
      return;
    }
    const node = this.nodes?.byKey.get(entity.key);
    if (!node || !this.here) return;
    this.selected = entity.key;
    this.say(SELECTED, entity.key);
    this.here.show(formOf(entity), node.image.x, node.image.y);
    this.refocus();
    // Whatever selected it — a click on it, or its row in the outliner
    // — the view glides to it.
    this.centre(node);
    this.sheet?.open({ entity, images: this.images, route: this.route }, tab);
  }

  /** The view glides until `node` is at its middle, over `PAN`. */
  private centre(node: Node) {
    const at = where(node);
    this.cameras.main.pan(at.x, at.y, PAN, "Cubic.easeInOut");
  }

  /** Rule 5: the sheet closed, so nothing is selected. */
  private deselect() {
    this.selected = null;
    this.say(SELECTED, null);
    this.here?.hide();
    this.refocus();
  }

  /** Rule 8: a row chosen in the outliner. */
  private focus(key: string) {
    const node = this.nodes?.byKey.get(key);
    if (!node || !node.image.visible) return;
    // Selecting it centres it; one selected already is centred again.
    if (this.selected !== key) this.select(node.entity);
    else this.centre(node);
  }

  /** Rule 7: a row hovered in the outliner, or left. */
  private hoverKey(key: string | null) {
    const node = key === null ? undefined : this.nodes?.byKey.get(key);
    const next = node?.image.visible ? key : null;
    if (this.hovered === next) return;
    this.hovered = next;
    this.refocus();
  }

  /** Rule 7. */
  private refocus() {
    const focused = this.hovered ?? this.selected;
    this.links?.focus(focused);
    const nodes = this.nodes;
    if (!nodes) return;
    const near = focused === null ? null : (this.links?.touching(focused) ?? new Set<string>());
    for (const node of nodes.byKey.values()) setDim(node, near !== null && node.entity.key !== focused && !near.has(node.entity.key));
  }
}
