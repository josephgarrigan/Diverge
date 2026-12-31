// MCP as this SDK carries it: the five exchanges an MCP server is
// once the transport is off it — list tools, list resources, call a
// tool, read a resource, and the notifications it sends on its own
// account — each a request and an answering frame, a tag byte the
// whole of the distinction between them, shared by every scope that
// carries them in either direction; the server's error, whole; and
// the attestation every request a container makes carries in its
// `_meta`, and what a tool answers carries in its own — the result of
// a call and of a read, each tool and each resource of a list, each
// notification — under one key. A sixth exchange, `close_session`,
// is not MCP's: it ends a caller's
// session in a tool container, and `session` is which session an
// exchange toward a tool container belongs to. A caller merges its
// tools' servers into one list, the names of each tool's tools under
// the name its own server gives itself: see `prefix`. The
// MCP shapes themselves — content blocks, tool results, params —
// are the Model Context Protocol's own, from
// `@modelcontextprotocol/core`, used where the Rust uses rmcp. Every
// frame here fails to decode the three ways every frame does, as a
// `DecodeError`.

export * as attestation from "./attestation/index.js";
export * as call_tool from "./call_tool/index.js";
export * as close_session from "./close_session/index.js";
export * as list_resources from "./list_resources/index.js";
export * as list_tools from "./list_tools/index.js";
export * as notifications from "./notifications/index.js";
export * as prefix from "./prefix.js";
export * as read_resource from "./read_resource/index.js";
export * as session from "./session.js";
export * from "./error_data.js";
export * from "./meta.js";
export * from "./too_large.js";
