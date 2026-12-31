// The container's tree, watched.

import type { Answered } from "../../../../client/answered.js";
import type { ChannelStream } from "../../../../client/channel_stream.js";
import * as filetree from "../../server/channel_response/filetree/frame.js";
import type * as tree from "../../../../../../../shared/filetree/response/frame.js";
import type { Error as Refusal } from "../../../../../../../shared/error.js";

/** A snapshot, then every change, until the watch ends; an `error` is the tree that could not be watched, or is no longer. */
export const Filetree: Answered<tree.Frame, Refusal> = (payload) => {
  const frame = filetree.decode(payload);
  if (frame === "too_large") {
    return "too_large";
  }
  return "filetree" in frame ? { item: frame.filetree } : { refusal: frame.error };
};

/** The changes on the container's tree, for as long as the watch lasts. */
export type FiletreeStream = ChannelStream<tree.Frame, Refusal>;
