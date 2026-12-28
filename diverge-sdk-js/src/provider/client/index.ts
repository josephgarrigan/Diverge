// The caller half of the provider protocol: what a caller supplies.
//
// While a container runs, its provider opens channels into the
// caller for what lives with the caller, and a caller supplies one
// answerer per kind, assembled in an `Answerers`:
//
// | interface        | answers |
// |------------------|---------|
// | `OciStore`       | whether the caller holds an image, under what name, its manifests and blobs, and the proof that it holds it |
// | `Registrar`      | the container's registration: its dependencies run, the permissions it holds |
// | `PostgresDialer` | the container's database connections |
// | `Civilization`         | the frames of the container's civilization connection |
// | `McpServer`      | the container's tool calls outward |
//
// Each answers in the wire's own vocabulary — an absence is the empty
// finish, a refusal the frame that says so.

export * from "./answerers.js";
export * from "./civilization.js";
export * from "./mcp_server.js";
export * from "./oci_store.js";
export * from "./postgres_dialer.js";
export * from "./registrar.js";
