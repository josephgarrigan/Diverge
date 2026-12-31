// An agent's or a tool's template, shown as JSON.

import { civilization } from "@diverge/sdk";
import { handle, relayed, type Route } from "../lib/wire";
import { refused, unanswered } from "../lib/words";
import type { Template } from "../world/model";
import { jsonBlock } from "./json";

/** What a get of either family answers, as far as this pane reads it: the template found, or why not. */
type Answer = { found: { template: unknown } } | "not_found" | "unauthorized" | { unauthorized_with_error: unknown } | { unauthorized_with_message: string } | { error: unknown };

/** One template asked for with its arguments, of its family: an agent's of `agents templates get`, a tool's of `tools templates get`. */
function get(template: Template, route: Route): Promise<Answer> {
  const frame = { id: template.id, arguments: true, ...relayed(route) };
  return template.kind === "agent"
    ? civilization.endpoints.agents.templates.get.client.execute(handle, frame)
    : civilization.endpoints.tools.templates.get.client.execute(handle, frame);
}

/**
 * The template tab: the template an agent or a tool was made from, as
 * JSON.
 *
 * The rules:
 *
 * 1. It is asked of the civilization the route reaches, by its id, once: the
 *    first time the tab is shown. A template's id is the hash of the
 *    template, so what the id names never changes, and nothing is
 *    followed.
 * 2. It is asked with its arguments, which an account authorized to
 *    read the template is shown.
 * 3. What is shown is the template alone — its image, its arguments,
 *    and every other member it was made with — and not when it was
 *    made, who made it or its tags, which are its record's. It is
 *    drawn by `jsonBlock`: pretty, one member a line, each
 *    line hanging under its own indent, and its keys, strings,
 *    numbers and marks each in a colour of their own.
 * 4. A template that is not there, that the account is not authorized to read, or
 *    that could not be asked for is a line saying so, and nothing
 *    else.
 * 5. `dispose` — the sheet closed, or swapped to another node —
 *    empties the pane; an answer that comes after is dropped.
 * 6. Above the template, a head: whose family's template it is, and
 *    its id, whole. The id is not a member of the template — it is
 *    the hash of it — so it stands outside the JSON. The head does
 *    not scroll: only what is under it does, so the id is in sight
 *    however far down the template is read. It is there from the
 *    first, before the template is, and whatever becomes of the
 *    asking.
 */
export class TemplatePane {
  private gone = false;
  /** What scrolls, under the head: the template, or the line in its place. */
  private readonly body: HTMLElement;

  constructor(
    private readonly pane: HTMLElement,
    template: Template,
    route: Route,
  ) {
    // Rule 6.
    const head = document.createElement("div");
    head.className = "template-head";
    const kind = document.createElement("span");
    kind.className = "template-kind";
    kind.textContent = template.kind === "agent" ? "agent template" : "tool template";
    const id = document.createElement("span");
    id.className = "template-id";
    id.textContent = template.id;
    head.append(kind, id);
    this.body = document.createElement("div");
    this.body.className = "template-body";
    this.pane.append(head, this.body);
    this.say("Reading the template…");
    void this.read(template, route);
  }

  /** Rules 1 to 4. */
  private async read(template: Template, route: Route): Promise<void> {
    try {
      const answer = await get(template, route);
      if (this.gone) return;
      if (answer === "not_found") return this.say("This template is not on the civilization.");
      if (answer === "unauthorized") return this.say("This account is not authorized to read the template.");
      if ("unauthorized_with_error" in answer) return this.say(`The template could not be read: ${unanswered(answer)}`);
      if ("unauthorized_with_message" in answer) return this.say(`The template could not be read: ${refused(answer)}`);
      if ("error" in answer) return this.say("The civilization could not read the template.");
      // Rule 3.
      this.body.replaceChildren(jsonBlock(answer.found.template));
    } catch (error) {
      if (!this.gone) this.say(`The template could not be asked for: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  /** A line of the pane's own. */
  private line(words: string): HTMLElement {
    const note = document.createElement("p");
    note.className = "note";
    note.textContent = words;
    return note;
  }

  /** Rule 4: a line, and nothing else. */
  private say(words: string): void {
    this.body.replaceChildren(this.line(words));
  }

  /** Rule 5. */
  dispose(): void {
    this.gone = true;
    this.pane.replaceChildren();
  }
}
