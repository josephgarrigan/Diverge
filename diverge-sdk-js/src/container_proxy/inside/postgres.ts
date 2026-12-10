// Postgres: where the driver dials, and as whom.
//
// The proxy is a database to the program beside it — three pgwire
// listeners on the container's loopback, one per `Scope`, each
// carrying every connection to that scope's compartment, raw, one
// connection one session. Nothing here speaks the protocol: the
// program's driver does, as it would to any Postgres, and what it
// needs from this package is where — the address, or the whole URL —
// and as whom. The port names the scope; the user names the role,
// `POSTGRES_USER` for the compartment's owner or a name of the
// program's own, see `roleError`, whose name in Postgres `roleName`
// computes. The proxy reads no byte of a connection: it says which
// scope by the listener the socket arrived on, in the channel request
// it opens, and the caller reads the user from the driver's startup
// message. So nothing here needs a socket of its own, and this runs
// wherever the package does.

import { z } from "zod";
import { name as compartmentName, type Compartment } from "../../daemon/endpoints/postgres/compartments/compartment.js";
import type { Request } from "./register/request/request.js";

/**
 * The port of the proxy's pgwire listener for the `instance` scope,
 * inside the container. Each scope has a listener of its own,
 * beside `INSIDE_PORT`, because pgwire is not HTTP and cannot share a
 * listener with the paths, and because the proxy reads no byte of a
 * connection: the port a driver dials is the only thing that can say
 * which scope it means. The proxy binds it; the program's driver
 * dials it; one copy of the number.
 */
export const POSTGRES_INSTANCE_PORT = 81;

/** The port of the proxy's pgwire listener for the `template` scope. See `POSTGRES_INSTANCE_PORT`. */
export const POSTGRES_TEMPLATE_PORT = 82;

/** The port of the proxy's pgwire listener for the `image` scope. See `POSTGRES_INSTANCE_PORT`. */
export const POSTGRES_IMAGE_PORT = 83;

/**
 * The user that connects as the compartment's owner: the role that
 * owns the database, every schema and every object in it, and decides
 * with `GRANT`, `REVOKE` and row security what every other role of the
 * compartment may do. Not a credential: the caller's side is the
 * authority on what the connection may reach.
 */
export const POSTGRES_USER = "admin";

/**
 * The longest role name, in bytes: what Postgres's 63 leaves once the
 * compartment's own name and the `_` before the role's are taken.
 */
export const ROLE_MAX_LEN = 36;

/** Which way a user is no role of a compartment. */
export type RoleErrorKind = "empty" | "long" | "character";

/**
 * Why a user is no role of a compartment: no name at all; more than
 * `ROLE_MAX_LEN` bytes, with how many; or a character other than
 * `a`–`z`, `0`–`9` and `_`, with it.
 */
export class RoleError extends Error {
  /** Which. */
  readonly kind: RoleErrorKind;
  /** How many bytes, for `long`. */
  readonly len: number | undefined;
  /** The character, for `character`. */
  readonly character: string | undefined;

  constructor(kind: RoleErrorKind, detail?: number | string) {
    const len = typeof detail === "number" ? detail : undefined;
    const character = typeof detail === "string" ? detail : undefined;
    super(
      kind === "empty"
        ? "a role name is empty"
        : kind === "long"
          ? `a role name is ${len} bytes, more than ${ROLE_MAX_LEN}`
          : `a role name holds ${debugChar(character ?? "")}, and holds only \`a\` to \`z\`, \`0\` to \`9\` and \`_\``,
    );
    this.name = "RoleError";
    this.kind = kind;
    this.len = len;
    this.character = character;
  }
}

/**
 * A character as Rust's `{:?}` writes a `char`: in single quotes, with
 * `\0`, `\t`, `\r`, `\n`, `\'` and `\\` escaped, and any other control
 * character as `\u{…}`.
 */
function debugChar(character: string): string {
  switch (character) {
    case "\0":
      return "'\\0'";
    case "\t":
      return "'\\t'";
    case "\r":
      return "'\\r'";
    case "\n":
      return "'\\n'";
    case "'":
      return "'\\''";
    case "\\":
      return "'\\\\'";
  }
  return /\p{Cc}/u.test(character) ? `'\\u{${character.codePointAt(0)!.toString(16)}}'` : `'${character}'`;
}

/**
 * Whether a user names a role of a compartment, and why not: the
 * `RoleError`, or `undefined` when it does. The rules, which the
 * caller checks before it makes or dials anything:
 *
 * 1. **One to `ROLE_MAX_LEN` bytes.**
 * 2. **Only `a`–`z`, `0`–`9` and `_`.** Lowercase, so that a name
 *    written unquoted in the program's SQL — `GRANT … TO name` — is
 *    the name, Postgres folding nothing.
 * 3. **`POSTGRES_USER` is the compartment's owner.** Any other is a
 *    role of the compartment's own, made by its first connection with
 *    nothing but the right to connect: what it may do is the owner's
 *    to grant. Its name in Postgres is the compartment's, `_`, and the
 *    name: see `roleName`.
 *
 * The first offending character is the one reported.
 */
export function roleError(role: string): RoleError | undefined {
  if (role.length === 0) {
    return new RoleError("empty");
  }
  const len = new TextEncoder().encode(role).length;
  if (len > ROLE_MAX_LEN) {
    return new RoleError("long", len);
  }
  for (const character of role) {
    if (!/^[a-z0-9_]$/.test(character)) {
      return new RoleError("character", character);
    }
  }
  return undefined;
}

/**
 * A role's name in Postgres, for the program's SQL — a `GRANT`'s
 * `TO`, a row security policy's — computed from what the container
 * was registered with, as the daemon computes it: `registered`, the
 * registration the program was handed; `scope`, which of its three
 * compartments; and `role`, as a connection's user names it.
 * `POSTGRES_USER` is the compartment's owner, whose name is the
 * compartment's (`compartments.name`); any other is that name, `_`,
 * and the role's. Both are `[a-z0-9_]`, so the name is written in SQL
 * as it is, unquoted.
 *
 * The compartment is the one the daemon reaches for the scope: by the
 * registration's `template`, its `index` or `owner`, its `kind`, and
 * its image's digest. Rejects with the `RoleNameError` for what has no
 * name. A promise, as `compartments.name` is: the SHA-256 is Web
 * Crypto's.
 */
export async function roleName(registered: Request, scope: Scope, role: string): Promise<string> {
  const error = roleError(role);
  if (error !== undefined) {
    throw new RoleNameError("role", error);
  }
  const owner = await compartmentName(compartmentOf(registered, scope));
  return role === POSTGRES_USER ? owner : `${owner}_${role}`;
}

/** The compartment the daemon reaches for `scope` of the container `registered` names, or the `RoleNameError` `no_instance`. */
function compartmentOf(registered: Request, scope: Scope): Compartment {
  const template = registered.template;
  switch (scope) {
    case "instance":
      if ("index" in registered) {
        const index = registered.index;
        return registered.kind === "agent"
          ? { instance: { agent: { template, index } } }
          : { instance: { tool: { template, index } } };
      }
      if (registered.owner === "template") {
        throw new RoleNameError("no_instance");
      }
      return {
        instance: {
          dependency: {
            template,
            owner: { agent: { template: registered.owner.agent.template, index: registered.owner.agent.index } },
          },
        },
      };
    case "template":
      return { template: { kind: registered.kind, template } };
    case "image":
      return { image: { digest: registered.image.digest } };
  }
}

/** Which way `roleName` has no name. */
export type RoleNameErrorKind = "role" | "no_instance";

/**
 * Why `roleName` has no name: `role`, the role is no role — see
 * `roleError`, the `RoleError` its `role` and its cause; or
 * `no_instance`, the `instance` scope of a dependency tool whose owner
 * is `template`, which runs for no one agent and has no `instance`.
 */
export class RoleNameError extends Error {
  /** Which. */
  readonly kind: RoleNameErrorKind;
  /** Why the role is no role, for `role`. */
  readonly role: RoleError | undefined;

  constructor(kind: RoleNameErrorKind, role?: RoleError) {
    super(
      role !== undefined ? role.message : "a dependency tool whose owner is `template` has no `instance` scope",
      role === undefined ? undefined : { cause: role },
    );
    this.name = "RoleNameError";
    this.kind = kind;
    this.role = role;
  }
}

/**
 * Which of its three compartments a container's connection reaches:
 * the listener the driver dials (`scopePort`). Snake case in JSON:
 * `"instance"`, `"template"`, `"image"`. The rules, which are the
 * caller's to keep:
 *
 * 1. **`instance` is the container's own.** An agent's, a standalone
 *    tool's, or a dependency tool's for the one agent it runs for.
 *    Nothing else reaches it.
 * 2. **`template` is every container's made from the same template.**
 *    An agent template's, a tool template's, or a dependency
 *    template's across every agent that declares it.
 * 3. **`image` is every container's of the same image**, by digest.
 * 4. **A dependency tool whose image's `scope` is `template` has no
 *    `instance`.** It runs for no one agent, and a connection that
 *    names `instance` is refused, as a database that does not exist
 *    is.
 * 5. **No other name is a scope.** A connection that names anything
 *    else is refused the same way.
 *
 * One connection reaches one of them; a program may hold any number of
 * connections to each.
 */
export const Scope = z.enum(["instance", "template", "image"]);
export type Scope = z.infer<typeof Scope>;

/** The scope's name: `instance`, `template` or `image`. */
export function scopeName(scope: Scope): string {
  return scope;
}

/** The port of the scope's listener on the container's loopback: `POSTGRES_INSTANCE_PORT`, `POSTGRES_TEMPLATE_PORT` or `POSTGRES_IMAGE_PORT`. */
export function scopePort(scope: Scope): number {
  switch (scope) {
    case "instance":
      return POSTGRES_INSTANCE_PORT;
    case "template":
      return POSTGRES_TEMPLATE_PORT;
    case "image":
      return POSTGRES_IMAGE_PORT;
  }
}

/** The scope a name is, or `undefined` for a name that is none of the three: rule 5. */
export function scopeNamed(name: string): Scope | undefined {
  const parsed = Scope.safeParse(name);
  return parsed.success ? parsed.data : undefined;
}

/** Where a driver dials: a host and a port. */
export interface Address {
  /** The loopback, `127.0.0.1`. */
  readonly host: string;
  /** The scope's port: see `scopePort`. */
  readonly port: number;
}

/**
 * Where to point the driver for one of the container's scopes: the
 * proxy's pgwire listener for it on the container's loopback.
 *
 * Every connection the driver opens here is one session with that
 * scope's compartment — the port is what chooses it, see `Scope`; the
 * proxy reads no byte of the connection — opened as the driver asks
 * and held until either side hangs up; a pool is the ordinary case.
 * The proxy passes everything through unread, TLS negotiation
 * included. A session that ended is a hang-up the driver already knows
 * how to report, and the proxy retries nothing: a socket cannot be
 * resumed, and a pool reconnects on its own.
 */
export function postgresAddress(scope: Scope): Address {
  return { host: "127.0.0.1", port: scopePort(scope) };
}

/**
 * The whole URL of one of the container's scopes as its owner, for a
 * driver that takes one:
 * `postgres://admin@127.0.0.1:81?sslmode=disable`. See `postgresUrlAs`.
 */
export function postgresUrl(scope: Scope): string {
  return postgresUrlAs(scope, POSTGRES_USER);
}

/**
 * The whole URL of one of the container's scopes as a role:
 * `postgres://reader@127.0.0.1:82?sslmode=disable`.
 *
 * The user is the role — `POSTGRES_USER` for the owner, or a name
 * `roleError` passes — with no password: a container has no credential
 * of its own to offer. The port is the `Scope`'s (`scopePort`), which
 * is what chooses it, and there is no path: the port names the scope,
 * and a driver that wants a database name sends one that nothing
 * reads. TLS is off, because the proxy is loopback and the conduit
 * beyond it is the provider's to secure; a driver that negotiated TLS
 * here would be negotiating with whatever the caller routed the bytes
 * to.
 */
export function postgresUrlAs(scope: Scope, role: string): string {
  return `postgres://${role}@127.0.0.1:${scopePort(scope)}?sslmode=disable`;
}
