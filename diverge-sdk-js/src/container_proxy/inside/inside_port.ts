// The port the proxy listens for the program on, and its addresses.

/**
 * The port the proxy listens for the program on, inside the container:
 * its HTTP surface — the civilization, the MCP server — on the loopback,
 * never published. The proxy binds it; this package dials it; one copy
 * of the number.
 */
export const INSIDE_PORT = 80;

/** The proxy's address for one of its paths, on the container's loopback, at `INSIDE_PORT`. Internal: the one place the address is spelled. */
export function url(path: string, scheme: "http" | "ws" = "http"): string {
  return `${scheme}://127.0.0.1:${INSIDE_PORT}${path}`;
}
