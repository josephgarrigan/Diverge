// Whether a request is authorized, answered.

import type { Answered } from "../answered.js";
import type { Error } from "../../../../../shared/error.js";
import * as frame from "../../../../../shared/containers/authorizer/response/frame.js";
import type { Answer } from "../../../../../shared/containers/authorizer/response/answer.js";

/** The program's answer, once; or why it gave none. */
export const Authorizer: Answered<Answer, Error> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return "answer" in answer ? { item: answer.answer } : { refusal: answer.error };
};
