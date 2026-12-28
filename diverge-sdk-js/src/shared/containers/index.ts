// What the container scopes are made of, as far as the civilization's exchanges
// reach it: the image a container runs, the dependencies an agent's program
// declares, and a piece of a file being written in, the OCI asks over one image
// — a manifest, a blob, the proof — that the civilization's read scope carries,
// and the rest of the container vocabulary: what a caller asks a container — a
// read, a write, a transfer, an exec, a terminal, its usage — and what a
// container asks its caller back — a postgres or a civilization connection, its
// registration — as the provider and proxy wires carry them.

export * as request from "./request/index.js";
export * as response from "./response/index.js";
export * as civilization from "./civilization/index.js";
export * as enqueue from "./enqueue/index.js";
export * as filetree from "./filetree/index.js";
export * as postgres from "./postgres/index.js";
export * as read from "./read/index.js";
export * as registration from "./registration/index.js";
export * as transfer from "./transfer/index.js";
export * as upload from "./upload/index.js";
export * as usage from "./usage/index.js";
export * as write_path from "./write_path/index.js";
export * as dependencies from "./dependencies/index.js";
export * as info from "./info/index.js";
export * as icon from "./icon/index.js";
export * as write_bytes from "./write_bytes/index.js";
export * as exec from "./exec/index.js";
export * as terminal from "./terminal/index.js";
export * as frontend from "./frontend/index.js";
export * as api from "./api/index.js";
export * as oci from "./oci/index.js";
export * as structured_decisions from "./structured_decisions/index.js";
