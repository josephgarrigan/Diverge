// An agent's log, folded into messages as its items arrive.

import type { civilization } from "@diverge/sdk";
import { agoElement } from "./ago";
import { type Card, Section, type SectionKind, answer, answersElement, argumentsLine, commandCard, decide, decisionCard, errorCard, errorCount, notificationCard, serverPrefix, toolCallCard } from "./card";
import { jsonBlock } from "./json";
import { audioElement, contentElement, imageElement, resourceElement, textElement } from "./media";
import { anonymous, sender } from "./sender";

type Item = civilization.agent_log.ItemWrapper;
/** The log's place and time, beside an item's own members. */
type Kept = { logs_index: number; created: string };
/** A structured decision, as the log keeps it. */
type Decided = Kept & civilization.agent_log.UserStructuredDecisions;
/** A decision's answers, as the log keeps them. */
type Answered = Kept & civilization.agent_log.StructuredDecisionsResponse;
type Creator = civilization.creator.Creator;

/** A user part, loosely: its type, its inbox key — absent where it has no sender — and its members. */
type Part = { type: string; key?: string } & Record<string, unknown>;

/** The five kinds of user part, by `type`. */
const PARTS = new Set(["user_text_content", "user_image_content", "user_audio_content", "user_resource", "user_resource_link"]);

/** A user part other than its text, drawn: an image, a sound, a resource, or else its JSON. */
function partElement(part: Part): HTMLElement {
  const str = (key: string) => (typeof part[key] === "string" ? (part[key] as string) : "");
  switch (part.type) {
    case "user_text_content":
      return textElement(str("text"));
    case "user_image_content":
      return imageElement(str("data"), str("mimeType"));
    case "user_audio_content":
      return audioElement(str("data"), str("mimeType"));
    case "user_resource": {
      const r = (part.resource ?? {}) as Record<string, unknown>;
      return typeof r.text === "string" ? textElement(r.text) : resourceElement(String(r.uri ?? "resource"));
    }
    case "user_resource_link":
      return resourceElement(`${str("name")} — ${str("uri")}`);
    default:
      return jsonBlock(part);
  }
}

/** What a run of text is: the agent's words, its reasoning, or its refusal. */
type TextKind = "text" | "reasoning" | "refusal";

/** A block whose content grows: its buffer, and how it is drawn again. */
type Growing = { buffer: string; draw: () => void };

/** A tool call's card and its arguments as they grow, and whether its response has come. */
type Call = { args: Growing; card: Card; answered: boolean };

/** The message being added to: its role, as a key, and where its blocks go. */
type Open = { role: string; blocks: HTMLElement };

/**
 * The log of one agent, drawn into `body` as messages.
 *
 * The rules:
 *
 * 1. A message is a run of items with one role and one label. Each
 *    item continues the open message or starts a new one, and the
 *    label — with when the message began — is drawn once, at its head.
 * 2. Every assistant chunk joins the open assistant message, or starts
 *    one, labelled "assistant". Within it:
 *    - text fragments are added to the current text block, so any
 *      number in a row read as one text;
 *    - an image or a sound ends the current text block and is drawn
 *      below it, and text after it starts a new block below that;
 *    - reasoning and refusals are text blocks of their own kinds:
 *      reasoning a closed disclosure, a refusal drawn red;
 *    - a tool call is one card per call id, closed until opened: its
 *      tool name, as the agent called it, and a mark — pending, done, or failed —
 *      over its arguments, the fragments added together and shown as
 *      JSON once they parse, and its response beneath them. A call of
 *      an id that has had its response is another call, with a card of
 *      its own: a program may number its calls anew at each turn.
 *      So is one begun before the agent ceased to work: `inactive`
 *      and `undeployed` end every call, answered or not.
 * 3. A tool response goes into its call's card, matched by id, its
 *    content drawn block by block, the card marked failed when it is
 *    an error; the open message stays open. A response whose call the
 *    log has not shown, or that comes after the call ended (rule 2), is
 *    a message of its own, labelled "tool".
 * 4. A user part joins the open message only when that message is a
 *    user message from the same sender; its label is the sender
 *    (`sender`), never "user". Within it, text and media follow rule
 *    2's text rules, and the texts of two different messages are
 *    kept a blank line apart. A part a tool sent is a user message
 *    like any other, labelled by the tool. A part with no sender —
 *    one the run streamed that is of no message sent through the
 *    civilization, which the log keeps with no `sender` and no `key` — is
 *    a user message like any other too, drawn by the same code,
 *    its sender the one `anonymous`, labelled so in italics.
 * 5. A run's `deployed` and an `undeployed` with no reason draw
 *    nothing, and close the open message, though not an open section
 *    (rule 8); an `undeployed` with a reason — the run ended
 *    unexpectedly — is an error (rule 8) saying why and whether it was
 *    interrupted. `active` and `inactive` draw nothing and close
 *    nothing: they only light and dim the sheet's live dot.
 * 8. Commands, errors, notifications and structured decisions are
 *    sections (`Section`): consecutive items of one kind within one
 *    stretch of time — none more than `SECTION_GAP` after the last —
 *    are one framed run, with when it began at its head. Anything drawn
 *    of another kind, or an item later than that, starts another.
 *    - A command — a request the agent put to the civilization — is a card
 *      titled by its path over its request, ✓ when the civilization let it
 *      through, ✕ and red when it refused.
 *    - An error is a card saying it in words, closed; opened, its JSON.
 *      An error the log kept several times in a row says how many
 *      after the words, `×count`; sent again as it is counted, its
 *      card's count is set in place (`again`).
 *    - A notification — the agent loop's own word on its run — is a
 *      card naming the agent loop and its first line, closed; opened,
 *      all of it; red when fatal.
 *    - A structured decision is a card with a rank, who asked, and the
 *      first line of what was asked, closed; opened, its content and
 *      each question. Its answers go into its card, matched by the
 *      log's `id`, wherever they come, as a tool response goes into
 *      its call's; the open message stays open. Answers whose decision
 *      the log has not shown are drawn alone, in a decisions section,
 *      as a tool response with no call is a message of its own.
 * 6. A chunk made inside a tool call is drawn as if it were not.
 * 7. Growing blocks are drawn again at most once an animation frame,
 *    only those that grew.
 */
export class Fold {
  private open: Open | null = null;
  private text: { kind: TextKind; block: Growing; key: string | null } | null = null;
  /** Rule 8: the open section. */
  private section: Section | null = null;
  private readonly calls = new Map<string, Call>();
  /** Rule 8: each structured decision's card, by the log's `id` for it. */
  private readonly decisions = new Map<number, Card>();
  /** Rule 8: each error's card, by its `logs_index`. */
  private readonly errors = new Map<number, HTMLElement>();
  private readonly names = new Map<string, string>();
  private readonly dirty = new Set<Growing>();
  private frame: number | null = null;

  constructor(
    private readonly body: HTMLElement,
    private readonly images: Map<string, string>,
    private readonly active: (on: boolean) => void,
  ) {}

  /** One item of the log, in order. */
  push(item: Item): void {
    // Rule 8: a structured decision carries a sender and a key too, so it is caught before a user part is.
    // The log reads either as its own kind, ahead of a chunk's.
    if (item.type === "user_structured_decisions") return this.decision(item as Decided);
    if (item.type === "structured_decisions_response") return this.answers(item as Answered);
    // A user part is the one item with a sender and an inbox key; a tool response's loose members are never one.
    if ("sender" in item && "key" in item && item.type.startsWith("user_")) return this.user(item, item.sender as Creator);
    // Rule 4: a user part with no sender is anonymous's.
    if (!("sender" in item) && PARTS.has(item.type)) return this.user(item, null);
    switch (item.type) {
      case "assistant_text_content":
      case "assistant_reasoning":
      case "assistant_refusal": {
        this.ensure("assistant", "assistant", "agent", item.created);
        const kind: TextKind = item.type === "assistant_text_content" ? "text" : item.type === "assistant_reasoning" ? "reasoning" : "refusal";
        this.appendText(kind, item.text, null);
        break;
      }
      case "assistant_image_content":
        this.ensure("assistant", "assistant", "agent", item.created);
        this.place(imageElement(item.data, item.mimeType));
        break;
      case "assistant_audio_content":
        this.ensure("assistant", "assistant", "agent", item.created);
        this.place(audioElement(item.data, item.mimeType));
        break;
      case "assistant_tool_call":
        this.ensure("assistant", "assistant", "agent", item.created);
        this.call(item.id, item.name, item.arguments ?? "");
        break;
      case "tool_response": {
        // Rule 3.
        const content = (item.content ?? []) as ({ type: string } & Record<string, unknown>)[];
        const drawn = content.map((block) => contentElement(block));
        if (content.length === 0 && item.structuredContent !== undefined) drawn.push(jsonBlock(item.structuredContent));
        const call = this.calls.get(item.id);
        if (call) {
          call.answered = true;
          answer(call.card, drawn, item.isError === true);
          break;
        }
        this.close();
        this.ensure("tool", "tool", "tool", item.created);
        for (const el of drawn) this.place(el);
        if (item.isError) this.open?.blocks.parentElement?.classList.add("failed");
        this.close();
        break;
      }
      case "deployed":
        // Rule 5: drawing nothing, it leaves a section open.
        if (this.section === null) this.close();
        break;
      case "undeployed":
        // Rules 2, 5 and 8.
        this.calls.clear();
        this.active(false);
        if (item.reason !== undefined) this.inSection("errors", item.created).add(errorCard("stopped", { reason: item.reason, interrupted: item.interrupted }), item.created);
        else if (this.section === null) this.close();
        break;
      case "active":
      case "inactive":
        // Rules 2 and 5.
        if (item.type === "inactive") this.calls.clear();
        this.active(item.type === "active");
        break;
      case "error": {
        // Rule 8.
        const card = errorCard("error", item.error, item.count);
        this.errors.set(item.logs_index, card);
        this.inSection("errors", item.created).add(card, item.created);
        break;
      }
      case "command":
        // Rule 8.
        this.inSection("commands", item.created).add(commandCard(item), item.created);
        break;
      case "notification": {
        // Rule 8: the agent loop's own.
        const { card, body, summarize } = notificationCard("agent loop", item.is_fatal);
        const said = typeof item.message === "string" ? item.message : JSON.stringify(item.message);
        body.append(typeof item.message === "string" ? textElement(item.message) : jsonBlock(item.message));
        summarize(said);
        this.inSection("notifications", item.created).add(card, item.created);
        break;
      }
      default:
        // Anything the sheet has no drawing for is shown as it is.
        this.close();
        this.ensure("other", item.type, "tool", item.created);
        this.place(jsonBlock(item));
        this.close();
    }
  }

  /** Rule 8: an item sent again, as it now is, drawn in place; whether it could be. Only an error's count changes. */
  again(item: Item): boolean {
    if (item.type !== "error") return false;
    const card = this.errors.get(item.logs_index);
    if (!card) return false;
    errorCount(card, item.count);
    return true;
  }

  /** A line of the sheet's own, outside any message: the log ended, was refused, or failed. */
  note(text: string): void {
    this.close();
    const el = document.createElement("div");
    el.className = "note";
    el.textContent = text;
    this.body.append(el);
  }

  /** Rule 4. */
  private user(item: Item, creator: Creator | null): void {
    const from = creator === null ? anonymous : sender(creator, this.images);
    this.ensure(`user:${from.key}`, from.label, from.anonymous ? `${from.tone} anonymous` : from.tone, item.created);
    const part = item as unknown as Part;
    if (part.type === "user_text_content") this.appendText("text", typeof part.text === "string" ? part.text : "", part.key ?? null);
    else this.place(partElement(part));
  }

  /** Rule 8: a structured decision's card, in a decisions section, held by its id. */
  private decision(item: Decided): void {
    const from = item.sender ? sender(item.sender, this.images) : anonymous;
    const content = item.content as ({ type: string } & Record<string, unknown>)[];
    const card = decisionCard(from.label, content, item.questions);
    this.decisions.set(item.id, card);
    this.inSection("decisions", item.created).add(card.card, item.created);
  }

  /** Rule 8: a decision's answers, into its card; with no card held, alone in a decisions section. */
  private answers(item: Answered): void {
    const card = this.decisions.get(item.id);
    if (card) {
      decide(card, item.decisions);
      return;
    }
    this.inSection("decisions", item.created).add(answersElement(item.decisions), item.created);
  }

  /** Rule 8: the open section if it takes an item of `kind` made at `created`, else a new one, closing whatever was open. */
  private inSection(kind: SectionKind, created: string): Section {
    const role = `section:${kind}`;
    if (this.open?.role === role && this.section?.takes(kind, created)) return this.section;
    this.close();
    const section = new Section(this.body, kind, created);
    this.open = { role, blocks: section.blocks };
    this.section = section;
    return section;
  }

  /** Rule 1: the open message if its role is `role`, else a new one with its label. */
  private ensure(role: string, label: string, tone: string, created: string): void {
    if (this.open?.role === role) return;
    this.close();
    const message = document.createElement("article");
    message.className = `message ${tone}`;
    const head = document.createElement("header");
    const name = document.createElement("span");
    name.className = "label";
    name.textContent = label;
    head.append(name, agoElement(created));
    const blocks = document.createElement("div");
    blocks.className = "blocks";
    message.append(head, blocks);
    this.body.append(message);
    this.open = { role, blocks };
  }

  /** Close the open message: whatever comes next starts its own. */
  private close(): void {
    this.open = null;
    this.text = null;
    this.section = null;
  }

  /** Put a finished block in the open message, ending its text block (rule 2). */
  private place(el: HTMLElement): void {
    this.text = null;
    this.open?.blocks.append(el);
  }

  /** Rules 2 and 4: add text to the current block of its kind, or start one. */
  private appendText(kind: TextKind, text: string, key: string | null): void {
    if (this.text && this.text.kind === kind) {
      // Two user messages in one run keep a blank line between them.
      const gap = key !== null && this.text.key !== null && key !== this.text.key ? "\n\n" : "";
      this.text.block.buffer += gap + text;
      this.text.key = key;
      this.mark(this.text.block);
      return;
    }
    const el = document.createElement("div");
    let block: Growing;
    if (kind === "reasoning") {
      const details = document.createElement("details");
      details.className = "reasoning";
      const summary = document.createElement("summary");
      summary.textContent = "reasoning";
      const inner = document.createElement("div");
      details.append(summary, inner);
      el.append(details);
      // Built only while open, as the old viewer's disclosures are.
      block = { buffer: text, draw: () => details.open && inner.replaceChildren(textElement(block.buffer)) };
      details.addEventListener("toggle", () => block.draw());
    } else {
      el.className = kind === "refusal" ? "refusal" : "";
      block = { buffer: text, draw: () => el.replaceChildren(textElement(block.buffer)) };
    }
    this.open?.blocks.append(el);
    this.text = { kind, block, key };
    this.mark(block);
  }

  /** Rule 2: a tool call's card, made at its first fragment and grown by the rest. */
  private call(id: string, name: string, args: string): void {
    this.text = null;
    this.names.set(id, name);
    const known = this.calls.get(id);
    if (known && !known.answered) {
      known.args.buffer += args;
      this.mark(known.args);
      return;
    }
    const card = toolCallCard(name, serverPrefix(name));
    const body = card.args;
    const block: Growing = {
      buffer: args,
      draw: () => {
        let parsed: unknown;
        try {
          parsed = block.buffer.trim() === "" ? undefined : JSON.parse(block.buffer);
        } catch {
          parsed = undefined;
        }
        if (parsed === undefined) body.textContent = block.buffer;
        else body.replaceChildren(jsonBlock(parsed));
        if (card.asked) card.asked.textContent = parsed === undefined ? "" : argumentsLine(parsed);
      },
    };
    this.calls.set(id, { args: block, card, answered: false });
    this.open?.blocks.append(card.card);
    this.mark(block);
  }

  /** Rule 7. */
  private mark(block: Growing): void {
    this.dirty.add(block);
    if (this.frame !== null) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = null;
      for (const b of this.dirty) b.draw();
      this.dirty.clear();
    });
  }

  /** Stop drawing: a frame asked for is not drawn. */
  dispose(): void {
    if (this.frame !== null) cancelAnimationFrame(this.frame);
    this.frame = null;
    this.dirty.clear();
  }
}
