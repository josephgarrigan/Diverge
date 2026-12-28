// The two lines that cross the stdio of `diverge-postgres`: the ready
// line out, the shutdown line in.
//
// `diverge-postgres` is the Postgres a civilization runs beside itself in
// its local mode, and the civilization is what starts it. The two speak
// through the supervisor's own stdio, one JSON object per line each
// way, and these are the objects. `Ready` goes out on the
// supervisor's stdout exactly once, when the postmaster accepts:
// `{"type":"ready","url":"postgresql://postgres:…@127.0.0.1:…"}`.
// Nothing else is ever written to that stdout. `Command` comes in on
// its stdin, one per line: `{"type":"shutdown"}` is the one there is,
// and it stops the postmaster cleanly and ends the supervisor. A line
// that is not a command is ignored, and so is the end of stdin.

export * from "./command.js";
export * from "./ready.js";
