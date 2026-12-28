// What is done to, and through, remote civilizations' records.

import { z } from "zod";

/**
 * The actions over remote civilizations' records, which a grant reaches as far as its `within` says.
 * Snake case on the wire: `"get"`, `"list"`, `"edit"`, `"delete"`, `"relay"`.
 * The first four are over the record itself; `relay` is the one permission to USE the civilization the record reaches, whatever the use.
 *
 * - `get`: Read one, as `civilizations.get` does.
 * - `list`: List them, as `civilizations.list` does; the list sends what the grant reaches.
 * - `edit`: Change one's description and its address, as `civilizations.edit` does.
 * - `delete`: Delete one, as `civilizations.delete` does.
 * - `relay`: Use the civilization the record reaches, as the account the record
 *   names. One action for every use: relay any request to it, the first ID of a
 *   request's `relay`; ask it for images, as
 *   `images.read` does, the civilization asking only the remote civilizations
 *   whose records the grant reaches. What the civilization reached then allows
 *   that account is that civilization's to judge, by its own grants.
 */
export const Over = z.enum(["get", "list", "edit", "delete", "relay"]);
export type Over = z.infer<typeof Over>;
