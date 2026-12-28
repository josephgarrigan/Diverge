// Renaming an agent: giving it a name, or leaving it with none.
//
// One request, one answer. A client names an agent of its own and the
// name it is to have; the civilization answers that it has it, that no
// agent is the one named, that another agent has the name, or that it
// failed, and the scope finishes. The rules:
//
// 1. **Whatever the agent is doing.** Its container may be down, up,
//    or in the middle of a loop, and nothing of it is interrupted.
// 2. **At once.** Whatever the agent sends, says or makes from the
//    answer on is stamped with the name it has now, and so is
//    whatever a tool of its own does: see
//    `shared.mcp.attestation`. What was
//    logged, sent or made before keeps the name it was made with.
// 3. **The name alone changes.** The agent is the one its template and
//    its index name, for its life: its container, its log, its tools
//    and its compartments are its own as before.
// 4. **The old name is free.** A request that writes it from then on
//    names no agent, or whichever agent was given it since.
//
// Split by who SENDS, as everywhere else. A client asks — so the
// question is in `client` — and the civilization answers, so the answer
// is in `server`. Neither side holds both halves of the exchange.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
