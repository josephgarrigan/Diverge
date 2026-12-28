// One chunk of the agentic loop: one of fifteen kinds.

import { z } from "zod";
import * as rmcp from "../../../../../../../shared/mcp/rmcp.js";
import { AssistantAudioContentChunk } from "./assistant_audio_content_chunk.js";
import { AssistantImageContentChunk } from "./assistant_image_content_chunk.js";
import { AssistantReasoningChunk } from "./assistant_reasoning_chunk.js";
import { AssistantRefusalChunk } from "./assistant_refusal_chunk.js";
import { AssistantTextContentChunk } from "./assistant_text_content_chunk.js";
import { AssistantToolCallChunk } from "./assistant_tool_call_chunk.js";
import { NotificationChunk } from "./notification_chunk.js";
import { StructuredDecisionsResponseChunk } from "./structured_decisions_response_chunk.js";
import { ToolResponseChunk } from "./tool_response_chunk.js";
import { UserAudioContentChunk } from "./user_audio_content_chunk.js";
import { UserImageContentChunk } from "./user_image_content_chunk.js";
import { UserResourceChunk } from "./user_resource_chunk.js";
import { UserResourceLinkChunk } from "./user_resource_link_chunk.js";
import { UserStructuredDecisionsChunk } from "./user_structured_decisions_chunk.js";
import { UserTextContentChunk } from "./user_text_content_chunk.js";

/**
 * One chunk of a streaming agentic loop.
 *
 * Each chunk is ONE event, not a struct of mostly-absent optionals. A
 * consumer learns what happened by matching, rather than by inspecting
 * which fields happen to be set.
 *
 * **Untagged, discriminated by payload.** serde adds no tag of its own;
 * instead every variant's payload carries a `type` field whose value no
 * other variant can produce — each `type` is its own single-variant
 * enum, so a wrong value fails to deserialize instead of arriving as
 * data nobody checks. So the wire shape is the event itself rather than
 * a wrapper around one, and deserialization is still unambiguous — the
 * `type` constants do the work a tag would, without a level of nesting.
 *
 * That also means variant order here is not load-bearing. Untagged
 * deserialization takes the first variant that matches, and with
 * distinct `type` constants at most one ever can.
 *
 * Parsed, a chunk is written as the Rust's serde writes it: see
 * `written`.
 */
export const AgenticLoopChunk = z.discriminatedUnion("type", [
  AssistantReasoningChunk,
  AssistantTextContentChunk,
  AssistantImageContentChunk,
  AssistantAudioContentChunk,
  AssistantToolCallChunk,
  AssistantRefusalChunk,
  ToolResponseChunk,
  UserTextContentChunk,
  UserImageContentChunk,
  UserAudioContentChunk,
  UserResourceChunk,
  UserResourceLinkChunk,
  UserStructuredDecisionsChunk,
  StructuredDecisionsResponseChunk,
  NotificationChunk,
]).overwrite((chunk) => written(chunk) as typeof chunk);
export type AgenticLoopChunk = z.infer<typeof AgenticLoopChunk>;

/** A `TopLogprob`'s members, in the Rust's order. */
const TOP_LOGPROB = ["token", "bytes", "logprob"];

/** A `Logprob`, its members and its top logprobs' in the Rust's order. */
function logprob(value: unknown): unknown {
  return rmcp.ordered(value, [...TOP_LOGPROB, "top_logprobs"], { top_logprobs: rmcp.each((top) => rmcp.ordered(top, TOP_LOGPROB)) });
}

/** The writers of a chunk's own members that are not MCP's. */
const OWN: rmcp.Writers = { logprobs: rmcp.each(logprob) };

/**
 * A chunk as the Rust's serde writes it: `type` first, then the
 * chunk's own members in its struct's order, then the MCP shape it
 * flattens — a content block's members, a resource's, a tool
 * result's — in rmcp's order, its `content` always written, `[]`
 * where there is none. A chunk of no MCP shape keeps its members in
 * the struct's order, its `_meta` last.
 */
export function written(chunk: AgenticLoopChunk): unknown {

  switch (chunk.type) {
    case "assistant_reasoning":
    case "assistant_text_content":
    case "assistant_refusal":
      return rmcp.flattened(chunk, ["type", "parent_tool_call_id", "logprobs"], rmcp.TEXT, OWN);
    case "assistant_image_content":
    case "assistant_audio_content":
      return rmcp.flattened(chunk, ["type", "parent_tool_call_id"], rmcp.MEDIA);
    case "assistant_tool_call":
      return rmcp.ordered(chunk, ["type", "parent_tool_call_id", "id", "_meta", "name", "arguments"]);
    case "tool_response":
      return rmcp.flattenedCallToolResult(chunk, ["type", "parent_tool_call_id", "id"]);
    case "user_text_content":
      return rmcp.flattened(chunk, ["type", "key"], rmcp.TEXT);
    case "user_image_content":
    case "user_audio_content":
      return rmcp.flattened(chunk, ["type", "key"], rmcp.MEDIA);
    case "user_resource":
      return rmcp.flattened(chunk, ["type", "key"], rmcp.EMBEDDED_RESOURCE);
    case "user_resource_link":
      return rmcp.flattened(chunk, ["type", "key"], rmcp.RESOURCE);
    case "user_structured_decisions": {
      // The `Decision` flat after `type`, in its schema's order, then `_meta`.
      const { type, _meta, ...decision } = chunk;
      return { type, ...decision, _meta };
    }
    case "structured_decisions_response":
      return rmcp.ordered(chunk, ["type", "key", "decisions", "_meta"]);
    case "notification":
      return rmcp.ordered(chunk, ["type", "is_fatal", "message", "_meta"]);
  }
}
