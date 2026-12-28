// The frontend tab: the page a tool's own program serves, in a frame,
// from a server the app's Rust runs for it on the loopback.

import { invoke } from "@tauri-apps/api/core";
import { type Route, relayed } from "../lib/wire";
import type { Frontend as Target } from "../world/model";

/** What the app's Rust answers an open with: the frontend's id, and the address the frame loads. */
type Opened = { id: number; url: string };

/**
 * The frontend tab: serving from the moment it is made until `dispose`.
 *
 * The rules:
 *
 * 1. Made, it asks the app's Rust to serve the program's frontend
 *    (`frontend_open`), on the civilization `route` reaches (`relayed`), and
 *    loads the address it answers in a frame filling the pane; every
 *    request the frame makes goes to the program through the civilization, a
 *    WebSocket's included.
 * 2. Above the frame, ↻ loads the frontend again from its start, and the
 *    address it is served from stands beside it.
 * 3. A frontend that will not open says why in the pane.
 * 4. `dispose` — the sheet closed, or swapped to another node — ends the
 *    frontend (`frontend_close`): every request and connection it had
 *    open ends, and so does what they held up. One disposed before it
 *    finished opening is ended as soon as it has.
 * 5. The frame is told the person's theme. A page that took
 *    `/diverge/theme.js` asks `{ diverge: "theme?" }`; it is answered
 *    `{ diverge: "theme", theme }` — the root's `data-theme`, or null for
 *    the default — at the frontend's own origin, and again whenever the
 *    root's `data-theme` changes. Only the frame's own window is heard.
 * 6. The frame is told the person's clipboard, where it asks. A page
 *    asks `{ diverge: "clipboard?" }`; it is answered
 *    `{ diverge: "clipboard", text }` — the clipboard's text as it is
 *    then, read by the app's Rust (`clipboard_text`) — at the frontend's
 *    own origin. One that has asked is told again whenever the window
 *    gains focus and whenever the pointer enters the frame, and may ask
 *    again itself. Nothing is sent where the clipboard holds no text, or
 *    more than the app will tell. A page that never asks is never told.
 */
export class FrontendPane {
  private readonly frame: HTMLIFrameElement;
  private readonly where: HTMLElement;
  private opened: Opened | null = null;
  private disposed = false;
  /** Rule 5: a question from the frame. */
  private readonly heard = (event: MessageEvent): void => {
    if (!this.opened || event.source !== this.frame.contentWindow || event.origin !== new URL(this.opened.url).origin) return;
    const said: unknown = event.data;
    if (said === null || typeof said !== "object") return;
    const asked = (said as { diverge?: unknown }).diverge;
    if (asked === "theme?") this.tell();
    // Rule 6.
    if (asked === "clipboard?") {
      this.wants = true;
      this.share();
    }
  };
  /** Rule 6: whether the frame has asked for the clipboard. */
  private wants = false;
  /** Rule 6: the clipboard's text, sent to the frame's own origin, where it asked. */
  private readonly share = (): void => {
    if (!this.wants || !this.opened) return;
    const origin = new URL(this.opened.url).origin;
    void invoke<string | null>("clipboard_text")
      .then((text) => {
        if (typeof text === "string" && this.opened) this.frame.contentWindow?.postMessage({ diverge: "clipboard", text }, origin);
      })
      .catch(() => {});
  };
  /** Rule 5: the root's theme, watched. */
  private readonly watching = new MutationObserver(() => this.tell());

  constructor(
    private readonly pane: HTMLElement,
    target: Target,
    route: Route,
  ) {
    // Rule 2.
    const bar = document.createElement("div");
    bar.className = "bar";
    const reload = document.createElement("button");
    reload.type = "button";
    reload.textContent = "↻";
    reload.title = "Load the frontend again";
    reload.addEventListener("click", () => {
      if (this.opened) this.frame.src = this.opened.url;
    });
    this.where = document.createElement("span");
    this.where.className = "where";
    this.where.textContent = "opening…";
    bar.append(reload, this.where);
    // Rule 1.
    this.frame = document.createElement("iframe");
    this.frame.title = "The frontend";
    // A frontend may put text on the clipboard: its copy buttons work.
    // Reading it is rule 6's, and not the frame's own to do.
    this.frame.allow = "clipboard-write";
    // Rule 6.
    this.frame.addEventListener("pointerenter", this.share);
    window.addEventListener("focus", this.share);
    this.pane.append(bar, this.frame);
    // Rule 5.
    window.addEventListener("message", this.heard);
    this.watching.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    void invoke<Opened>("frontend_open", { target, ...relayed(route) })
      .then((opened) => {
        // Rule 4: disposed while it opened.
        if (this.disposed) {
          void invoke("frontend_close", { id: opened.id });
          return;
        }
        this.opened = opened;
        this.where.textContent = new URL(opened.url).origin;
        this.frame.src = opened.url;
      })
      .catch((error: unknown) => {
        // Rule 3.
        this.where.textContent = `could not open: ${error instanceof Error ? error.message : String(error)}`;
        this.where.classList.add("failed");
      });
  }

  /** Rule 5: the theme on the root, sent to the frame's own origin. */
  private tell(): void {
    if (!this.opened) return;
    this.frame.contentWindow?.postMessage({ diverge: "theme", theme: document.documentElement.dataset.theme ?? null }, new URL(this.opened.url).origin);
  }

  /** Rule 4. */
  dispose(): void {
    this.disposed = true;
    window.removeEventListener("message", this.heard);
    window.removeEventListener("focus", this.share);
    this.watching.disconnect();
    if (this.opened) void invoke("frontend_close", { id: this.opened.id });
    this.opened = null;
    this.pane.replaceChildren();
  }
}
