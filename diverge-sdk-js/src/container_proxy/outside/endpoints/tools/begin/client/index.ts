// The client side of a tool container begin: what the server sends.
//
// `request` opens the scope. `channel_request` reaches into the
// container once it has begun. `channel_response` answers the
// channels the proxy opens. `execute`, flattened here, performs the
// exchange rather than describing it: hand it the `Handle` to the
// proxy, and get back the scope's handle, the asks the proxy opens,
// the container's activity and the name its MCP server gives itself.

export * as channel_request from "./channel_request/index.js";
export * as channel_response from "./channel_response/index.js";
export * as request from "./request/index.js";
export * from "./execute/index.js";
