// Requests: a question one party puts to others, and the one answer
// it gets. `create` makes one of accounts, agents and tools, each by
// itself or by a tag, or of all the caller may ask; each of them finds
// it in its `list`, once or watched, and any of them may answer it by
// `respond`, from any connection; the first answer the civilization takes is
// the request's, and it is removed from every list. A request lives
// with its creator's scope and is kept no longer. Its creator says
// whether it takes an answer (`respondable`): one that takes none is
// listed as any other, answered by nobody, and ended only by its
// creator taking it back.

export * from "./id.js";
export * as create from "./create/index.js";
export * as list from "./list/index.js";
export * as respond from "./respond/index.js";
