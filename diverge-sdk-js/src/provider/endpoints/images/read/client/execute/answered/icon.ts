// An icon's answer, read.

import type { Answered } from "../../../../../containers/client/answered.js";
import * as response from "../../../../../../../shared/containers/icon/response/frame.js";

/**
 * The one frame of an icon's channel, whole: the file's bytes, that
 * the image ships no such icon, an error, or that the file is too
 * large. It has no refusal: each of the four is an answer, and a
 * caller that carries the answer on, as a civilization does, carries it as
 * it came.
 */
export const Icon: Answered<response.Frame, never> = (payload) => ({ item: response.decode(payload) });
