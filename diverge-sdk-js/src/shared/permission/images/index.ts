// Over images: the civilization's Stores, by the tags of their providers.
//
// An image is no record of the civilization's. What the civilization holds is a
// Store on each provider that keeps one, and that is what a grant over images
// reaches: an object of the `Action`s held and how far they reach,
// `{"images":{"actions":["push","list"],"within":"any"}}`. Here a grant names
// nobody, so `within` is `"any"` or the shared tags test over the providers'
// records' tags, as for `providers`; the civilization's own grant may also name
// providers by identity: see `civilization.grant.images`.

export * from "./listed.js";
export * from "./action.js";
export * from "./permission.js";
