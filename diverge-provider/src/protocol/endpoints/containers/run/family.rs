//! What a container scope supplies to the shared machinery.
//!
//! The two scopes' frames are byte-identical and distinct types,
//! and their containers begin differently, so the machinery is
//! generic over a [`Family`] — a scope's frames — and over [`Runs`] —
//! how its container begins — and each scope's `handle` names its own.

use std::future::Future;
use std::sync::Arc;

use bytes::Bytes;
use serde_json::Value;

use super::begin::Begun;
use super::own::Own;
use super::run::Run;
use diverge_sdk::wire::client::handle::Handle;
use diverge_sdk::container_proxy::outside::client::Ask;
use diverge_sdk::wire::decode::Decode;
use diverge_sdk::wire::encode::Encode;
use diverge_sdk::shared::containers::response::Id;
use diverge_sdk::shared::containers::dependencies::Template;
use diverge_sdk::shared::containers::request::{Image, Which};
use diverge_sdk::shared::permission::Grant;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::error::Error;
use diverge_sdk::shared::filetree;

/// What every container scope supplies: its frames.
///
/// Each method encodes one frame of this family's own types, or
/// decodes one, so the machinery can speak them without knowing which
/// scope it serves. Every encoder answers [`None`] when the frame
/// would not encode, which the machinery treats as an answer it
/// cannot give.
pub(crate) trait Family: Send + Sync + 'static {
    /// The caller's channel request frame.
    type Request: for<'a> Decode<'a> + Send;
    /// The family's own exchanges, past the shared seven.
    type Exchange: Send + 'static;

    /// Which channel the caller opened.
    fn classify(request: Self::Request) -> Opened<Self::Exchange>;
    /// Serve one of the family's own exchanges, to the end.
    fn serve(run: Arc<Run>, channel: u32, exchange: Self::Exchange) -> impl Future<Output = ()> + Send + 'static;

    /// The scope's error, on channel `0`.
    fn error(error: &Error) -> Option<Vec<u8>>;
    /// The ask for a write's content, quoting the caller's write id.
    fn write_ask(write_id: u32) -> Option<Vec<u8>>;
    /// One piece of a write's content, or the caller's error.
    fn content(payload: &Bytes) -> Result<Bytes, Error>;

    /// One filetree frame, as this family's channel response.
    fn filetree(frame: filetree::response::Frame) -> Option<Vec<u8>>;
    /// A filetree channel's error.
    fn filetree_error(error: &Error) -> Option<Vec<u8>>;
    /// One piece of a read.
    fn read_body(bytes: &[u8]) -> Option<Vec<u8>>;
    /// A read channel's error.
    fn read_error(error: &Error) -> Option<Vec<u8>>;
    /// A write that landed.
    fn written() -> Option<Vec<u8>>;
    /// A write channel's error.
    fn write_error(error: &Error) -> Option<Vec<u8>>;
    /// A transfer that landed.
    fn transferred() -> Option<Vec<u8>>;
    /// A transfer channel's error.
    fn transfer_error(error: &Error) -> Option<Vec<u8>>;
}

/// What the two scopes that deploy supply besides: how their container
/// begins, and how the proxy's asks are put to the caller.
pub(crate) trait Runs: Family {
    /// The channel request frame this end opens on the caller: every
    /// [`Own`] as the family spells it.
    type Ask<'a>: Encode + From<Own<'a>>;

    /// Begin the container's proxy: the family's begin scope on the
    /// connection `proxy`, carrying the container's `arguments`,
    /// its `template`, the id of the template it is made from,
    /// `which`, the record of that template it is, and
    /// its `image`, the image of the run request, each verbatim. What
    /// comes back is the scope and what rides it, with what the
    /// container declared; an error is the run's, in the proxy's
    /// words where it refused.
    fn begin(proxy: &Handle, arguments: Value, template: String, which: Which, image: Image) -> impl Future<Output = Result<Begun, Error>> + Send;

    /// What the container declared, registered with the caller before
    /// the id goes out but with the id minted and told: the
    /// `dependencies` it declared, for the caller to deploy, and the
    /// `permissions` it holds, for the caller to
    /// hold it to — on the family's `registration` channel, one ask
    /// carrying both. `Ok(())` is the registration accepted, or a
    /// container that declared neither, for which nothing is asked;
    /// anything
    /// else is the run's error, in the caller's words where it
    /// refused.
    fn register(scope: &ScopeHandle, id: &str, dependencies: &[Template], permissions: &[Grant]) -> impl Future<Output = Result<(), Error>> + Send;

    /// The proxy's ask on the begin scope, as this family's frame to
    /// the caller — or [`None`] for one that is not carried as it
    /// came: a database connection or a civilization connection, which this
    /// end re-asks under an id of its own, see [`Own`]; and one the
    /// family's wire has no frame for, which a proxy of that family
    /// never opens.
    fn relayed<'a>(ask: &'a Ask) -> Option<Self::Ask<'a>>;

    /// The container's id, on channel `0`: with `name`, a tool
    /// container's MCP server's own, which a tool container's id
    /// carries and an agent container's has none of.
    fn id(id: &Id, name: Option<&str>) -> Option<Vec<u8>>;
    /// The run refused because the provider runs no containers, on
    /// channel `0`.
    fn unsupported() -> Option<Vec<u8>>;
    /// The run failed because the caller did not prove that it holds
    /// the image it supplied, on channel `0`.
    fn proof_failed() -> Option<Vec<u8>>;
}

/// What a caller opened, classified.
#[derive(Debug)]
pub(crate) enum Opened<E> {
    /// Cancel the run: stop the container, or leave it.
    Cancel,
    /// The container's tree, watched.
    Filetree,
    /// A civilization connection the proxy announced, by an id of this
    /// end's own.
    Civilization(u32),
    /// One file, read.
    Read(Vec<String>),
    /// One file, written.
    Write {
        /// The caller's id for the write, quoted on the content ask.
        write_id: u32,
        /// The destination.
        path: Vec<String>,
    },
    /// One file, copied into another container.
    Transfer {
        /// The file, in this run's container.
        path: Vec<String>,
        /// The other container, by its id.
        id: String,
        /// The destination, in that container.
        destination: Vec<String>,
    },
    /// The caller's half of a database connection, by the id this end
    /// minted.
    Postgres(u32),
    /// One command, run in the container, its output streamed.
    Exec(diverge_sdk::shared::containers::exec::request::Request),
    /// Start a terminal the provider holds.
    TerminalOpen(diverge_sdk::shared::containers::terminal::open::Open),
    /// Stream a held terminal's output.
    TerminalAttach(u32),
    /// Write to a held terminal's stdin.
    TerminalStdin(u32, Vec<u8>),
    /// Set a held terminal's size.
    TerminalResize(u32, diverge_sdk::shared::containers::terminal::open::Open),
    /// Kill a held terminal's shell.
    TerminalClose(u32),
    /// How much memory the container is using.
    MemoryUsage,
    /// How much of its own disk the container is using.
    DiskUsage,
    /// One HTTP request to the program's frontend. A tool container's
    /// alone: an agent container's scope has no such channel.
    Frontend(diverge_sdk::shared::containers::frontend::request::Request),
    /// One HTTP request to the program's API. A tool container's
    /// alone.
    Api(diverge_sdk::shared::containers::api::request::Request),
    /// The family's own.
    Exchange(E),
    /// A channel's cancel. The wire acts on one where it arrives and
    /// files none here, so this is one that named nothing the wire
    /// knew: its own channel is finished, and nothing else is done.
    ChannelCancel,
}
