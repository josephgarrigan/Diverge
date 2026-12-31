//! The tool container's own server: what the proxy dials.
//!
//! A tool container's program is an HTTP server on the container's
//! loopback, at [`port()`](crate::container_proxy::inside::port), and the proxy beside it is
//! its only caller. This module is that server's contract — the
//! call every container answers, the MCP server beside it, and the
//! question an authorizer answers —
//! stated once, for the program that answers them and the proxy that
//! makes them. What the arguments may be is not among them: that is
//! the image's `/.diverge/DIVERGE.md`, which the proxy reads from the container and
//! the program is never asked for.
//!
//! | the proxy calls | with | the program answers |
//! |-----------------|------|---------------------|
//! | `POST /register` | the [`register::request::Request`](crate::container_proxy::inside::register::request::Request) JSON | `2xx`, its body not read, the arguments, the template id and the image held for the container's life; or a non-`2xx` |
//! | `/mcp` | MCP over Streamable HTTP | the server itself: every exchange the caller opens on the provider, made by the proxy |
//! | `POST /authorizer` | the [`authorizer::request::Request`](crate::shared::containers::authorizer::request::Request) JSON | `2xx` with the [`authorizer::response::Answer`](crate::shared::containers::authorizer::response::Answer) JSON. Called only of a program whose image's document says `authorizer` |
//!
//! # Registration comes first, and once
//!
//! The arguments are fixed for the container's life. The proxy registers
//! them exactly once, before it dials the MCP server; the program
//! refuses any second `/register`, whatever it carries
//! (`{"kind":"registered"}`, `409`). What the program makes
//! of the arguments — which tools it serves, against what — is its
//! own.
//!
//! # The MCP server is the program's
//!
//! The proxy holds one MCP session to it per caller, each dialled on
//! that caller's first exchange — see
//! [`session`](crate::shared::mcp::session) — and every notification
//! the server sends on a session reaches that caller. Nothing of the
//! server's is otherwise kept, and the
//! provider's caller speaks to it in MCP's own vocabulary.
//!
//! # The server names itself
//!
//! Once the registration is answered the proxy asks the server who it
//! is: one `server/discover` on the protocol version `2026-07-28`, or
//! else — the server answers none, or its answer carries no name — one
//! `initialize` on `2025-11-25`, neither carrying a caller. The
//! answer's `serverInfo.name` is told on the begin's answer, and each
//! session opened to ask is closed. It is the name the tool's MCP
//! tools are merged under in an agent's list — see
//! [`prefix`](crate::shared::mcp::prefix). A program serves MCP by the
//! time it answers its registration, and its server names itself: an
//! answer with no name, or with a name the fold leaves nothing of, is
//! the begin's error, and the container has not begun.
