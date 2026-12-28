// The grid's bold crossings: the one set of places a node may stand
// on, and the grid the backdrop draws, measured by the same numbers.

import type { Point } from "../world/geometry";

/** The world's pixels between fine lines, and how many steps apart the bold ones are. */
export const STEP = 40;
export const BOLD = 5;

/** The world's pixels between bold lines: between two crossings side by side. */
export const CELL = STEP * BOLD;

/** One bold crossing: its column and its row, whole numbers. */
export type Cell = { col: number; row: number };

/** A cell as one string, for a set of the cells taken. */
export const cellKey = (c: Cell): string => `${c.col},${c.row}`;

/** Where a cell is in the world, in pixels. */
export const toPoint = (c: Cell): Point => ({ x: c.col * CELL, y: c.row * CELL });

/** The crossing nearest a point of the world. */
export const nearest = (p: Point): Cell => ({ col: Math.round(p.x / CELL), row: Math.round(p.y / CELL) });

/**
 * The free crossing nearest the point `p`.
 *
 * The rules:
 *
 * 1. A crossing is free when its `cellKey` is not in `taken`.
 * 2. The crossings are searched in rings round `nearest(p)`, the ring
 *    `r` being every crossing `r` columns or rows from it at most.
 * 3. Of the free crossings found, the one closest to `p` is taken; on
 *    a tie, the one in the lower row, then the one in the lower column.
 * 4. `p` is within half a cell of `nearest(p)` either way, so every
 *    crossing of ring `r` is at least `r - ½` cells from it: the search
 *    ends at the first ring that far beyond the closest free crossing
 *    found. The grid has no edge, so one is always found.
 */
export function nearestFree(p: Point, taken: Set<string>): Cell {
  const centre = nearest(p);
  let best: Cell | null = null;
  let bestDistance = Infinity;
  for (let r = 0; ; r++) {
    // Rule 4: nothing in this ring or beyond is closer than this.
    if (best !== null && (r - 0.5) * CELL > bestDistance) return best;
    for (let row = centre.row - r; row <= centre.row + r; row++) {
      for (let col = centre.col - r; col <= centre.col + r; col++) {
        if (Math.max(Math.abs(row - centre.row), Math.abs(col - centre.col)) !== r) continue;
        const cell = { col, row };
        // Rule 1.
        if (taken.has(cellKey(cell))) continue;
        const at = toPoint(cell);
        const distance = Math.hypot(at.x - p.x, at.y - p.y);
        // Rule 3.
        if (best === null || distance < bestDistance || (distance === bestDistance && (row < best.row || (row === best.row && col < best.col)))) {
          best = cell;
          bestDistance = distance;
        }
      }
    }
  }
}
