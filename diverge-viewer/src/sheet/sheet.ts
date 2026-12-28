// The bottom sheet: one entity's log, files and console, in HTML over the map.

import type { Route } from "../lib/wire";
import type { Capacity, Entity, Subject } from "../world/model";
import { CapacityPane } from "./capacity";
import { CompartmentWatch, type Listed, type Scope, SCOPES } from "./compartments";
import { Composer } from "./composer";
import { type Container, Console } from "./console";
import { DatabasePane } from "./database";
import { FrontendPane } from "./frontend";
import { Files } from "./files";
import { TemplatePane } from "./template";
import { Fold } from "./fold";
import { History } from "./history";
import type { Entry } from "./log";
import { ToolFold } from "./tool_fold";
import "./sheet.css";

/** The sheet's height when it opens, and the least and most it may be dragged to, in hundredths of the window. */
const HEIGHT = 40;
const LEAST = 20;
const MOST = 90;

/** What the sheet is opened on: the entity, the tools' image names by template id — what a tool that sent a message is called — and the route to the civilization it is on. */
export type Opened = { entity: Entity; images: Map<string, string>; route: Route };

/** The sheet's tabs: seven an entity has or not, and one for each of its container's compartments that exists. */
export type Tab = "logs" | "template" | "files" | "console" | "frontend" | "civilization" | "capacity" | "db-instance" | "db-template" | "db-image";

/** Every tab, in the order the header shows them. */
const TABS = ["logs", "template", "files", "console", "frontend", "civilization", "capacity", "db-instance", "db-template", "db-image"] as const;

/** A compartment's tab, by its scope. */
const DB: Record<Scope, Tab> = { instance: "db-instance", template: "db-template", image: "db-image" };

/**
 * The tabs an entity has, in order: logs with a log, a template for
 * an agent or a tool, a filesystem with files, a console with a
 * container, a frontend with one, a civilization tab for a
 * civilization, and a capacity tab for a provider. A provider has its
 * capacity alone: no log, no files, no container of its own; a
 * civilization has its own tab alone.
 */
export function tabsOf(entity: Entity): Tab[] {
  const tabs: Tab[] = [];
  if (entity.subject) tabs.push("logs");
  if (entity.template) tabs.push("template");
  if (entity.files) tabs.push("files");
  if (container(entity)) tabs.push("console");
  if (entity.frontend) tabs.push("frontend");
  if (entity.civilization) tabs.push("civilization");
  if (entity.capacity) tabs.push("capacity");
  return tabs;
}

/** The entity's container, when it runs in one: an agent or a tool. */
function container(entity: Entity): Container | null {
  return entity.files ?? null;
}

/** The tab last chosen, for the page: the next sheet opens on it when it has it. */
let chosen: Tab = "logs";

/** A template and an index, as the header shows them: the template's first eight characters. */
const short = (template: string, index: number) => `${template.slice(0, 8)} #${index}`;

/**
 * The header's second line: an agent's template and index; a tool's
 * template and whose it is — the agent it is for, or `template` for
 * nobody in particular.
 */
function subline(subject: Subject): string {
  switch (subject.type) {
    case "account":
      return subject.issuer;
    case "agent":
      if ("template" in subject) return short(subject.template, subject.index);
      return subject.name;
    case "tool": {
      const owner = subject.owner;
      const whose = owner === "template" ? "template" : "template" in owner.agent ? short(owner.agent.template, owner.agent.index) : owner.agent.name;
      return `${subject.template.slice(0, 8)} · ${whose}`;
    }
  }
}

/**
 * The sheet: closed until `open`, one entity at a time.
 *
 * The rules:
 *
 * 1. It lies along the bottom of the window, the full width, `HEIGHT`
 *    hundredths tall; its handle drags it between `LEAST` and `MOST`.
 * 2. Its header names the entity (`subline`; else, a provider's or a
 *    civilization's, its `line` — a provider's direction and where the
 *    civilization stands with it, a civilization's account there and whether
 *    the civilization is connected to it; else its detail), and
 *    its green dot, lit exactly while its node on the board is bright
 *    (`bright`, then `told`): an agent or a tool deployed, an account,
 *    a provider or a civilization connected;
 *    its tabs, `logs`, `template`, `filesystem`, `console`, `frontend`, `civilization` and `capacity`, those it has, shown
 *    however many it has, one among them; the fill button; and ✕, which
 *    closes it and tells `closed`.
 * 3. An entity with a log (`subject`) has the logs tab, an agent or a
 *    tool (`template`) the template tab, one with files (`files`) the
 *    filesystem tab, one with a container (an agent or a tool) the
 *    console tab, a tool whose
 *    image declares a frontend (`frontend`) the frontend tab — never an agent, which has none — a civilization
 *    (`civilization`) the civilization tab alone, a provider (`capacity`) the
 *    capacity tab alone (`tabsOf`). It opens on
 *    the tab last chosen (`chosen`) if it has it, else on the first it
 *    has. A tab's read starts the first time it is shown and runs until
 *    the sheet closes; closing stops every one and empties every one.
 *    Opening while open closes first. Every read is served on the
 *    civilization the opened route reaches (`Opened.route`), as the board's
 *    own lists are. A link pressed opens on the tab it names, or
 *    turns the open sheet to it (`choose`), and that tab is the one
 *    last chosen from then on. The sheet says which board it is of
 *    (`data-board`), so a link in what it draws is read against that
 *    board's civilization.
 * 4. The logs tab holds the log (`History`, over the root `logs`
 *    read): its last entries first, every new one as it is kept, and
 *    the ones before a batch at a time as it is scrolled to its top,
 *    one load at a time — drawn by
 *    `Fold` for an agent, `ToolFold` for a tool — this civilization's or
 *    another's — or an account (whose log is commands
 *    alone), each entry unwrapped from its kind. A line at its top
 *    (`earlier`) says a batch is on its way, or could not be had. It is held at its bottom while the opening read comes in: it
 *    cannot be scrolled (`loading`) until the read is live, or ends.
 *    Then it stays tethered to its bottom as it grows, and holds still
 *    once scrolled up, until scrolled back down. The tether is the
 *    page's own: the body is a reversed column, whose resting place is
 *    its bottom, and the browser's scroll anchoring keeps what is read
 *    in place above it.
 * 5. The filesystem tab is `Files`, scrolled from its top.
 * 6. The console tab is `Console`: one shell, opened the first time
 *    the tab is shown and closed — killed — with the sheet, or when it
 *    swaps to another entity; the keys go to it while it is shown.
 * 7. The frontend tab is `FrontendPane`: the program's own page in a
 *    frame, served the first time the tab is shown and ended with the
 *    sheet, or when it swaps to another entity — every connection it
 *    had open closed, so it holds the container up no more.
 * 8. Nothing pressed on the sheet reaches the map beneath.
 * 9. The fill button (⤢) makes the sheet fill the whole window, every
 *    tab with it, its handle hidden; pressed again (⤡) it is back at
 *    the height it was dragged to. Closing ends the fill, so the next
 *    sheet opens along the bottom.
 * 10. The civilization tab is one button, "Open <name>": pressing it tells
 *    `opening` the civilization's record's ID and its name, and the board
 *    opens that civilization's own tab of the window.
 * 11. `dispose` closes the sheet and takes it out of the page: what a
 *    board does as its tab of the window closes.
 * 12. An agent's logs tab holds its `Composer` too: the box that writes
 *    to the agent under the log, and the messages sent and not yet in
 *    the log at its bottom, handed every item the log brings (`seen`).
 *    It is made on open, with the opened route and the agent, and
 *    disposed of on close or a swap; the messages stay in the outbox,
 *    and show again when the agent's sheet next opens.
 * 13. The capacity tab is `CapacityPane`: what the civilization could still
 *    use on the provider, as its list last had it. The board hands
 *    the sheet each later one the list brings (`capacity`), which the
 *    open provider's pane follows; one for any other node is dropped.
 * 14. An agent's or a tool's sheet follows the Postgres compartments its
 *    container reaches (`CompartmentWatch`, over the entity's
 *    `compartments`) for as long as it is open, and has a tab for each
 *    that exists — `db · instance`, `db · template`, `db · image` —
 *    shown and hidden as they are made and deleted, the sheet staying
 *    on the tab it is on. Each is a `DatabasePane`, made the first time
 *    its tab is shown, connected only while the list has it. One
 *    deleted while on screen says so, and its tab goes once left; one
 *    deleted while not, goes. These tabs are no link's.
 * 15. The template tab is `TemplatePane`: the template the agent or
 *    the tool was made from, as JSON, asked for the first time the
 *    tab is shown and emptied with the sheet, or when it swaps to
 *    another entity. It comes after the logs and before the
 *    filesystem, and is no link's.
 */
export class Sheet {
  private readonly root: HTMLElement;
  private readonly title: HTMLElement;
  private readonly sub: HTMLElement;
  private readonly live: HTMLElement;
  private readonly tabs: HTMLElement;
  private readonly tab: Record<Tab, HTMLButtonElement>;
  private readonly thread: HTMLElement;
  private readonly body: HTMLElement;
  private readonly log: HTMLElement;
  private readonly pane: HTMLElement;
  private readonly made: HTMLElement;
  private readonly shell: HTMLElement;
  private readonly site: HTMLElement;
  private readonly door: HTMLElement;
  private readonly room: HTMLElement;
  private readonly enter: HTMLButtonElement;
  private opened: Opened | null = null;
  private readonly earlier: HTMLElement;
  private history: { stop(): void } | null = null;
  private files: Files | null = null;
  private template: TemplatePane | null = null;
  private console: Console | null = null;
  private frontend: FrontendPane | null = null;
  private meter: CapacityPane | null = null;
  private composer: Composer | null = null;
  /** Rule 14: each compartment's pane, the list followed, what it lists now, and the tab shown. */
  private readonly vault: Record<Scope, HTMLElement>;
  private readonly databases = new Map<Scope, DatabasePane>();
  private watch: CompartmentWatch | null = null;
  private present = new Map<Scope, Listed>();
  private current: Tab | null = null;
  private readonly fill: HTMLButtonElement;
  private height = HEIGHT;
  private full = false;

  constructor(
    board: string,
    private readonly closed: () => void,
    private readonly bright: (key: string) => boolean,
    private readonly opening: (id: string, label: string) => void,
  ) {
    this.root = document.createElement("section");
    this.root.className = "sheet";
    this.root.dataset.board = board;
    this.root.hidden = true;
    const handle = document.createElement("div");
    handle.className = "handle";
    const head = document.createElement("header");
    this.live = document.createElement("span");
    this.live.className = "live";
    this.title = document.createElement("span");
    this.title.className = "title";
    this.sub = document.createElement("span");
    this.sub.className = "sub";
    // Rule 2.
    this.tabs = document.createElement("span");
    this.tabs.className = "tabs";
    const tab = (which: Tab, words: string) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "tab";
      button.textContent = words;
      button.addEventListener("click", () => {
        chosen = which;
        this.show(which);
      });
      return button;
    };
    this.tab = {
      logs: tab("logs", "logs"),
      template: tab("template", "template"),
      files: tab("files", "filesystem"),
      console: tab("console", "console"),
      frontend: tab("frontend", "frontend"),
      civilization: tab("civilization", "civilization"),
      capacity: tab("capacity", "capacity"),
      "db-instance": tab("db-instance", "db · instance"),
      "db-template": tab("db-template", "db · template"),
      "db-image": tab("db-image", "db · image"),
    };
    this.tabs.append(...TABS.map((which) => this.tab[which]));
    // Rule 9.
    this.fill = document.createElement("button");
    this.fill.className = "fill";
    this.fill.type = "button";
    this.fill.addEventListener("click", () => this.filled(!this.full));
    const exit = document.createElement("button");
    exit.className = "exit";
    exit.type = "button";
    exit.textContent = "✕";
    exit.title = "Close";
    exit.addEventListener("click", () => {
      this.close();
      this.closed();
    });
    head.append(this.live, this.title, this.sub, this.tabs, this.fill, exit);
    // Rules 4 and 12: the log, and an agent's composer under it.
    this.thread = document.createElement("div");
    this.thread.className = "thread";
    this.body = document.createElement("div");
    this.body.className = "body";
    // Rule 4.
    this.log = document.createElement("div");
    this.log.className = "log";
    // The body is a reversed column: the line is its last child, and so at its top.
    this.earlier = document.createElement("div");
    this.earlier.className = "note earlier";
    this.earlier.hidden = true;
    this.body.append(this.log, this.earlier);
    this.thread.append(this.body);
    // Rule 5.
    this.pane = document.createElement("div");
    this.pane.className = "files";
    // Rule 15.
    this.made = document.createElement("div");
    this.made.className = "template";
    // Rule 6.
    this.shell = document.createElement("div");
    this.shell.className = "console";
    // Rule 7.
    this.site = document.createElement("div");
    this.site.className = "frontend";
    // Rule 10.
    this.door = document.createElement("div");
    this.door.className = "civilization";
    this.enter = document.createElement("button");
    this.enter.type = "button";
    this.enter.addEventListener("click", () => {
      const entity = this.opened?.entity;
      if (entity?.civilization) this.opening(entity.civilization.id, entity.label);
    });
    this.door.append(this.enter);
    // Rule 13.
    this.room = document.createElement("div");
    this.room.className = "capacity";
    // Rule 14.
    const vault = (scope: Scope) => {
      const el = document.createElement("div");
      el.className = "database";
      el.dataset.scope = scope;
      return el;
    };
    this.vault = { instance: vault("instance"), template: vault("template"), image: vault("image") };
    this.root.append(handle, head, this.thread, this.made, this.pane, this.shell, this.site, this.door, this.room, ...SCOPES.map((scope) => this.vault[scope]));
    this.drag(handle);
    this.filled(false);
    document.body.append(this.root);
  }

  /** Rule 3: turn the open sheet to a tab it has. */
  choose(tab: Tab): void {
    const entity = this.opened?.entity;
    if (!entity || !tabsOf(entity).includes(tab)) return;
    chosen = tab;
    this.show(tab);
  }

  /** Rule 3. With `tab`, a tab the entity has, it opens on that one. */
  open(opened: Opened, tab?: Tab): void {
    this.close();
    const { entity } = opened;
    this.opened = opened;
    this.title.textContent = entity.label;
    this.sub.textContent = entity.subject ? subline(entity.subject) : (entity.line ?? entity.detail);
    this.live.classList.toggle("on", this.bright(entity.key));
    const tabs = tabsOf(entity);
    if (tab !== undefined && tabs.includes(tab)) chosen = tab;
    this.tabs.hidden = tabs.length === 0;
    for (const which of TABS) this.tab[which].hidden = !tabs.includes(which);
    // Rule 12.
    const subject = entity.subject;
    if (subject?.type === "agent") {
      const agent = "template" in subject ? { template: subject.template, index: subject.index } : { name: subject.name };
      this.composer = new Composer(opened.route, agent, entity.key);
      this.body.prepend(this.composer.strip);
      this.thread.append(this.composer.root);
    }
    // Rule 14.
    if (entity.compartments && entity.compartments.length > 0) this.watch = new CompartmentWatch(entity.compartments, opened.route, (listed) => this.compartments(listed));
    this.filled(false);
    this.root.hidden = false;
    this.show(tabs.includes(chosen) ? chosen : (tabs[0] ?? "logs"));
  }

  /**
   * Rule 14: the compartments the list has now. A tab is shown for each
   * one listed, and for the one on screen whatever happens to it; one
   * deleted while on screen says so, and its tab goes once left.
   */
  private compartments(listed: Map<Scope, Listed>): void {
    this.present = listed;
    for (const scope of SCOPES) {
      const pane = this.databases.get(scope);
      const shown = this.current === DB[scope];
      if (pane && !listed.has(scope) && !pane.gone) {
        if (shown) pane.lose();
        else this.forget(scope);
      }
      // Made again while its deletion was on screen: a fresh pane over it.
      if (pane?.gone && listed.has(scope) && shown) {
        this.forget(scope);
        this.openDatabase(scope);
      }
    }
    this.buttons();
  }

  /** Rule 14: each compartment's button, shown while it is listed or on screen. */
  private buttons(): void {
    for (const scope of SCOPES) this.tab[DB[scope]].hidden = !(this.present.has(scope) || this.current === DB[scope]);
  }

  /** Rule 14: a compartment's pane, made over what the list has of it. */
  private openDatabase(scope: Scope): void {
    const listed = this.present.get(scope);
    const opened = this.opened;
    if (!listed || !opened || this.databases.has(scope)) return;
    this.databases.set(scope, new DatabasePane(this.vault[scope], listed, opened.route));
  }

  /** Rule 14: a compartment's pane, ended. */
  private forget(scope: Scope): void {
    this.databases.get(scope)?.dispose();
    this.databases.delete(scope);
  }

  /** Rule 2: a node's brightness changed; the open one's dot follows it. */
  told(key: string, on: boolean): void {
    if (this.opened?.entity.key === key) this.live.classList.toggle("on", on);
  }

  /**
   * Rule 13: a provider's capacity, as its list has it now. The open
   * provider's is kept for the tab's first showing and handed to its
   * pane once shown; any other node's is dropped.
   */
  capacity(key: string, capacity: Capacity): void {
    const opened = this.opened;
    if (opened?.entity.key !== key) return;
    this.opened = { ...opened, entity: { ...opened.entity, capacity } };
    this.meter?.set(capacity);
  }

  /** Rule 3: stop, empty and hide. Closing a closed sheet does nothing. */
  close(): void {
    this.history?.stop();
    this.history = null;
    this.log.replaceChildren();
    this.files?.dispose();
    this.files = null;
    this.template?.dispose();
    this.template = null;
    this.console?.dispose();
    this.console = null;
    this.frontend?.dispose();
    this.frontend = null;
    this.meter?.dispose();
    this.meter = null;
    this.composer?.dispose();
    this.composer = null;
    // Rule 14.
    this.watch?.stop();
    this.watch = null;
    for (const scope of SCOPES) this.forget(scope);
    this.present = new Map();
    this.current = null;
    this.opened = null;
    this.root.hidden = true;
    this.filled(false);
  }

  /** Rule 11. */
  dispose(): void {
    this.close();
    this.root.remove();
  }

  /** Rule 9: fill the window, or lie along the bottom at the dragged height. */
  private filled(full: boolean): void {
    this.full = full;
    this.root.classList.toggle("full", full);
    this.root.style.height = full ? "100vh" : `${this.height}vh`;
    this.fill.textContent = full ? "⤡" : "⤢";
    this.fill.title = full ? "Restore" : "Fill the window";
  }

  /** Rule 3: show one tab, starting its read the first time. */
  private show(which: Tab): void {
    const opened = this.opened;
    if (!opened) return;
    // Rule 14: a deleted compartment's pane, left, is ended, and its tab goes.
    const left = this.current;
    this.current = which;
    for (const scope of SCOPES) {
      if (left === DB[scope] && which !== left && this.databases.get(scope)?.gone) this.forget(scope);
      this.vault[scope].hidden = which !== DB[scope];
      if (which === DB[scope]) this.openDatabase(scope);
    }
    this.buttons();
    for (const tab of TABS) this.tab[tab].classList.toggle("on", which === tab);
    this.thread.hidden = which !== "logs";
    this.made.hidden = which !== "template";
    this.pane.hidden = which !== "files";
    this.shell.hidden = which !== "console";
    this.site.hidden = which !== "frontend";
    this.door.hidden = which !== "civilization";
    this.room.hidden = which !== "capacity";
    const { subject, files } = opened.entity;
    const { route } = opened;
    if (which === "logs" && subject && !this.history) this.logs(subject, route, opened.images);
    // Rule 15.
    const template = opened.entity.template;
    if (which === "template" && template && !this.template) this.template = new TemplatePane(this.made, template, route);
    if (which === "files" && files && !this.files) this.files = new Files(this.pane, files, route);
    if (which === "console") {
      const shell = container(opened.entity);
      if (shell && !this.console) this.console = new Console(this.shell, shell, route);
      this.console?.shown();
    }
    const site = opened.entity.frontend;
    if (which === "frontend" && site && !this.frontend) this.frontend = new FrontendPane(this.site, site, route);
    // Rule 10.
    if (which === "civilization") this.enter.textContent = `Open ${opened.entity.label}`;
    // Rule 13.
    const capacity = opened.entity.capacity;
    if (which === "capacity" && capacity && !this.meter) this.meter = new CapacityPane(this.room, capacity);
  }

  /** Rule 4. */
  private logs(subject: Subject, route: Route, images: Map<string, string>): void {
    this.body.classList.add("loading");
    // The dot is the node's brightness (rule 2), never the log's.
    const live = () => {};
    const loaded = () => this.body.classList.remove("loading");
    const place = { scroller: this.body, log: this.log, line: this.earlier, subject, route, loaded };
    if (subject.type === "agent") {
      this.history = new History({
        ...place,
        make: () => new Fold(this.log, images, live),
        unwrap: (entry: Entry) => ("agent" in entry ? entry.agent : null),
        seen: (item) => this.composer?.seen(item),
      });
    } else {
      const tool = (entry: Entry) =>
        "tool" in entry ? entry.tool : "account" in entry ? entry.account : null;
      this.history = new History({
        ...place,
        make: () => new ToolFold(this.log, live),
        unwrap: tool,
        seen: () => {},
      });
    }
  }

  /** Rule 1: the handle's drag sets the height. */
  private drag(handle: HTMLElement): void {
    handle.addEventListener("pointerdown", (down) => {
      handle.setPointerCapture(down.pointerId);
      const move = (e: PointerEvent) => {
        const share = ((window.innerHeight - e.clientY) / window.innerHeight) * 100;
        this.height = Math.min(MOST, Math.max(LEAST, share));
        this.root.style.height = `${this.height}vh`;
      };
      const up = () => {
        handle.removeEventListener("pointermove", move);
        handle.removeEventListener("pointerup", up);
        handle.removeEventListener("pointercancel", up);
      };
      handle.addEventListener("pointermove", move);
      handle.addEventListener("pointerup", up);
      handle.addEventListener("pointercancel", up);
    });
  }
}
