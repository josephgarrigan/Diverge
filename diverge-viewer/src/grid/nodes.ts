// The nodes: one shape per entity, its name beneath, each on a bold
// crossing of the grid and dragged from one free crossing to another,
// coming and going as the world does.

import * as Phaser from "phaser";
import { density, onDensity } from "../lib/density";
import type { Point } from "../world/geometry";
import { type Entity, formOf } from "../world/model";
import { type Cell, cellKey, nearestFree, toPoint } from "./cells";
import { css, faintWords, lit } from "./palette";
import { DETAIL, nodeKey, REACH } from "./textures";

/** How far, in the page's pixels, a press may move and still be a click rather than a drag. */
const CLICK = 6;

/** What a dimmed node's shape and name are multiplied by. */
const DIM = 0.25;

/** The most characters a label shows; a longer one ends in an ellipsis. */
const LABEL = 18;

/** A name's size on screen at any zoom, in the page's pixels — the theme's smallest — and its gap under the shape. */
const NAME = 12;
const UNDER = 6;

/** The theme's words font, as the page has it. */
const font = () => getComputedStyle(document.documentElement).getPropertyValue("--font-ui").trim() || "system-ui, sans-serif";

/** One node: its entity, its shape and its name, which move together, the crossing it stands on, and whether it is bright. */
export type Node = { entity: Entity; image: Phaser.GameObjects.Image; label: Phaser.GameObjects.Text; cell: Cell; bright: boolean };

/** The nodes by key, whether one is being dragged, the crossings they take, and how one comes, goes and changes. */
export type Nodes = {
  byKey: Map<string, Node>;
  dragging(): boolean;
  /** The `cellKey` of every node's crossing, shown or hidden, but the node `except`'s. */
  taken(except?: string): Set<string>;
  add(entity: Entity, at: Cell): Node;
  remove(key: string): void;
  update(entity: Entity): void;
};

/** Where a node stands now. */
export const where = (node: Node): Point => ({ x: node.image.x, y: node.image.y });

/**
 * Stand a node at `x`, `y`: its shape there, its name beneath. The name
 * is `NAME` of the page's pixels tall whatever the zoom, `UNDER` of them
 * under the shape, so it is read at any zoom and never blurs; the
 * game's pixels are the screen's, `density` to each of the page's.
 */
export function setAt(node: Node, x: number, y: number): void {
  const zoom = node.image.scene.cameras.main.zoom / density();
  node.image.setPosition(x, y);
  node.label.setScale(1 / zoom).setPosition(x, y + REACH[formOf(node.entity)] + UNDER / zoom);
}

/** Stand a node on the crossing `cell`. */
export function setCell(node: Node, cell: Cell): void {
  node.cell = cell;
  const p = toPoint(cell);
  setAt(node, p.x, p.y);
}

/** Show or hide a node: its shape and its name, and whether it can be pressed. */
export function setShown(node: Node, shown: boolean): void {
  node.image.setVisible(shown);
  node.label.setVisible(shown);
  if (node.image.input) node.image.input.enabled = shown;
}

/** Bright or faint: the shape in the accent or the strong edge, its name in the accent or the quietest words. */
export function setBright(node: Node, bright: boolean): void {
  node.bright = bright;
  node.image.setTexture(nodeKey(formOf(node.entity), bright));
  node.label.setColor(css(bright ? lit() : faintWords()));
}

/** `color` with each channel multiplied by `by`. */
const scaled = (color: number, by: number) => (Math.round(((color >> 16) & 0xff) * by) << 16) | (Math.round(((color >> 8) & 0xff) * by) << 8) | Math.round((color & 0xff) * by);

/** Dim a node, or bring it back: its shape and its name darkened together. */
export function setDim(node: Node, dim: boolean): void {
  const tint = dim ? scaled(0xffffff, DIM) : 0xffffff;
  node.image.setTint(tint);
  node.label.setTint(tint);
}

/** A name as a label shows it: cut at `LABEL` characters, an ellipsis ending a longer one. */
const shortened = (label: string) => (label.length > LABEL ? `${label.slice(0, LABEL - 1)}…` : label);

/**
 * Make the nodes.
 *
 * The rules:
 *
 * 1. Every entity is one node on the crossing it is added at: its form's
 *    shape (`formOf`), bright until `live` says otherwise, its name beneath in the
 *    accent, in the theme's words font.
 * 2. A node is dragged by pressing on it and moving more than `CLICK`
 *    pixels. It stands on the free crossing nearest the pointer
 *    (`nearestFree`), a crossing no other node stands on, shown or
 *    hidden, so it jumps from crossing to crossing and is never between
 *    two; its name goes with it, and each jump tells `moved`. While one
 *    is dragged the board does not pan.
 * 3. A press let go having moved less than that is a click, and calls
 *    `select` with the node's entity as it is now, whatever its kind.
 *    Both the press and the release are
 *    the board's own — made on the canvas: a release on the sheet, or
 *    anything else over the board, selects nothing, though the game
 *    hears it.
 * 4. The pointer coming onto a node tells `over`, and leaving it tells
 *    `out`.
 * 5. Nodes come and go as the world does: `add` makes one, `remove`
 *    destroys it — its shape, its name and every handler on them — and
 *    `update` gives it its entity as it is now, relabelled.
 * 6. Where nodes stand lives here; `dropped` is told each time a
 *    drag ends, which is when whoever keeps the places keeps them.
 */
export function makeNodes(scene: Phaser.Scene, entities: Entity[], at: Map<string, Cell>, moved: () => void, dropped: () => void, select: (entity: Entity) => void, over: (node: Node) => void, out: (node: Node) => void): Nodes {
  const byKey = new Map<string, Node>();
  let dragging: string | null = null;
  const slack = () => (scene.input.dragDistanceThreshold = CLICK * density());
  slack();
  scene.events.once(Phaser.Scenes.Events.DESTROY, onDensity(slack));
  const family = font();
  const taken = (except?: string): Set<string> => {
    const keys = new Set<string>();
    for (const [key, node] of byKey) if (key !== except) keys.add(cellKey(node.cell));
    return keys;
  };
  const add = (entity: Entity, cell: Cell): Node => {
    // Rule 1.
    const p = toPoint(cell);
    const image = scene.add.image(p.x, p.y, nodeKey(formOf(entity))).setScale(1 / DETAIL).setDepth(5);
    const label = scene.add
      .text(p.x, p.y, shortened(entity.label), { fontFamily: family, fontSize: `${NAME}px`, color: css(lit()), resolution: Math.max(2, density()) })
      .setOrigin(0.5, 0)
      .setDepth(6);
    const node: Node = { entity, image, label, cell, bright: true };
    setCell(node, cell);
    byKey.set(entity.key, node);
    // Rule 2.
    image.setInteractive({ hitArea: new Phaser.Geom.Circle(image.width / 2, image.height / 2, (REACH[formOf(entity)] + 6) * DETAIL), hitAreaCallback: Phaser.Geom.Circle.Contains, draggable: true, useHandCursor: true });
    image.on("dragstart", () => {
      dragging = node.entity.key;
      image.setDepth(7);
    });
    image.on("drag", (_pointer: Phaser.Input.Pointer, x: number, y: number) => {
      const cell = nearestFree({ x, y }, taken(node.entity.key));
      if (cell.col === node.cell.col && cell.row === node.cell.row) return;
      setCell(node, cell);
      moved();
    });
    image.on("dragend", () => {
      dragging = null;
      image.setDepth(5);
      dropped();
    });
    // Rule 3.
    image.on("pointerup", (pointer: Phaser.Input.Pointer) => {
      const canvas = scene.game.canvas;
      if (pointer.downElement !== canvas || pointer.upElement !== canvas) return;
      const now = node.entity;
      if (Math.hypot(pointer.upX - pointer.downX, pointer.upY - pointer.downY) < CLICK * density()) select(now);
    });
    // Rule 4.
    image.on("pointerover", () => over(node));
    image.on("pointerout", () => out(node));
    return node;
  };
  for (const entity of entities) {
    const p = at.get(entity.key);
    if (p) add(entity, p);
  }
  return {
    byKey,
    dragging: () => dragging !== null,
    taken,
    add,
    // Rule 5.
    remove(key) {
      const node = byKey.get(key);
      if (!node) return;
      if (dragging === key) dragging = null;
      scene.tweens.killTweensOf([node.image, node.label]);
      node.image.destroy();
      node.label.destroy();
      byKey.delete(key);
    },
    update(entity) {
      const node = byKey.get(entity.key);
      if (!node) return;
      node.entity = entity;
      const text = shortened(entity.label);
      if (node.label.text !== text) node.label.setText(text);
    },
  };
}
