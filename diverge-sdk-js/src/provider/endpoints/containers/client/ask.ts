// One ask a run scope's provider makes, owned.

import type { Connect } from "../../../../shared/containers/postgres/request/connect.js";
import type { Image } from "../../../../shared/containers/request/image.js";
import type * as prove from "../../../../shared/containers/oci/prove/request/request.js";
import type { Template } from "../../../../shared/containers/dependencies/template.js";
import type { Grant } from "../../../../shared/permission/grant.js";
import type * as call_tool from "../../../../shared/mcp/call_tool/request/request.js";
import type * as list_resources from "../../../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../../../shared/mcp/list_tools/request/request.js";
import type * as read_resource from "../../../../shared/mcp/read_resource/request/request.js";
import type * as registration from "../../../../shared/containers/registration/request/request.js";

/**
 * A server-opened channel request on a run scope, read into the one
 * form both families answer.
 *
 * The two families' `server.channel_request.Frame`s carry the same
 * asks with the same payloads, each family less what its container
 * never asks — the agents family has the five MCP exchanges outward,
 * which a tool container never makes; both have the civilization
 * connection, and both the registration, a tool's with no
 * dependencies in it. This is the one form both convert into (`of`),
 * so the answer to each is written once. Which family it came from
 * does not matter to the answer: the caller's stores, servers and
 * dialer are the same behind either.
 */
export type Ask =
  /** A manifest of the scope's image, by digest. */
  | { readonly kind: "oci_manifest"; readonly digest: string }
  /** A blob of the scope's image, by digest. */
  | { readonly kind: "oci_blob"; readonly digest: string }
  /** Whether the caller holds an image: the image the ask names. */
  | { readonly kind: "oci_has"; readonly image: Image }
  /** The proof that the caller holds the scope's image: the platform manifest's digest when its digest names an index, and the nonce. */
  | { readonly kind: "oci_prove"; readonly request: prove.Request }
  /** The container's registration: the run's id, told before the id response; the tool templates declared, in the order declared, empty for a tool container; the grants the program holds over the caller. */
  | { readonly kind: "registration"; readonly id: string; readonly dependencies: readonly Template[]; readonly permissions: readonly Grant[] }
  /** The content of a write this caller started, by its id. */
  | { readonly kind: "write"; readonly write_id: number }
  /** A database connection the container opened: the id the provider minted, and the scope the container's driver dialled. */
  | { readonly kind: "postgres"; readonly connect: Connect }
  /** A civilization connection the container's program opened, by the id the provider minted. */
  | { readonly kind: "civilization"; readonly connection_id: number }
  /** `tools/list`. */
  | { readonly kind: "mcp_list_tools"; readonly params: list_tools.Request }
  /** `resources/list`. */
  | { readonly kind: "mcp_list_resources"; readonly params: list_resources.Request }
  /** `tools/call`. */
  | { readonly kind: "mcp_call_tool"; readonly params: call_tool.Request }
  /** `resources/read`. */
  | { readonly kind: "mcp_read_resource"; readonly params: read_resource.Request }
  /** The servers' notifications, for as long as the channel lives. */
  | { readonly kind: "mcp_notifications" };

/**
 * Every server-opened channel request a run scope carries, as either
 * family's `server.channel_request.Frame` states it: the agents
 * family's whole, of which the tools family's is a part.
 */
type Asked =
  | { readonly oci_manifest: { readonly digest: string } }
  | { readonly oci_blob: { readonly digest: string } }
  | { readonly oci_has: Image }
  | { readonly registration: registration.Request }
  | { readonly write: { readonly write_id: number } }
  | { readonly postgres: Connect }
  | { readonly mcp_list_tools: list_tools.Request }
  | { readonly mcp_list_resources: list_resources.Request }
  | { readonly mcp_call_tool: call_tool.Request }
  | { readonly mcp_read_resource: read_resource.Request }
  | { readonly mcp_notifications: null }
  | { readonly oci_prove: prove.Request }
  | { readonly civilization: { readonly connection_id: number } };

/** Either family's server-opened ask, read into the one owned form. */
export function of(frame: Asked): Ask {
  if ("oci_manifest" in frame) return { kind: "oci_manifest", digest: frame.oci_manifest.digest };
  if ("oci_blob" in frame) return { kind: "oci_blob", digest: frame.oci_blob.digest };
  if ("oci_has" in frame) return { kind: "oci_has", image: frame.oci_has };
  if ("oci_prove" in frame) return { kind: "oci_prove", request: frame.oci_prove };
  if ("registration" in frame) {
    return {
      kind: "registration",
      id: frame.registration.id,
      dependencies: frame.registration.dependencies ?? [],
      permissions: frame.registration.permissions ?? [],
    };
  }
  if ("write" in frame) return { kind: "write", write_id: frame.write.write_id };
  if ("postgres" in frame) return { kind: "postgres", connect: frame.postgres };
  if ("civilization" in frame) return { kind: "civilization", connection_id: frame.civilization.connection_id };
  if ("mcp_list_tools" in frame) return { kind: "mcp_list_tools", params: frame.mcp_list_tools };
  if ("mcp_list_resources" in frame) return { kind: "mcp_list_resources", params: frame.mcp_list_resources };
  if ("mcp_call_tool" in frame) return { kind: "mcp_call_tool", params: frame.mcp_call_tool };
  if ("mcp_read_resource" in frame) return { kind: "mcp_read_resource", params: frame.mcp_read_resource };
  return { kind: "mcp_notifications" };
}
