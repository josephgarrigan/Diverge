// What the world scene tells the UI scene, through the game's registry.

import type { EdgeType } from "../grid/edges";
import type { Link } from "../lib/links";
import type { Route } from "../lib/wire";
import type { Form, Kind } from "../world/model";

/** The registry key of the `Status`. */
export const STATUS = "status";

/** How many of each kind are drawn, and how many lines of each type. */
export type Counts = Record<Kind, number> & Record<EdgeType, number>;

/**
 * Where the world stands: waiting for the civilization — with why the last
 * try failed, if one did — or drawn, with what it holds and the lists
 * the account is not authorized to read.
 */
export type Status = { kind: "waiting"; reason: string | null } | { kind: "drawn"; counts: Counts; unauthorized: string[] };

/** The registry key of the `Lines`: which types of line the board shows, set by the outliner. */
export const LINES = "lines";

/** Whether each type of line is shown. */
export type Lines = Record<EdgeType, boolean>;

/** The registry key of the `Kinds`: which kinds of node the board shows, set by the outliner. */
export const KINDS = "kinds";

/** Whether each kind of node is shown. */
export type Kinds = Record<Kind, boolean>;

/** The registry key of the `Outline`: every node on the board, as the outliner lists it. */
export const OUTLINE = "outline";

/** Every node on the board: its key, its kind, the form its row's shape is drawn in, its name, and whether it is bright. */
export type Outline = { key: string; kind: Kind; form: Form; label: string; bright: boolean }[];

/** The registry key of the key of the node whose sheet is open, or `null`. */
export const SELECTED = "selected";

/** The game event the outliner sends with a node's key when its row is clicked. */
export const FOCUS = "focus";

/** The game event the outliner sends with a node's key when its row is hovered, and with `null` when left. */
export const HOVER = "hover";

/** The registry key of the outliner's `Bounds`, in the window's pixels. */
export const OUTLINER = "outliner";

/** A rectangle of the window, in its pixels, and whether something on it is being dragged. */
export type Bounds = { x: number; y: number; width: number; height: number; held: boolean };

/**
 * The registry key of the scene key of the board shown — its tab the
 * one lit — which alone writes `STATUS`, `OUTLINE` and `SELECTED` and
 * takes `FOCUS` and `HOVER`.
 */
export const ACTIVE = "active";

/** The game event a civilization's sheet sends to open that civilization's tab, with its `Opening`. */
export const OPEN = "open";

/** The game event the tab strip sends when a link is pressed, once the link's board is the one shown, with its `Going`. */
export const GO = "go";

/** A link followed: the scene key of the board it is relative to, and the link. */
export type Going = { board: string; link: Link };

/** A civilization's tab, as it is opened: the route to it, and the name of each civilization along it. */
export type Opening = { route: Route; labels: string[] };
