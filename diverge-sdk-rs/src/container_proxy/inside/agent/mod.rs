//! The agent container's own server: what the proxy dials.
//!
//! An agent container's program is an HTTP server on the container's
//! loopback, at [`port()`](crate::container_proxy::inside::port), and the proxy beside it is
//! its only caller. This module is that server's contract — the
//! loop's two calls, their bodies, their answers — stated once,
//! for the program that answers them and the proxy that makes them,
//! beside the call every container answers:
//! [`register`](crate::container_proxy::inside::register).
//! What the arguments may be is not among them: that is the image's
//! `/.diverge/DIVERGE.md`, which the proxy reads from the container and the program
//! is never asked for.
//!
//! | the proxy calls | with | the program answers |
//! |-----------------|------|---------------------|
//! | `POST /register` | the [`register::request::Request`](crate::container_proxy::inside::register::request::Request) JSON | `2xx` with the [`register::response::Response`](crate::container_proxy::inside::register::response::Response) JSON, the dependencies the program declares and the permissions it holds, the arguments, the template id and the image held for the container's life; or a non-`2xx` |
//! | `POST /run` | the [`run::request::Request`] JSON: chat messages, one structured decision, or nothing — a run the program asked for itself by [`autonomous`](crate::container_proxy::inside::Client::autonomous) — by its `type` | `2xx` as `text/event-stream`, every `data:` one `AgenticLoopChunk` JSON — the messages' user parts first, or the decision as one chunk — the stream's end the run ended; or a non-`2xx` |
//! | `POST /enqueue` | the [`enqueue::request::Request`] JSON, by its `type`: chat messages, the proxy's chat joined, for a chat run or the program's own; or one structured decision, for a run a decision started | `204` once the program has the item — at once, or held until it can take it; `409` `{"kind":"closed"}` once the run's last look has closed it; or another `4xx`, content the program will not take, checked before accepting |
//!
//! # Registration comes first, and once
//!
//! The arguments are fixed for the container's life, and so are the
//! dependencies and the permissions the program answers with. The proxy registers them
//! exactly once, before the
//! first loop; the program refuses a `/run` before that
//! (`{"kind":"unregistered"}`) and refuses any second `/register`,
//! whatever it carries (`{"kind":"registered"}`, `409`). Every loop runs as the agent the program made of the
//! arguments, on its own prompt, each resuming the conversation the
//! last one left.
//!
//! # The stream never carries an error
//!
//! `/run` answers one of two things: a non-`2xx`, when there is no
//! loop to report on — arguments the image will not take, a key it
//! does not have, a history it cannot open, a run already in
//! progress — or a `2xx` stream of chunks. The stream is chunks and
//! only chunks; a loop that fails after it has said something says
//! so as a fatal notification chunk, part of the output, and then
//! ends. So the first item decides: anything that fails before it is
//! the status, anything after it is a chunk.
//!
//! And the first item is the messages' user parts, said the moment
//! the program has taken them — handed to the harness, the turn on
//! its way — and never after the turn's work: `/run` answers once the
//! messages are taken, because its `2xx` is what the proxy reports as
//! their `delivered`. A turn one that fails after it — a model that
//! will not answer, a script that raises — is a failure after the
//! stream started, a fatal notification chunk like any later turn's.
//!
//! # Delivered means handed to the program
//!
//! The proxy holds everything the provider enqueues until the program
//! has it, and the program keeps a plain queue of what it accepted,
//! which nothing withdraws: the rules, in order.
//!
//! 1. The proxy sends the head of its queue, in order: the chat
//!    batches there joined — the batches as they reached it, each
//!    batch's messages as the batch carried them — or the one
//!    structured decision there. `POST /run` when no run is open;
//!    `POST /enqueue` while one is, and of its own kind — chat to a
//!    chat run or the program's own, a decision to a run a decision
//!    started — one `/enqueue` at a time, so the order holds. What
//!    the head is not the open run's kind waits for that run to end.
//!    Chat messages are one user turn, each message's user parts
//!    under its own key, so the log credits every sender.
//! 2. `204` is the item accepted: on the program's queue, taken at
//!    its next seam, and every message of it `delivered` on the
//!    provider's wire — as is a `2xx` from the `/run` that carried
//!    it. A program answers at once, or holds the `/enqueue` until it
//!    can take the item — one that answers a decision at a time, its
//!    next decision — and the proxy sends nothing more meanwhile.
//! 3. The program takes all the chat queued at each seam as ONE user
//!    turn — however many `/enqueue`s brought it — each message's
//!    user parts under its own key. It takes each decision as its
//!    own, echoed and answered under its key, several at once where
//!    it can.
//! 4. The run's last look takes what is queued or, finding nothing,
//!    closes the run in the same breath; an `/enqueue` after it is
//!    `409` `{"kind":"closed"}`, the one `409` it answers, and the
//!    item goes back to the front of the proxy's queue to start the
//!    next run — so nothing the provider enqueued is lost to a run
//!    ending. A `5xx` or no answer does the same, and so does the
//!    run's stream ending with an `/enqueue` unanswered: the proxy lets
//!    the call go, and reads no answer sent after.
//! 5. Another `4xx` is the item refused: content the program will
//!    not take, checked before it accepts anything, and every
//!    message's fate is the error, in the program's words.

pub mod enqueue;
pub mod run;
