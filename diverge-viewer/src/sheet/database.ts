// A compartment's tab: its database, explored with SQL, read-only.

import { PostgreSQL, type SQLNamespace, sql } from "@codemirror/lang-sql";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { Compartment as Configurable, EditorSelection, Prec } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import { civilization } from "@diverge/sdk";
import { tags } from "@lezer/highlight";
import { invoke } from "@tauri-apps/api/core";
import { basicSetup } from "codemirror";
import { type Route, relayed } from "../lib/wire";
import type { Listed } from "./compartments";
import { scopeOf } from "./compartments";

/** A column of an answer: its name and its type's. */
type Column = { name: string; type: string };
/** What the database said was wrong, and where in the text it points (from 1). */
type Failure = { message: string; detail?: string; hint?: string; position?: number; code?: string };
/** A query's answer, as the viewer's own side reads it (`src-tauri/src/compartment.rs`). */
type Answer = { columns: Column[]; rows: (string | null)[][]; truncated: boolean; command?: string; error?: Failure; gone: boolean };

/** What the tree shows of a relation: its kind, its estimated rows, and its columns with their types. */
type Relation = { name: string; kind: string; rows: number; columns: [string, string][] };

/** A column sorted, by its name, rising or falling. */
type Sort = { column: string; desc: boolean };

/** A relation browsed: one page of it, perhaps sorted, each a query of its own (rule 4). */
type Browse = { schema: string; relation: Relation; page: number; sort: Sort | null };

/** How many rows a page shows. */
const PAGE = 100;

/** Rule 9: the tree's width and the editor's height, as last dragged, for every compartment's pane. */
const sizes: { tree: number; editor: number | null } = { tree: 220, editor: null };

/** Rule 9: the least the tree, the editor and the answer are dragged to, and the least left beside the tree, in pixels. */
const NARROWEST_TREE = 120;
const WIDEST_LEFT = 320;
const LOWEST_EDITOR = 60;
const LOWEST_ANSWER = 120;

/** `value`, kept between `least` and `most` (`least` winning). */
const clamp = (value: number, least: number, most: number) => Math.max(least, Math.min(value, most));

/** Rule 9: a divider dragged by the pointer, `moved` told where it is; nothing beneath it is. */
function drag(handle: HTMLElement, moved: (event: PointerEvent) => void): void {
  handle.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    handle.setPointerCapture(event.pointerId);
    handle.classList.add("dragging");
    const move = (event: PointerEvent) => moved(event);
    const up = () => {
      handle.classList.remove("dragging");
      handle.removeEventListener("pointermove", move);
      handle.removeEventListener("pointerup", up);
      handle.removeEventListener("pointercancel", up);
    };
    handle.addEventListener("pointermove", move);
    handle.addEventListener("pointerup", up);
    handle.addEventListener("pointercancel", up);
  });
}

/** The least a column is given, in pixels, however many there are: past that, the table scrolls sideways. */
const NARROWEST = 120;

/** A sort pressed again: rising, then falling, then none. */
function nextSort(sort: Sort | null, column: string): Sort | null {
  if (sort?.column !== column) return { column, desc: false };
  return sort.desc ? null : { column, desc: true };
}

/** Every schema the person's SQL would want, but Postgres's own, with its relations and their columns: one query. */
const TREE = `SELECT n.nspname, c.relname, c.relkind, c.reltuples::bigint,
  (SELECT json_agg(json_build_array(a.attname, format_type(a.atttypid, a.atttypmod)) ORDER BY a.attnum)
   FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped)
FROM pg_namespace n
LEFT JOIN pg_class c ON c.relnamespace = n.oid AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
WHERE n.nspname NOT LIKE 'pg\\_%' AND n.nspname <> 'information_schema'
ORDER BY 1, 2`;

/** A relation's kind, in a word. */
const KINDS: Record<string, string> = { r: "table", p: "table", v: "view", m: "materialized view", f: "foreign table" };

/** Types whose values are numbers, drawn to the right. */
const NUMBERS = new Set(["int2", "int4", "int8", "float4", "float8", "numeric", "oid"]);

/** Types whose values are text. */
const TEXTS = new Set(["text", "varchar", "bpchar", "char", "name"]);

/** What kind of value a column's type holds, for its colour: the editor's own for numbers, booleans and strings; else plain. */
function valueKind(type: string): string {
  if (NUMBERS.has(type)) return "number";
  if (type === "bool") return "bool";
  if (TEXTS.has(type)) return "text";
  return "other";
}

/** A name as SQL writes it: quoted, every quote doubled. */
const quoted = (name: string) => `"${name.replaceAll('"', '""')}"`;

/** The most characters of a value a table's preview asks for: a value can be megabytes, and every byte crosses the civilization. */
const PREVIEW_CHARS = 2000;

/** Types short by nature, previewed whole. */
const SHORT = new Set(["boolean", "smallint", "integer", "bigint", "real", "double precision", "numeric", "oid", "date", "uuid", "interval"]);

/**
 * One page of a relation, perhaps sorted, each long value cut to
 * `PREVIEW_CHARS` in the database, before it is sent: what browsing it
 * runs. A row past the page says whether there is another. The comment
 * says how to have values whole. A cut value sorts as its text, so every
 * column sorts, `json` too.
 */
function preview(browse: Browse): string {
  const { schema, relation, page, sort } = browse;
  const short = (type: string) => SHORT.has(type) || type.startsWith("timestamp") || type.startsWith("time ") || type.startsWith("character(") || type.startsWith("numeric(");
  const cut = relation.columns.some(([, type]) => !short(type));
  const columns = cut ? relation.columns.map(([name, type]) => (short(type) ? quoted(name) : `left(${quoted(name)}::text, ${PREVIEW_CHARS}) AS ${quoted(name)}`)).join(", ") : "*";
  const order = sort ? `\nORDER BY ${quoted(sort.column)} ${sort.desc ? "DESC" : "ASC"} NULLS LAST` : "";
  const note = cut ? `-- Long values are cut to ${PREVIEW_CHARS} characters; SELECT * has them whole.\n` : "";
  return `${note}SELECT ${columns}\nFROM ${quoted(schema)}.${quoted(relation.name)}${order}\nLIMIT ${PAGE + 1} OFFSET ${page * PAGE}`;
}

/** What a compartment is shared by, said once at the head. */
function sharedBy(listed: Listed): string {
  switch (scopeOf(listed.compartment)) {
    case "instance":
      return "this container's own";
    case "template":
      return listed.kind === "agent" ? "shared by every agent of this template" : "shared by this tool template's every tool";
    case "image":
      return "shared by every container of this image";
  }
}

/** The editor's look, in the viewer's own roles. */
const look = EditorView.theme(
  {
    "&": { height: "100%", backgroundColor: "var(--bg)", color: "var(--text)", fontSize: "var(--text-sm)" },
    ".cm-scroller": { fontFamily: "var(--font-mono)" },
    ".cm-content": { caretColor: "var(--accent)" },
    ".cm-cursor": { borderLeftColor: "var(--accent)" },
    ".cm-gutters": { backgroundColor: "var(--rail)", color: "var(--text-3)", border: "none" },
    ".cm-activeLine, .cm-activeLineGutter": { backgroundColor: "var(--surface)" },
    "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": { backgroundColor: "var(--accent-soft)" },
    ".cm-tooltip": { backgroundColor: "var(--surface)", color: "var(--text)", border: "1px solid var(--line-strong)" },
    ".cm-tooltip-autocomplete > ul > li[aria-selected]": { backgroundColor: "var(--accent-soft)", color: "var(--text)" },
  },
  { dark: true },
);

/** SQL's words, in the viewer's own roles. */
const colours = HighlightStyle.define([
  { tag: [tags.keyword, tags.operatorKeyword], color: "var(--accent)" },
  { tag: [tags.string, tags.special(tags.string)], color: "var(--notice)" },
  { tag: [tags.number, tags.bool, tags.null], color: "var(--tool)" },
  { tag: [tags.comment, tags.lineComment, tags.blockComment], color: "var(--text-3)", fontStyle: "italic" },
  { tag: [tags.typeName, tags.standard(tags.name)], color: "var(--text-2)" },
  { tag: tags.special(tags.name), color: "var(--text)" },
]);

/**
 * One compartment's pane.
 *
 * The rules:
 *
 * 1. It connects to the compartment as it is made (`compartment_open`),
 *    once; a compartment the list does not show is never connected to,
 *    since connecting would make it. The head says which compartment,
 *    its database's name, what shares it, and how the connection
 *    stands.
 * 2. The tree, read at once and again on "refresh", is every schema but
 *    Postgres's own, each opening to its tables and views with their
 *    estimated rows; their columns are read with them, for the editor
 *    to complete and the pages to cut, and not shown.
 *    Pressing a relation's row runs its first 100 rows, every long
 *    value cut in the database to `PREVIEW_CHARS` (`preview`): a value
 *    can be megabytes, and the connection carries a few a second.
 * 3. The editor is CodeMirror's, SQL in Postgres's dialect, completing
 *    the tree's schemas, relations and columns. Ctrl+Enter, or Run,
 *    runs what is selected, or else all of it, as one statement.
 * 4. The answer is a table: each column's name over its type, rows as
 *    the database writes them, NULL a dim `null`,
 *    numbers to the right; above it, the command and how long it took;
 *    under it, at its right, the rows the page shows and the pager,
 *    which stays put while the rows scroll. It shows `PAGE` rows a page. A
 *    relation browsed (pressed in the tree) is paged and sorted in the
 *    database — each page, and each sort, a query of its own — so every
 *    page is in order; any other answer, its rows all read (at most
 *    1000), is paged and sorted here. Pressing a column's head sorts by
 *    it, rising, then falling, then not; numbers as numbers, NULL last.
 *    An error is the database's own words, and puts the cursor where it
 *    points.
 * 5. Every query is read-only: the viewer's side runs it in a read-only
 *    transaction it then rolls back.
 * 6. Stop ends the connection under a running query, and opens another.
 * 7. A connection that ended is said so, with "reconnect"; a
 *    compartment deleted (`lose`) is said so, and nothing more is done.
 * 8. `dispose` ends the connection.
 * 9. The divider beside the tree and the one under the editor are
 *    dragged to resize them, within reason; every compartment's pane
 *    keeps the sizes last dragged.
 */
export class DatabasePane {
  private id: number | null = null;
  private opening: Promise<void> | null = null;
  private disposed = false;
  private deleted = false;
  private running = false;
  /** Rule 4: what was asked for while a query ran, to run next. */
  private queued: { text: string; offset: number; browse: Browse | null } | null = null;
  /** Rule 4: the answer shown; the relation browsed, if it is one; else the page and the sort of the answer's rows here. */
  private answer: Answer | null = null;
  private browsing: Browse | null = null;
  private page = 0;
  private sort: { index: number; desc: boolean } | null = null;
  /** Rule 4: what fits the columns again as the area changes width. */
  private fitting: ResizeObserver | null = null;
  private readonly state: HTMLElement;
  private readonly tree: HTMLElement;
  private readonly editor: EditorView;
  private readonly schema = new Configurable();
  private readonly run: HTMLButtonElement;
  private readonly stop: HTMLButtonElement;
  private readonly status: HTMLElement;
  private readonly results: HTMLElement;

  constructor(
    private readonly pane: HTMLElement,
    readonly listed: Listed,
    private readonly route: Route,
  ) {
    // Rule 1: the head.
    const head = document.createElement("header");
    head.className = "db-head";
    const scope = document.createElement("span");
    scope.className = "db-scope";
    scope.textContent = scopeOf(listed.compartment);
    const name = document.createElement("span");
    name.className = "db-name";
    const shared = document.createElement("span");
    shared.className = "db-shared";
    shared.textContent = sharedBy(listed);
    this.state = document.createElement("span");
    this.state.className = "db-state";
    const refresh = document.createElement("button");
    refresh.type = "button";
    refresh.textContent = "refresh";
    refresh.title = "Read the tree again";
    refresh.addEventListener("click", () => void this.loadTree());
    head.append(scope, name, shared, this.state, refresh);
    void civilization.endpoints.postgres.compartments.name(listed.compartment).then((named) => {
      name.textContent = named;
    });
    // Rule 2.
    this.tree = document.createElement("nav");
    this.tree.className = "db-tree";
    // Rule 3.
    const edit = document.createElement("div");
    edit.className = "db-editor";
    this.editor = new EditorView({
      doc: "",
      parent: edit,
      extensions: [
        basicSetup,
        this.schema.of(sql({ dialect: PostgreSQL })),
        look,
        syntaxHighlighting(colours),
        Prec.highest(keymap.of([{ key: "Mod-Enter", run: () => (void this.runSelected(), true) }])),
      ],
    });
    const bar = document.createElement("div");
    bar.className = "db-bar";
    this.run = document.createElement("button");
    this.run.type = "button";
    this.run.className = "go";
    this.run.textContent = "Run";
    this.run.title = "Run what is selected, or all of it (Ctrl+Enter)";
    this.run.addEventListener("click", () => void this.runSelected());
    this.stop = document.createElement("button");
    this.stop.type = "button";
    this.stop.textContent = "Stop";
    this.stop.hidden = true;
    this.stop.addEventListener("click", () => void this.halt());
    this.status = document.createElement("span");
    this.status.className = "db-status";
    const readOnly = document.createElement("span");
    readOnly.className = "db-readonly";
    readOnly.textContent = "read-only";
    bar.append(this.run, this.stop, this.status, readOnly);
    // Rule 4.
    this.results = document.createElement("div");
    this.results.className = "db-results";
    const main = document.createElement("div");
    main.className = "db-main";
    // The divider under the editor, dragged up and down.
    const across = document.createElement("div");
    across.className = "db-hsplit";
    across.title = "Drag to resize";
    main.append(edit, across, bar, this.results);
    const body = document.createElement("div");
    body.className = "db-body";
    // The divider beside the tree, dragged left and right.
    const down = document.createElement("div");
    down.className = "db-vsplit";
    down.title = "Drag to resize";
    body.append(this.tree, main, down);
    pane.replaceChildren(head, body);
    // Rule 9.
    const treeWidth = (width: number) => {
      sizes.tree = width;
      body.style.setProperty("--db-tree", `${width}px`);
      down.style.left = `${width}px`;
    };
    const editorHeight = (height: number) => {
      sizes.editor = height;
      edit.style.flexBasis = `${height}px`;
    };
    treeWidth(sizes.tree);
    if (sizes.editor !== null) editorHeight(sizes.editor);
    drag(down, (event) => {
      const box = body.getBoundingClientRect();
      treeWidth(Math.round(clamp(event.clientX - box.left, NARROWEST_TREE, box.width - WIDEST_LEFT)));
    });
    drag(across, (event) => {
      const box = main.getBoundingClientRect();
      editorHeight(Math.round(clamp(event.clientY - box.top, LOWEST_EDITOR, box.height - LOWEST_ANSWER)));
    });
    void this.connect();
  }

  /** Whether the compartment was deleted while shown. */
  get gone(): boolean {
    return this.deleted;
  }

  /** Rule 7: the compartment was deleted. */
  lose(): void {
    this.deleted = true;
    this.say("deleted", true);
    this.status.textContent = "This compartment was deleted.";
    this.run.disabled = true;
    void this.end();
  }

  /** Rule 8. */
  dispose(): void {
    this.disposed = true;
    this.fitting?.disconnect();
    this.editor.destroy();
    void this.end();
    this.pane.replaceChildren();
  }

  private say(words: string, bad = false): void {
    this.state.textContent = words;
    this.state.classList.toggle("bad", bad);
  }

  /** Rule 1. */
  private async connect(): Promise<void> {
    if (this.deleted || this.disposed || this.opening) return this.opening ?? undefined;
    this.say("connecting…");
    this.opening = (async () => {
      try {
        const opened = await invoke<{ id: number }>("compartment_open", { compartment: this.listed.compartment, ...relayed(this.route) });
        if (this.disposed || this.deleted) {
          await invoke("compartment_close", { id: opened.id });
          return;
        }
        this.id = opened.id;
        this.say("connected");
        this.run.disabled = false;
        void this.loadTree();
      } catch (error) {
        this.say(`could not connect: ${error}`, true);
        this.offerReconnect();
      } finally {
        this.opening = null;
      }
    })();
    return this.opening;
  }

  private async end(): Promise<void> {
    const id = this.id;
    this.id = null;
    if (id !== null) await invoke("compartment_close", { id }).catch(() => undefined);
  }

  /** Rule 7: a button that connects again, while the compartment is not known deleted. */
  private offerReconnect(): void {
    if (this.deleted || this.disposed) return;
    const again = document.createElement("button");
    again.type = "button";
    again.textContent = "reconnect";
    again.addEventListener("click", () => {
      again.remove();
      void this.connect();
    });
    this.state.after(again);
  }

  /** One query on the connection; `null` when there is none. */
  private async query(text: string): Promise<Answer | null> {
    if (this.id === null) return null;
    const answer = await invoke<Answer>("compartment_query", { id: this.id, sql: text });
    if (answer.gone && !this.deleted && !this.disposed) {
      this.id = null;
      this.say("the connection ended", true);
      this.offerReconnect();
    }
    return answer;
  }

  /** Rule 2. */
  private async loadTree(): Promise<void> {
    const answer = await this.query(TREE).catch(() => null);
    if (!answer || answer.error) {
      const note = document.createElement("p");
      note.className = "note";
      note.textContent = answer?.error ? `The tree could not be read: ${answer.error.message}` : "The tree could not be read.";
      this.tree.replaceChildren(note);
      return;
    }
    const schemas = new Map<string, Relation[]>();
    for (const [schema, name, kind, rows, columns] of answer.rows) {
      if (schema === null) continue;
      const relations = schemas.get(schema) ?? [];
      schemas.set(schema, relations);
      if (name !== null) relations.push({ name, kind: KINDS[kind ?? ""] ?? "relation", rows: Number(rows ?? -1), columns: columns ? (JSON.parse(columns) as [string, string][]) : [] });
    }
    // Rule 3: what the editor completes.
    const namespace: Record<string, Record<string, string[]>> = {};
    for (const [schema, relations] of schemas) namespace[schema] = Object.fromEntries(relations.map((relation) => [relation.name, relation.columns.map(([column]) => column)]));
    this.editor.dispatch({ effects: this.schema.reconfigure(sql({ dialect: PostgreSQL, schema: namespace as SQLNamespace, defaultSchema: "public" })) });
    const nodes: HTMLElement[] = [];
    for (const [schema, relations] of schemas) {
      const group = document.createElement("details");
      group.className = "db-schema";
      group.open = schemas.size <= 3;
      const summary = document.createElement("summary");
      summary.textContent = schema;
      const count = document.createElement("span");
      count.className = "db-count";
      count.textContent = String(relations.length);
      summary.append(count);
      group.append(summary, ...relations.map((relation) => this.relationNode(schema, relation)));
      if (relations.length === 0) {
        const empty = document.createElement("p");
        empty.className = "db-empty";
        empty.textContent = "empty";
        group.append(empty);
      }
      nodes.push(group);
    }
    if (nodes.length === 0) {
      const note = document.createElement("p");
      note.className = "note";
      note.textContent = "Nothing here yet.";
      nodes.push(note);
    }
    this.tree.replaceChildren(...nodes);
  }

  /** Rule 2: one relation's row; pressing it browses the relation. */
  private relationNode(schema: string, relation: Relation): HTMLElement {
    const row = document.createElement("div");
    row.className = "db-relation";
    row.tabIndex = 0;
    row.setAttribute("role", "button");
    row.title = `${relation.kind}: run its first 100 rows`;
    const name = document.createElement("span");
    name.className = "db-relname";
    name.textContent = relation.name;
    const about = document.createElement("span");
    about.className = "db-about";
    about.textContent = relation.kind === "table" ? (relation.rows >= 0 ? `~${relation.rows}` : "") : relation.kind;
    row.append(name, about);
    const browse = () => this.browse({ schema, relation, page: 0, sort: null });
    row.addEventListener("click", browse);
    row.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        browse();
      }
    });
    return row;
  }

  /** Rule 3: what is selected, or all of it. */
  private async runSelected(): Promise<void> {
    const { state } = this.editor;
    const range = state.selection.main;
    const selected = !range.empty;
    const text = selected ? state.sliceDoc(range.from, range.to) : state.doc.toString();
    await this.runText(text, selected ? range.from : 0);
  }

  /** Rule 4: one page of a relation, perhaps sorted, put in the editor and run. */
  private browse(browse: Browse): void {
    const text = preview(browse);
    this.editor.dispatch({ changes: { from: 0, to: this.editor.state.doc.length, insert: text } });
    void this.runText(text, 0, browse);
  }

  /** Rules 4 and 5: `text`, which begins at `offset` in the editor; a relation's page when `browse` says so. */
  private async runText(text: string, offset: number, browse: Browse | null = null): Promise<void> {
    if (text.trim() === "") return;
    // One at a time: one asked for meanwhile runs next, the last asked for alone.
    if (this.running) {
      this.queued = { text, offset, browse };
      return;
    }
    this.running = true;
    this.run.disabled = true;
    this.stop.hidden = false;
    this.status.textContent = "running…";
    this.status.classList.remove("bad");
    const began = performance.now();
    try {
      if (this.id === null) await this.connect();
      const answer = await this.query(text);
      if (!answer) {
        this.status.textContent = "Not connected: reconnect, then run it again.";
        this.status.classList.add("bad");
        return;
      }
      const took = Math.round(performance.now() - began);
      if (answer.error) {
        this.fail(answer.error, offset, answer.gone);
        return;
      }
      this.status.textContent = [answer.command, `${took} ms`].filter(Boolean).join(" · ");
      this.answer = answer;
      this.browsing = browse;
      this.page = 0;
      this.sort = null;
      this.render();
    } catch (error) {
      this.status.textContent = String(error);
      this.status.classList.add("bad");
    } finally {
      this.running = false;
      this.run.disabled = this.id === null;
      this.stop.hidden = true;
      const next = this.queued;
      this.queued = null;
      if (next) void this.runText(next.text, next.offset, next.browse);
    }
  }

  /** Rule 4: the database's words, the cursor where they point. */
  private fail(error: Failure, offset: number, gone: boolean): void {
    this.status.textContent = error.code ? `${error.code}: ${error.message}` : error.message;
    this.status.classList.add("bad");
    const said = document.createElement("div");
    said.className = "db-error";
    for (const line of [error.message, error.detail, error.hint && `hint: ${error.hint}`]) {
      if (!line) continue;
      const p = document.createElement("p");
      p.textContent = line;
      said.append(p);
    }
    this.results.replaceChildren(said);
    if (error.position !== undefined && !gone) {
      const at = Math.min(this.editor.state.doc.length, offset + error.position - 1);
      this.editor.dispatch({ selection: EditorSelection.cursor(at), scrollIntoView: true });
      this.editor.focus();
    }
  }

  /** Rule 4: the answer shown, as a page of a table, with its pager above it. */
  private render(): void {
    const answer = this.answer;
    if (!answer) return;
    if (answer.columns.length === 0) {
      const note = document.createElement("p");
      note.className = "note";
      note.textContent = answer.command ?? "No rows.";
      this.results.replaceChildren(note);
      return;
    }
    const browsing = this.browsing;
    let rows: (string | null)[][];
    let first: number;
    let more: boolean;
    let total: number | null;
    if (browsing) {
      // Paged in the database: a row past the page says there is another.
      more = answer.rows.length > PAGE;
      rows = answer.rows.slice(0, PAGE);
      first = browsing.page * PAGE;
      total = null;
    } else {
      // Paged here, over every row read, sorted first.
      const sorted = this.sorted(answer);
      total = sorted.length;
      first = this.page * PAGE;
      rows = sorted.slice(first, first + PAGE);
      more = first + PAGE < total;
    }
    const pager = document.createElement("div");
    pager.className = "db-pager";
    const back = document.createElement("button");
    back.type = "button";
    back.textContent = "‹";
    back.title = "The page before";
    back.disabled = first === 0;
    back.addEventListener("click", () => this.turn(-1));
    const on = document.createElement("button");
    on.type = "button";
    on.textContent = "›";
    on.title = "The page after";
    on.disabled = !more;
    on.addEventListener("click", () => this.turn(1));
    const where = document.createElement("span");
    const last = first + rows.length;
    where.textContent = rows.length === 0 ? "no rows" : `rows ${first + 1}–${last}${total !== null ? ` of ${total}${answer.truncated ? " (the first read)" : ""}` : ""}`;
    pager.append(back, where, on);
    const table = document.createElement("table");
    const head = table.createTHead().insertRow();
    answer.columns.forEach((column, index) => {
      const cell = document.createElement("th");
      cell.title = `Sort by ${column.name}`;
      const name = document.createElement("span");
      const sorted = browsing ? (browsing.sort?.column === column.name ? browsing.sort : null) : this.sort?.index === index ? this.sort : null;
      name.textContent = sorted ? `${column.name} ${sorted.desc ? "▼" : "▲"}` : column.name;
      const type = document.createElement("span");
      type.className = "db-type";
      type.textContent = column.type;
      cell.append(name, type);
      cell.addEventListener("click", () => this.sortBy(index, column.name));
      head.append(cell);
    });
    // A last column that takes the width left, so the head and its line run the whole width.
    const fill = () => {
      const cell = document.createElement("th");
      cell.className = "db-fill";
      return cell;
    };
    head.append(fill());
    const body = table.createTBody();
    for (const row of rows) {
      const line = body.insertRow();
      row.forEach((value, index) => {
        const cell = line.insertCell();
        if (value === null) {
          cell.className = "null";
          cell.textContent = "null";
          return;
        }
        const kind = valueKind(answer.columns[index]?.type ?? "");
        cell.className = kind;
        cell.textContent = value;
        if (value.length > 60) cell.title = value.slice(0, 4000);
      });
      line.insertCell().className = "db-fill";
    }
    // The rows scroll; the pager stays under them.
    const rowsArea = document.createElement("div");
    rowsArea.className = "db-rows";
    rowsArea.append(table);
    this.results.replaceChildren(rowsArea, pager);
    this.fit(table, rowsArea);
  }

  /**
   * Rule 4: the columns' widths, shared fairly: each column is measured
   * at its whole width, then the narrowest take what they need and the
   * width left is shared evenly by the rest, none under `NARROWEST`;
   * what no column needs is the last's, so the head runs the whole width.
   * Done again whenever the area changes width.
   */
  private fit(table: HTMLTableElement, area: HTMLElement): void {
    this.fitting?.disconnect();
    const measure = () => {
      const head = table.tHead?.rows[0];
      if (!head || !area.isConnected) return;
      // Each column at its whole width: the table laid out freely, no width set.
      table.querySelector("colgroup")?.remove();
      table.style.tableLayout = "auto";
      table.style.width = "";
      table.style.minWidth = "0";
      const cells = [...head.cells].slice(0, -1);
      const natural = cells.map((cell) => Math.ceil(cell.getBoundingClientRect().width));
      const room = area.clientWidth;
      const widths: number[] = new Array(natural.length).fill(0);
      let left = room;
      let count = natural.length;
      for (const index of natural.map((_, index) => index).sort((a, b) => (natural[a] ?? 0) - (natural[b] ?? 0))) {
        const share = Math.max(NARROWEST, left / count);
        const width = Math.min(natural[index] ?? 0, share);
        widths[index] = width;
        left -= width;
        count -= 1;
      }
      const columns = document.createElement("colgroup");
      for (const width of widths) {
        const column = document.createElement("col");
        column.style.width = `${width}px`;
        columns.append(column);
      }
      columns.append(document.createElement("col"));
      table.prepend(columns);
      table.style.tableLayout = "fixed";
      table.style.width = `${Math.max(room, widths.reduce((sum, width) => sum + width, 0))}px`;
      table.style.minWidth = "";
    };
    measure();
    let at = area.clientWidth;
    this.fitting = new ResizeObserver(() => {
      if (area.clientWidth === at) return;
      at = area.clientWidth;
      requestAnimationFrame(measure);
    });
    this.fitting.observe(area);
  }

  /** Rule 4: the answer's rows, sorted here as the sort says; numbers as numbers, NULL last. */
  private sorted(answer: Answer): (string | null)[][] {
    const sort = this.sort;
    if (!sort) return answer.rows;
    const numeric = NUMBERS.has(answer.columns[sort.index]?.type ?? "");
    const words = new Intl.Collator(undefined, { numeric: true });
    const sign = sort.desc ? -1 : 1;
    return [...answer.rows].sort((a, b) => {
      const x = a[sort.index] ?? null;
      const y = b[sort.index] ?? null;
      if (x === null || y === null) return x === y ? 0 : x === null ? 1 : -1;
      return sign * (numeric ? Number(x) - Number(y) : words.compare(x, y));
    });
  }

  /** Rule 4: a column's head pressed. */
  private sortBy(index: number, column: string): void {
    const browsing = this.browsing;
    if (browsing) {
      this.browse({ ...browsing, page: 0, sort: nextSort(browsing.sort, column) });
      return;
    }
    const sort = nextSort(this.sort ? { column: String(this.sort.index), desc: this.sort.desc } : null, String(index));
    this.sort = sort ? { index, desc: sort.desc } : null;
    this.page = 0;
    this.render();
  }

  /** Rule 4: the page before, or after. */
  private turn(by: number): void {
    const browsing = this.browsing;
    if (browsing) {
      this.browse({ ...browsing, page: Math.max(0, browsing.page + by) });
      return;
    }
    this.page = Math.max(0, this.page + by);
    this.render();
  }

  /** Rule 6. */
  private async halt(): Promise<void> {
    this.status.textContent = "stopping…";
    await this.end();
    await this.connect();
  }
}
