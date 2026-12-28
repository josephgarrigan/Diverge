// An agent's text as markdown, made safe to show.

import { micromark } from "micromark";
import { gfm, gfmHtml } from "micromark-extension-gfm";
import { linkElement, linkify, webElement } from "../lib/links";

/** Text that has two markdown characters together, a fence, a list, or a link (`](`): worth parsing. Anything else is shown as it is. */
const MARKDOWN = /[#*`[\]|>~_-]{2}|\]\(|```|^\s*([-*+]|\d+\.)\s/m;

/**
 * Fill `into` with `text`, rendered.
 *
 * The rules:
 *
 * 1. Text with no sign of markdown is set as plain text, unparsed.
 * 2. Anything else is markdown with GitHub's extensions. Raw HTML in it
 *    is never HTML: micromark escapes it unless told otherwise, and it
 *    is not told.
 * 3. A link is never a link: every `<a>` becomes a `<span class="link">`
 *    holding its text, so an agent's words cannot navigate the page.
 *    Its `title` is where it was written to go. An image in markdown
 *    becomes its alt text, so nothing is fetched.
 * 4. Newlines are kept as the agent wrote them (`white-space:
 *    pre-line` in the sheet's style).
 * 5. One kind of link goes somewhere: a `diverge://` link the SDK
 *    reads as one (`linkElement`), to a tab of a thing on the civilization
 *    the text came from. As a markdown link's target it keeps the
 *    link's words; written bare, in markdown or in plain text, it is
 *    its own words (`linkify`). One that does not read as a link is
 *    rule 3's, like any other. Every `<a>` is replaced either way,
 *    which is why micromark is let write a target of any scheme.
 * 6. A web link goes somewhere too, though never in the page: an
 *    `http:` or `https:` target is something to press that the
 *    person's own browser opens (`webElement`), its address its
 *    `title`.
 */
export function renderMarkdown(into: HTMLElement, text: string): void {
  // Rule 1.
  if (!MARKDOWN.test(text)) {
    into.textContent = text;
    // Rule 5.
    linkify(into);
    return;
  }
  // Rule 2.
  into.innerHTML = micromark(text, { extensions: [gfm()], htmlExtensions: [gfmHtml()], allowDangerousProtocol: true });
  // Rules 3, 5 and 6.
  for (const a of into.querySelectorAll("a")) {
    const target = a.getAttribute("href") ?? "";
    const goes = linkElement(target, a.textContent ?? "") ?? webElement(target, a.textContent ?? "");
    if (goes) {
      a.replaceWith(goes);
      continue;
    }
    const span = document.createElement("span");
    span.className = "link";
    span.title = target;
    span.textContent = a.textContent;
    a.replaceWith(span);
  }
  for (const img of into.querySelectorAll("img")) {
    const span = document.createElement("span");
    span.className = "link";
    span.textContent = img.alt || "image";
    img.replaceWith(span);
  }
  // Rule 5.
  linkify(into);
}
