// Where every node first stands, before anyone drags it, and where one
// that comes later does: always on a bold crossing of the grid.

import type { Entity, Kind } from "../world/model";
import { CELL, type Cell, cellKey } from "./cells";

/** The columns, left to right. */
const COLUMNS: Kind[] = ["account", "agent", "tool", "civilization", "provider"];

/**
 * Where a node that came after the first places stands, never on a
 * crossing in `taken`.
 *
 * The rules:
 *
 * 1. With its kind's nodes standing: in its kind's column — the middle
 *    of the columns its kind's nodes stand in — one row below the
 *    lowest of them.
 * 2. The first of its kind: a column of its own, one right of every
 *    node, level with the highest.
 * 3. The first of all: the first column's top, a crossing in from the
 *    corner, where `place` starts.
 * 4. That crossing taken, the next free one down the same column.
 */
export function placeOne(kind: Kind, standing: { kind: Kind; cell: Cell }[], taken: Set<string>): Cell {
  const mine = standing.filter((s) => s.kind === kind).map((s) => s.cell);
  let at: Cell;
  if (mine.length > 0) {
    // Rule 1.
    const cols = mine.map((c) => c.col).sort((a, b) => a - b);
    at = { col: cols[Math.floor(cols.length / 2)] ?? 1, row: Math.max(...mine.map((c) => c.row)) + 1 };
  } else if (standing.length > 0) {
    // Rule 2.
    at = { col: Math.max(...standing.map((s) => s.cell.col)) + 1, row: Math.min(...standing.map((s) => s.cell.row)) };
  } else {
    // Rule 3.
    at = { col: 1, row: 1 };
  }
  // Rule 4.
  while (taken.has(cellKey(at))) at = { col: at.col, row: at.row + 1 };
  return at;
}

/** Every node's first crossing, and the size of the board they fill, in the world's pixels. */
export type Placed = { at: Map<string, Cell>; width: number; height: number };

/**
 * The first places.
 *
 * The rules:
 *
 * 1. Each kind is one column, in the order of `COLUMNS`, one crossing
 *    apart; a kind with nothing in it takes no column.
 * 2. Down a column the nodes stand one crossing apart, sorted by their
 *    labels, the column centred on the tallest, to the nearest
 *    crossing.
 * 3. The first column and the first row are a crossing in from the
 *    board's corner, so the board has a crossing's margin all round.
 * 4. The links have no say: where a node stands is this, and then
 *    wherever it is dragged.
 */
export function place(entities: Entity[]): Placed {
  const columns = COLUMNS.map((kind) => entities.filter((e) => e.kind === kind).sort((a, b) => a.label.localeCompare(b.label) || a.key.localeCompare(b.key))).filter((c) => c.length > 0);
  const tallest = Math.max(1, ...columns.map((c) => c.length));
  const at = new Map<string, Cell>();
  columns.forEach((column, i) => {
    const top = 1 + Math.round((tallest - column.length) / 2);
    column.forEach((e, j) => at.set(e.key, { col: 1 + i, row: top + j }));
  });
  return { at, width: (Math.max(1, columns.length) + 1) * CELL, height: (tallest + 1) * CELL };
}
