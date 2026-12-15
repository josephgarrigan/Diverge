// What is done to tools that exist.

import { z } from "zod";

/**
 * The actions over tools that exist, which a grant reaches as far as
 * its `within` says: each tool is judged on its own, by the tools
 * list filter.
 * Snake case on the wire: `"get"`, `"list"`, `"arguments"`, `"download"`, `"upload"`, `"transfer"`, `"filetree"`, `"exec"`, `"frontend"`, `"api"`, `"connect"`, `"logs"`, `"request"`, `"usage"`.
 *
 * - `get`: Get one, as `tools.get` does.
 * - `list`: List them, as `tools.list` does; the list sends what the grant reaches.
 * - `arguments`: See the arguments of one's template: have a `get` or a `list` whose request says `"arguments": true` answered with them. It is held beside `get` or `list` and never in place of either: alone it answers nothing.
 * - `download`: Send the client files out of one, running, as `tools.download` does.
 * - `upload`: Put files into one, running, as `tools.upload` does, and as a transfer landing in one does.
 * - `transfer`: Copy files out of one, running, as `tools.transfer` does; where they land is judged by its own grant.
 * - `filetree`: Watch one's container whole, as `tools.filetree` does.
 * - `exec`: Run a command in one's container — any program it holds, as the container's own user — as `tools.exec` does.
 * - `frontend`: Send HTTP requests to the frontend its program serves, as `tools.frontend` does.
 * - `api`: Send HTTP requests to the API its program serves, as `tools.api` does.
 * - `connect`: Be served one over MCP, as `tools.connect` does.
 * - `logs`: Read one's log, running or not, as `logs` does.
 * - `request`: Make a request of them, as `requests.create` does: a request is made of a tool it addresses — by itself, by a tag, or as one of all — only where the grant reaches it.
 * - `usage`: Ask how much memory one's container is using, and how much of its own disk, as `tools.memory_usage` and `tools.disk_usage` do. One action allows both.
 */
export const Over = z.enum(["get", "list", "arguments", "download", "upload", "transfer", "filetree", "exec", "frontend", "api", "connect", "logs", "request", "usage"]);
export type Over = z.infer<typeof Over>;
