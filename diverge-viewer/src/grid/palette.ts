// The board's colours: all of them the theme's (`lib/theme`), so the
// board is in the same five colours as every panel over it.

import { int } from "../lib/theme";

/**
 * A node that is up, whatever its kind: the accent.
 *
 * The rules:
 *
 * 1. One colour, not a colour per kind or per family: every node that is
 *    up — deployed or connected — is
 *    in the accent, and every node that is not is `faint`. A node's
 *    shape tells kinds apart.
 * 2. Gold (`here`) is never a node's: it marks only where you are.
 */
export const lit = (): number => int("accent");

/** The field under everything: the theme's ground. */
export const field = (): number => int("bg");

/** The grid's lines, the theme's rule: the fine ones at half strength, every fifth whole. */
export const gridLine = (): number => int("line");

/** A node that is not bright: its shape in the strong edge, its name in the quietest words. */
export const faint = (): number => int("line-strong");
export const faintWords = (): number => int("text-3");

/** A line with no family to take a colour from: an attachment's, or one whose sender is unknown. */
export const neutral = (): number => int("line-strong");

/** What marks working (the trace round a shape), and where you are (the corners round the open node). */
export const ink = (): number => int("text");
export const here = (): number => int("here");

/** A colour as CSS, for the labels. */
export const css = (color: number) => `#${color.toString(16).padStart(6, "0")}`;
