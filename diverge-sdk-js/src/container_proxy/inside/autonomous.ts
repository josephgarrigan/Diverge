// A run the program asks for itself: `POST /autonomous`.
//
// An agent's runs are the proxy's to start: it posts the program's
// `/run` and relays the stream, whose start and end are the agent's
// `active` and `inactive`. A run is started on the messages the caller
// sends, on a structured decision — and, by this, on nothing: the
// program asks, and the proxy posts `/run` with `{"type":"autonomous"}`,
// a run the program works on its own. Who starts the stream, and so
// the agent's activity, is still the proxy; what this adds is that the
// program may ask for one.
//
// Not re-exported: the Rust's module adds a method to the client and
// nothing public, and `Client.autonomous` is that method here.

import { Error } from "./error.js";
import { url } from "./inside_port.js";

/** The path the proxy takes a request for a run of the program's own on. */
const AUTONOMOUS = "/autonomous";

/** What `Client.autonomous` does: see it. */
export async function autonomous(): Promise<void> {
  let response: Response;
  try {
    response = await fetch(url(AUTONOMOUS), { method: "POST" });
  } catch (cause) {
    throw new Error("autonomous", cause);
  }
  // The answer has no body worth reading; letting go of it frees the
  // connection, as dropping the Rust's response does.
  await response.body?.cancel().catch(() => undefined);
  if (!response.ok) {
    throw new Error("autonomous_refused", undefined, response.status);
  }
}
