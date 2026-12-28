// Links in what the viewer draws: `diverge://` URIs, each to one tab
// of one thing on the civilization the text was shown from.

import { invoke } from "@tauri-apps/api/core";
import { civilization } from "@diverge/sdk";
import "./links.css";

/** A link, read: the thing and the tab of it. */
export type Link = civilization.link.Link;

/** Who follows a link pressed: handed the board it is relative to, by its scene key, and the link. */
type Follower = (board: string, link: Link) => void;

const followers = new Set<Follower>();

/** Be handed every link pressed, with the board it is relative to; returns how to stop. */
export function followed(follow: Follower): () => void {
  followers.add(follow);
  return () => followers.delete(follow);
}

/** What a bare link looks like in text: the scheme, then the characters a link is written in. */
const BARE = /diverge:\/\/[A-Za-z0-9\-._~%/]+/g;

/**
 * Something to press for `written`, saying `words`, or `null` where
 * `written` is no link.
 *
 * The rules:
 *
 * 1. Only a string the SDK reads as a link (`civilization.link.parse`) is
 *    one. Anything else is the caller's to draw as it draws every
 *    other link: as words, pressed for nothing.
 * 2. It is a `<span>` with the link in `data-diverge`, never an `<a>`
 *    with an `href`: the page itself never navigates.
 * 3. It names no civilization. Which it is relative to is where it stands:
 *    the nearest element around it with `data-board`, the scene key of
 *    the board whose civilization the text came from — a sheet's, or a
 *    request's.
 */
export function linkElement(written: string, words: string): HTMLElement | null {
  // Rule 1.
  if (!civilization.link.parse(written).ok) return null;
  // Rule 2.
  const el = document.createElement("span");
  el.className = "link go";
  el.dataset.diverge = written;
  el.setAttribute("role", "link");
  el.tabIndex = 0;
  el.title = written;
  el.textContent = words;
  return el;
}

/**
 * Something to press for a web address, saying `words`, or `null`
 * where `written` is none.
 *
 * The rules:
 *
 * 1. Only an absolute `http:` or `https:` address is one.
 * 2. Like a `diverge://` link it is a `<span>`, never an `<a>` with an
 *    `href`: the page itself never navigates. The address is in
 *    `data-web`, and pressed, the app's Rust opens it in the person's
 *    own browser (`browser_open`).
 * 3. Its `title` is the address in full, so where it goes is seen
 *    before it is pressed.
 */
export function webElement(written: string, words: string): HTMLElement | null {
  // Rule 1.
  let url: URL;
  try {
    url = new URL(written);
  } catch {
    return null;
  }
  if (url.protocol !== "http:" && url.protocol !== "https:") return null;
  // Rule 2.
  const el = document.createElement("span");
  el.className = "link go";
  el.dataset.web = url.href;
  el.setAttribute("role", "link");
  el.tabIndex = 0;
  // Rule 3.
  el.title = url.href;
  el.textContent = words;
  return el;
}

/**
 * Make every bare link in `into`'s text something to press: a
 * `diverge://…` written out, with no markdown round it. Text inside a
 * `<pre>`, or inside a link already made, is left as it is. A full
 * stop after a link is the sentence's, not the link's.
 */
export function linkify(into: HTMLElement): void {
  const walker = document.createTreeWalker(into, NodeFilter.SHOW_TEXT);
  const texts: Text[] = [];
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const text = node as Text;
    if (!text.data.includes(civilization.link.PREFIX)) continue;
    if (text.parentElement?.closest("pre, [data-diverge]")) continue;
    texts.push(text);
  }
  for (const text of texts) {
    const pieces: (string | HTMLElement)[] = [];
    let from = 0;
    for (const match of text.data.matchAll(BARE)) {
      const written = match[0].replace(/\.+$/, "");
      const el = linkElement(written, written);
      if (!el) continue;
      pieces.push(text.data.slice(from, match.index), el);
      from = match.index + written.length;
    }
    if (pieces.length === 0) continue;
    pieces.push(text.data.slice(from));
    text.replaceWith(...pieces);
  }
}

/** A link pressed: read again, and handed to every follower with the board it stands in. */
function pressed(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  // A web address: the person's own browser opens it.
  const web = target.closest<HTMLElement>("[data-web]")?.dataset.web;
  if (web !== undefined) {
    void invoke<boolean>("browser_open", { url: web });
    return true;
  }
  const el = target.closest<HTMLElement>("[data-diverge]");
  const written = el?.dataset.diverge;
  const board = el?.closest<HTMLElement>("[data-board]")?.dataset.board;
  if (written === undefined || board === undefined) return false;
  const parsed = civilization.link.parse(written);
  if (!parsed.ok) return false;
  for (const follow of followers) follow(board, parsed.link);
  return true;
}

document.addEventListener("click", (event) => {
  if (pressed(event.target)) event.preventDefault();
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Enter" && pressed(event.target)) event.preventDefault();
});
