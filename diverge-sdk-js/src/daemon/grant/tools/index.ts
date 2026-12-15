// Grants over tools.
//
// What a role may allow over tools, in two of the shapes `grant`
// states: `Over`, the actions over those that exist — defined once
// in `shared.permission` and re-exported — and `Permission`, one
// grant's worth of them, or of tagging. There is no making shape: a
// tool comes to be by an agent's having it, declared at its
// registration or listed on its record, and nothing on the wire
// makes one. A listing is judged by a grant over tool templates
// (`grant.tools_templates`).

export * from "./permission.js";
export { Over } from "../../../shared/permission/tools/index.js";
