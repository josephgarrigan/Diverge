// The request, made.

import { z } from "zod";
import { RequestId } from "../../../id.js";

/** The request exists: the parties it is made of list it. */
export const Created = z.object({
  /** What it is known by, drawn at random by the civilization: what each party lists it under, and answers it by. */
  id: RequestId,
});
export type Created = z.infer<typeof Created>;
