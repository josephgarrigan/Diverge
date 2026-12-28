// A tool's log, folded into messages as its items arrive.

import type { civilization, shared } from "@diverge/sdk";
import { agoElement } from "./ago";
import { type Card, Section, type SectionKind, answer, argumentsLine, callCard, commandCard, errorCard, errorCount, toolCallCard } from "./card";
import { jsonBlock } from "./json";
import { contentElement } from "./media";
import { caller } from "./sender";

type Item = civilization.tool_log.ItemWrapper | civilization.command_log.ItemWrapper;
type Caller = shared.mcp.attestation.Caller;

/** The message being added to: whose asks it holds, as a key, and where its blocks go; a section's, its section. */
type Open = { key: string; blocks: HTMLElement; section?: Section };

/**
 * The log of one tool, drawn into `body` as messages.
 *
 * The rules:
 *
 * 1. A message is one caller's run: its asks, and the notifications
 *    the tool sent on its session, labelled by the caller (`caller`)
 *    once, at its head, with when it began. An ask or a notification
 *    of the same caller joins the open message; another caller's
 *    starts a new one.
 * 2. A call is a card: the tool's own name for what was called, over
 *    its arguments as JSON. Its result fills the card, matched by the
 *    call's index — its content drawn block by block, or its
 *    structured content when it has none — marked done, or failed when
 *    the tool said it is an error; a call error fills it red.
 * 3. A read is a card naming the resource, filled by its contents or
 *    its error the same way.
 * 4. An answer whose ask the log has not shown is a message of its own.
 * 5. A notification is a block of its recipient's run (rule 1),
 *    showing its JSON. An error is a card in the errors' section
 *    (`Section`): consecutive errors within one stretch of time are
 *    one framed run, with when it began at its head, each saying the
 *    error in words, closed; opened, its JSON. It closes the open
 *    message. An error the log kept several times in a row says how
 *    many after the words, `×count`; sent again as it is counted, its
 *    card's count is set in place (`again`).
 * 6. `active` and `inactive` draw nothing and close nothing: they only
 *    light and dim the sheet's live dot. `deployed` draws nothing; an
 *    `undeployed` with a reason — the run ended unexpectedly — is an
 *    error (rule 5) saying why and whether it was interrupted, and any
 *    other draws nothing. An ask the run went down under is filled red
 *    as interrupted.
 * 7. Every item comes whole and is drawn as it comes.
 * 8. A command — a request the tool, or the account whose log this
 *    is, put to the civilization — is a card titled by its path, over its
 *    request as JSON, marked at once: ✓ when the civilization let it through,
 *    ✕ and red when it refused. Consecutive commands within one stretch
 *    of time (`SECTION_GAP`) are one run, labelled "commands", with
 *    when it began; a command closes a caller's run and a call closes
 *    the commands' run, as rule 1 says of callers.
 */
export class ToolFold {
  private open: Open | null = null;
  private readonly cards = new Map<number, Card>();
  /** Rule 5: each error's card, by its `logs_index`. */
  private readonly errors = new Map<number, HTMLElement>();

  constructor(
    private readonly body: HTMLElement,
    private readonly active: (on: boolean) => void,
  ) {}

  /** One item of the log, in order. */
  push(item: Item): void {
    switch (item.type) {
      case "call": {
        // Rules 1 and 2.
        const card = this.ask(item, item.caller, toolCallCard(item.name, null));
        card.args.replaceChildren(jsonBlock(item.arguments ?? {}));
        if (card.asked) card.asked.textContent = argumentsLine(item.arguments ?? {});
        break;
      }
      case "read":
        // Rules 1 and 3.
        this.ask(item, item.caller, callCard(`read · ${item.uri}`));
        break;
      case "call_result": {
        const content = (item.result.content ?? []) as ({ type: string } & Record<string, unknown>)[];
        const drawn = content.map((block) => contentElement(block));
        if (content.length === 0 && item.result.structuredContent !== undefined) drawn.push(jsonBlock(item.result.structuredContent));
        this.fill(item, item.call, drawn, item.result.isError === true);
        break;
      }
      case "read_result": {
        const drawn = item.result.contents.map((resource) => contentElement({ type: "resource", resource }));
        this.fill(item, item.read, drawn, false);
        break;
      }
      case "call_error":
        this.fill(item, item.call, [jsonBlock(item.error)], true);
        break;
      case "read_error":
        this.fill(item, item.read, [jsonBlock(item.error)], true);
        break;
      case "call_interrupted":
        this.fill(item, item.call, [jsonBlock({ interrupted: true })], true);
        break;
      case "read_interrupted":
        this.fill(item, item.read, [jsonBlock({ interrupted: true })], true);
        break;
      case "notification": {
        // Rules 1 and 5.
        const block = document.createElement("div");
        block.className = "notify";
        block.append(jsonBlock(item.notification));
        this.join(item, item.to).append(block);
        break;
      }
      case "error": {
        // Rule 5.
        const card = errorCard("error", item.error, item.count);
        this.errors.set(item.logs_index, card);
        this.section("errors", item.created).add(card, item.created);
        break;
      }
      case "command":
        // Rule 8.
        this.section("commands", item.created).add(commandCard(item), item.created);
        break;
      case "active":
      case "inactive":
        // Rule 6.
        this.active(item.type === "active");
        break;
      case "deployed":
        break;
      case "undeployed":
        // Rule 6.
        this.active(false);
        if (item.reason !== undefined) this.section("errors", item.created).add(errorCard("stopped", { reason: item.reason, interrupted: item.interrupted }), item.created);
        break;
    }
  }

  /** Rule 5: an item sent again, as it now is, drawn in place; whether it could be. Only an error's count changes. */
  again(item: Item): boolean {
    if (item.type !== "error") return false;
    const card = this.errors.get(item.logs_index);
    if (!card) return false;
    errorCount(card, item.count);
    return true;
  }

  /** A line of the sheet's own, outside any message: the log ended, was refused, or failed. */
  note(text: string): void {
    this.open = null;
    const el = document.createElement("div");
    el.className = "note";
    el.textContent = text;
    this.body.append(el);
  }

  /** Nothing to stop: every item is drawn as it comes. */
  dispose(): void {}

  /** Rule 1: an ask's card, in its caller's message. */
  private ask(item: Item, who: Caller, card: Card): Card {
    this.cards.set(item.logs_index, card);
    this.join(item, who).append(card.card);
    return card;
  }

  /** Rule 8: the open section if it is of `kind`, else a new one. */
  private section(kind: SectionKind, created: string): Section {
    if (this.open?.section?.takes(kind, created)) return this.open.section;
    const section = new Section(this.body, kind, created);
    this.open = { key: `section:${kind}`, blocks: section.blocks, section };
    return section;
  }

  /** Rule 1: the open message if it is `who`'s, else a new one; where its blocks go. */
  private join(item: Item, who: Caller): HTMLElement {
    const from = caller(who);
    if (this.open?.key !== from.key) this.open = { key: from.key, blocks: this.message(from.label, from.tone, item.created) };
    return this.open.blocks;
  }

  /** Rules 2 to 4: an answer into its ask's card, or a message of its own. */
  private fill(item: Item, ask: number, drawn: HTMLElement[], failed: boolean): void {
    const card = this.cards.get(ask);
    if (card) {
      answer(card, drawn, failed);
      return;
    }
    const blocks = this.message("answer", "tool", item.created, failed);
    blocks.append(...drawn);
    this.open = null;
  }

  /** A message with its label and when it began; where its blocks go. */
  private message(label: string, tone: string, created: string, failed = false): HTMLElement {
    const message = document.createElement("article");
    message.className = `message ${tone}${failed ? " failed" : ""}`;
    const head = document.createElement("header");
    const name = document.createElement("span");
    name.className = "label";
    name.textContent = label;
    head.append(name, agoElement(created));
    const blocks = document.createElement("div");
    blocks.className = "blocks";
    message.append(head, blocks);
    this.body.append(message);
    return blocks;
  }
}
