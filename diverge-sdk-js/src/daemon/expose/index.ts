// Exposing a tool's frontend or API to the public.
//
// A tool template names what of a tool made from it is to be reached
// at a public URL, as a list of `Expose`. An exposure lasts as long as
// its tool is there to expose, its container running or not: while an
// agent has the tool, declared or listed, or a connect is open on it;
// another daemon's tool exposes nothing here. The daemon keeps each one open on a
// provider that offers `expose`, and answers every request by sending
// it to the tool's door, as a frontend request or an API request of
// its own clients. What each came to is an `Exposure`, which a get
// and a list of the tool answer.

export * from "./door.js";
export * from "./expose.js";
export * from "./exposure.js";
