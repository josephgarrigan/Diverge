// Who names a tool their authorizer.

import { z } from "zod";
import { Identity } from "../../shared/identity.js";
import { skipEmpty } from "../../wire/encode.js";

/**
 * Everything that names a tool its `Authorizer`, as a delete refused
 * because of it answers: each in the order it came to name it, each
 * list absent when empty. The tool is let go when each account is
 * deleted or edited to name another, and each template is deleted.
 */
export const Named = z.object({
  /** The accounts. */
  accounts: skipEmpty(z.array(Identity)),
  /** The agent templates, by id. */
  agent_templates: skipEmpty(z.array(z.string())),
  /** The tool templates, by id. */
  tool_templates: skipEmpty(z.array(z.string())),
});
export type Named = z.infer<typeof Named>;
