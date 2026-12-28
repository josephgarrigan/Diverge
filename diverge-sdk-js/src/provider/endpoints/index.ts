// What a client can ask a provider for.
//
// Each of these is one or more SCOPES — a request that opens one,
// whatever channels either side needs inside it, and the answer that
// comes back on channel `0`. Every request names itself with one byte
// at the front of its payload; the whole allocation is the table of
// `ClientRequest` (`client_request.ts`), the only place the values
// meet:
//
// | tag | request |
// |-----|---------|
// | `0`–`1` | `containers`: the agents' run, the tools' run |
// | `2`–`13` | unused |
// | `14` | `images`: list |
// | `15`–`16` | unused |
// | `17`–`21` | `images`: push, merge, publish, delete, read |
// | `22` | `info` |
// | `23` | `capacity` |
// | `24` | `generation` |
// | `25`–`29` | unused |
// | `30`–`31` | `expose`: url, run |
//
// Thirteen, grouped by endpoint and ordered within it. Nothing derives
// meaning from adjacency, and the grouping is for whoever reads the
// table. The rules of a value:
//
// 1. A value is a request's for good. No request's value changes,
//    whatever is added or removed around it.
// 2. A request removed leaves its value unused. The value is not
//    handed to the request after it, and a payload that leads with it
//    is no request: see `ClientRequest`'s `invalid`.
// 3. A request added takes an unused value, the lowest there is,
//    before one past the last.
//
// # One open at a time
//
// One scope is held at most once per connection: the whole-connection
// view `images.list`. The rules:
//
// 1. One at a time. On one connection, at most one scope of it is open at a
//    time.
// 2. Refused, not queued. A request opening a second while the first
//    is open is answered with exactly one response, the endpoint's
//    `already_open`, and the finish follows it. Nothing else is done
//    for it: nothing is listed.
// 3. Open until its finish. A scope counts as open from the server
//    reading its request until the server sends its finish.
// 4. Free before the finish. The server lets the scope go before it
//    sends the finish, so a client that reads the finish and opens
//    another at once is never refused.
// 5. Per connection. One connection's is independent of every other
//    connection's.
//
// An `expose.run` is no such scope: one connection holds any number of
// them open at once, each exposing a path of its own.

export * from "./client_request.js";

export * as capacity from "./capacity/index.js";
export * as containers from "./containers/index.js";
export * as expose from "./expose/index.js";
export * as generation from "./generation/index.js";
export * as images from "./images/index.js";
export * as info from "./info/index.js";
