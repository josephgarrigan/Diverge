// The caller half of a container scope: reading the channels this
// side opens on one, answering the ones the provider opens, and the
// main stream's one reader. A unary channel is one answer then the
// finish; a channel stream is answers to the finish. Both are the
// provider protocol's, and the civilization's connects borrow them, since
// their channels are the same channels.

export * as answered from "./answered/index.js";
export * as streams from "./streams/index.js";

export * from "./answered.js";
export * from "./ask.js";
export * from "./encoders.js";
export * from "./error.js";
export * from "./scoped.js";
export * from "./streams/index.js";
export * from "./unary.js";
export * from "./writes.js";
