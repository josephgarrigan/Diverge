// One grant, by the kind it is over.

import { z } from "zod";
import * as daemons from "./daemons/index.js";
import * as events from "../../shared/permission/events/index.js";
import * as identities from "./identities/index.js";
import * as images from "./images/index.js";
import * as postgres from "../../shared/permission/postgres/index.js";
import * as postgres_compartments from "./postgres_compartments/index.js";
import * as providers from "./providers/index.js";
import * as providers_daemons from "./providers_daemons/index.js";
import * as accounts from "./accounts/index.js";
import * as agents from "./agents/index.js";
import * as agents_templates from "./agents_templates/index.js";
import * as roles from "./roles/index.js";
import * as tools from "./tools/index.js";
import * as tools_templates from "./tools_templates/index.js";
import * as volumes from "./volumes/index.js";

/**
 * One grant: a permission over one kind of thing the daemon holds.
 * Externally tagged by the kind's name — one object with one member,
 * `{"agents":…}`, `{"providers":…}` — whose value is that kind's
 * `Permission`, in one of the shapes `grant` states. Snake case on
 * the wire: `"agents"`, `"agents_templates"`, `"tools"`,
 * `"tools_templates"`, `"providers"`, `"providers_daemons"`,
 * `"daemons"`, `"accounts"`, `"roles"`, `"volumes"`, `"postgres"`,
 * `"postgres_compartments"`, `"events"`, `"images"`, `"identities"` —
 * the kinds of `shared.permission.Grant`, which this is built of.
 */
export const Grant = z.union([
  /** Over agents: see `agents.Permission`. */
  z.strictObject({ agents: agents.Permission }),
  /** Over agent templates: see `agents_templates.Permission`. */
  z.strictObject({ agents_templates: agents_templates.Permission }),
  /** Over tools: see `tools.Permission`. */
  z.strictObject({ tools: tools.Permission }),
  /** Over tool templates, and over giving agents the tools made from them: see `tools_templates.Permission`. */
  z.strictObject({ tools_templates: tools_templates.Permission }),
  /** Over the daemon's providers: see `providers.Permission`. */
  z.strictObject({ providers: providers.Permission }),
  /** Through the daemon's providers, over the daemons connected to them: see `providers_daemons.Permission`. */
  z.strictObject({ providers_daemons: providers_daemons.Permission }),
  /** Over the remote daemons it reaches: see `daemons.Permission`. */
  z.strictObject({ daemons: daemons.Permission }),
  /** Over accounts: see `accounts.Permission`. */
  z.strictObject({ accounts: accounts.Permission }),
  /** Over roles: see `roles.Permission`. */
  z.strictObject({ roles: roles.Permission }),
  /** Over volumes: see `volumes.Permission`. */
  z.strictObject({ volumes: volumes.Permission }),
  /** Over the database: see `postgres.Permission`. */
  z.strictObject({ postgres: postgres.Permission }),
  /** Over the database's compartments: see `postgres_compartments.Permission`. */
  z.strictObject({ postgres_compartments: postgres_compartments.Permission }),
  /** Over the events: see `events.Permission`. */
  z.strictObject({ events: events.Permission }),
  /** Over images: see `images.Permission`. */
  z.strictObject({ images: images.Permission }),
  /** Over the host's identities: see `identities.Permission`. */
  z.strictObject({ identities: identities.Permission }),
]);
export type Grant = z.infer<typeof Grant>;
