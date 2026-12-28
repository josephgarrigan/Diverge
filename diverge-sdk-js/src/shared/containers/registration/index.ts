// Registering a container with its caller: what its program declared
// at registration, asked of the caller.
//
// A container's program answers its registration with the tools it
// depends on — an agent's alone — and the permissions it holds over
// the civilization. When either is non-empty the provider opens one channel
// on the run scope with `request.Request`, both verbatim with the
// run's id, and the caller answers with one `response.Frame`: deployed,
// or an error in its own words; only then does the provider send the
// id. The run ends on anything but a deploy.

export * as request from "./request/index.js";
export * as response from "./response/index.js";
