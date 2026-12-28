// Performing the civilization's read scope: opening it, and — where it is
// held — the provider scope's own handle, since the channels are the
// same. Its own files are flattened into it.

export * from "./execute.js";
import type * as source from "../../../../../../provider/endpoints/images/read/client/execute/execute_handle.js";
export type BlobStream = source.BlobStream;
export type End = source.End;
export { ExecuteHandle } from "../../../../../../provider/endpoints/images/read/client/execute/execute_handle.js";
