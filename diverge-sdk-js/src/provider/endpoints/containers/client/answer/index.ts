// Answering one ask the provider made on a run scope, through the
// caller's answerers. Not part of the package's surface: the families'
// `execute`s and `images.push` use it.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { Answerers } from "../../../../client/answerers.js";
import type { OciStore } from "../../../../client/oci_store.js";
import type { Image } from "../../../../../shared/containers/request/image.js";
import type { Ask } from "../ask.js";
import type { Encoders } from "../encoders.js";
import type { Writes } from "../writes.js";
import * as civilization from "./civilization.js";
import * as mcp from "./mcp.js";
import * as oci from "./oci.js";
import * as postgres from "./postgres.js";
import { registration } from "./registration.js";
import { finish } from "./send.js";
import { write } from "./write.js";

/** One ask's answer, as its own task: an answer that stops before its finish is finished, with nothing more. */
export async function answer(
  handle: Handle,
  scope: number,
  channel: number,
  ask: Ask,
  image: Image,
  writes: Writes,
  answerers: Answerers,
  encoders: Encoders,
): Promise<void> {
  try {
    await dispatch(handle, scope, channel, ask, image, writes, answerers, encoders);
  } catch {
    await finish(handle, scope, channel).catch(() => undefined);
  }
}

function dispatch(handle: Handle, scope: number, channel: number, ask: Ask, image: Image, writes: Writes, answerers: Answerers, encoders: Encoders): Promise<void> {
  switch (ask.kind) {
    case "oci_manifest":
      return oci.manifest(handle, scope, channel, image, ask.digest, answerers.oci);
    case "oci_blob":
      return oci.blob(handle, scope, channel, image, ask.digest, answerers.oci);
    case "oci_has":
      return oci.has(handle, scope, channel, ask.image, answerers.oci);
    case "oci_prove":
      return oci.prove(handle, scope, channel, image, ask.request, answerers.oci);
    case "registration":
      return registration(handle, scope, channel, ask.id, ask.dependencies, ask.permissions, answerers.registrar);
    case "write":
      return write(handle, scope, channel, ask.write_id, writes, encoders);
    case "postgres":
      return postgres.answer(handle, scope, channel, ask.connect, answerers.postgres, encoders);
    case "civilization":
      return civilization.answer(handle, scope, channel, ask.connection_id, answerers.civilization, encoders);
    case "mcp_list_tools":
      return mcp.listTools(handle, scope, channel, ask.params, answerers.mcp);
    case "mcp_list_resources":
      return mcp.listResources(handle, scope, channel, ask.params, answerers.mcp);
    case "mcp_call_tool":
      return mcp.callTool(handle, scope, channel, ask.params, answerers.mcp);
    case "mcp_read_resource":
      return mcp.readResource(handle, scope, channel, ask.params, answerers.mcp);
    case "mcp_notifications":
      return mcp.notifications(handle, scope, channel, answerers.mcp);
  }
}

/** An ask on a scope that serves the image alone — a push's: the four OCI asks answered, anything else the empty finish. */
export async function answerOci(handle: Handle, scope: number, channel: number, ask: Ask, image: Image, store: OciStore): Promise<void> {
  try {
    switch (ask.kind) {
      case "oci_manifest":
        return await oci.manifest(handle, scope, channel, image, ask.digest, store);
      case "oci_blob":
        return await oci.blob(handle, scope, channel, image, ask.digest, store);
      case "oci_has":
        return await oci.has(handle, scope, channel, ask.image, store);
      case "oci_prove":
        return await oci.prove(handle, scope, channel, image, ask.request, store);
      default:
        return await finish(handle, scope, channel);
    }
  } catch {
    await finish(handle, scope, channel).catch(() => undefined);
  }
}
