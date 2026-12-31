//! What a server's response frame carries for a message.

use serde::Serialize;
use std::fmt;

use crate::civilization::endpoints::logs::Entry;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::info::Lacking;
use crate::shared::error::Error;

/// A message's answer: its fate, or — watched — what the agent's log
/// took of it.
///
/// A payload leads with one byte saying which — `0` for
/// [`Delivered`](Self::Delivered), `1` for
/// [`Unauthorized`](Self::Unauthorized), `8` for
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError), `9` for
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage), `2` for
/// [`Error`](Self::Error), `3` for [`NoChat`](Self::NoChat), `4` for
/// [`UnsupportedModalities`](Self::UnsupportedModalities), `5` for
/// [`NoStructuredDecisions`](Self::NoStructuredDecisions), `6` for
/// [`Item`](Self::Item), `7` for [`Dropped`](Self::Dropped) — and only the
/// error, the modalities and the item carry anything after it.
///
/// # Unwatched
///
/// One answer per scope, before the finish that ends it — but the
/// reply comes when the fate is known, which may be long after the
/// ask: a message for a sleeping agent waits for its run to start,
/// and either kind waits for everything ahead of it to be handed over
/// and for a run of the other kind to end; nothing times either out.
/// [`Delivered`](Self::Delivered) is the agent's program having it.
/// The agent's answers to a structured decision are not this answer:
/// they are read in its log, or by watching.
///
/// # Watched
///
/// A request whose `watch` is `true` is answered with the part of the
/// agent's log that is the request's, each item one
/// [`Item`](Self::Item) carrying the [`Entry`] a
/// [`logs`](crate::civilization::endpoints::logs) read of the agent gives
/// for it — the same JSON, line for line — in the log's order. The
/// rules:
///
/// 1. **Nothing before the echo.** No [`Delivered`](Self::Delivered)
///    is sent, and no item the log took before the request's echo.
/// 2. **The echo is first.** For a chat message, the first user part
///    the log kept of it — an item whose `type` is one of the five
///    `user_*` content kinds; for a structured decision, its
///    `user_structured_decisions` item. The agent's program says it
///    as it takes the request up.
/// 3. **Then every item the log takes after it**, whatever it is of —
///    the rest of the request's user parts, what the agent says, its
///    tool calls, another sender's message that joined the same run,
///    an error — up to and including the last, which is:
///    - for a chat message, the first `inactive` after the echo: the
///      agent ceased working, the end of the run the echo landed in.
///      A container that goes down under the run keeps `inactive`
///      before its `undeployed`, and the `inactive` is the last;
///    - for a structured decision, the
///      `structured_decisions_response` whose `id` is the echoed
///      decision's — the answer that carried its key — where one
///      comes; else the first `inactive`, as for a chat message. Which
///      it was is the last item's `type`.
/// 4. **Then the finish.** A cancel finishes the scope sooner, and so
///    does the agent's deletion; the items sent precede the finish.
///    An item deleted from the log before it was sent is not sent, and
///    where the first `inactive` is one, the finish comes without it.
/// 5. **A request that reaches no echo has one answer**, with nothing
///    before it, then the finish: any of the unwatched answers save
///    [`Delivered`](Self::Delivered) — the request was refused, or
///    failed on its way — or [`Dropped`](Self::Dropped).
///
/// # Dropped
///
/// [`Dropped`](Self::Dropped) is the answer to a watched request the
/// agent's program accepted and never echoed: the run it was
/// delivered into is over — or went on, through the agent ceasing
/// work twice since the delivery — and the log kept nothing of it.
/// It will not be echoed later: a request belongs to the one run it
/// was delivered into, and the civilization no longer knows it by then.
/// The wait a request makes before it is delivered — for a run to
/// start, for a run of the other kind to end — counts for nothing
/// here: the runs that come and go meanwhile are not its own.
///
/// # What the agent's image says
///
/// The civilization holds the request to the agent's image's `/.diverge/DIVERGE.md`,
/// as it has it on record, before anything is sent on:
/// [`NoChat`](Self::NoChat) or
/// [`NoStructuredDecisions`](Self::NoStructuredDecisions) where the
/// image states `false` to the request's kind, and
/// [`UnsupportedModalities`](Self::UnsupportedModalities) where the
/// request carries what the image does not take. Either way the
/// request reached no provider and no container, nothing was started
/// for it, and the agent's log has no line of it.
///
/// # A finish with nothing before it
///
/// A request the civilization could not read, as
/// [`endpoints`](crate::civilization::endpoints) states; or a watch the
/// client cancelled, or whose agent was deleted, before the echo.
///
/// # Error
///
/// An [`Error`](Self::Error) is the absence of a delivery: no agent of
/// the client's is the one named, a structured decision's questions
/// are not valid — the error's `kind` is `questions`, and it names the
/// question — the agent refused the request's content, or no run
/// could start on it, in the civilization's or the agent's own words.
///
/// # Unauthorized
///
/// [`Unauthorized`](Self::Unauthorized),
/// [`UnauthorizedWithMessage`](Self::UnauthorizedWithMessage) and
/// [`UnauthorizedWithError`](Self::UnauthorizedWithError) are answers
/// every endpoint has: the authorizer of whoever the request is served
/// for refused it, saying more or not,
/// or gave no answer, and nothing was done. Each
/// comes alone, with nothing before it, then the finish. Nothing is
/// retried. See [`authorizer`](crate::civilization::authorizer).
///
/// # As JSON
///
/// For a client that prints what the civilization answered: the variant,
/// snake case, over its payload — `{"found":…}`, `{"error":…}` — and
/// a bare variant the string alone — `"not_found"`. The wire is the
/// tag byte and the payload, never this.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frame {
    /// The agent's program has the request: the run it started took
    /// it, or — a chat message — the program accepted it onto its own
    /// queue, taken at its next seam. Never sent to a request that
    /// watches. Tag `0`.
    Delivered,
    /// The authorizer refused the request; nothing changed. Tag `1`.
    Unauthorized,
    /// The authorizer gave no answer, so the request was not let
    /// through; nothing changed. The error says why. Tag `8`.
    UnauthorizedWithError(Error),
    /// The authorizer refused the request, and says more; nothing
    /// changed. Its message, as it wrote it. Tag `9`.
    UnauthorizedWithMessage(String),
    /// A failure. Tag `2`.
    ///
    /// The request was not delivered and will not be. See
    /// [`shared::error::Error`](crate::shared::error::Error)
    /// for why it says so little.
    Error(Error),
    /// The agent's image does not chat: its document states `chat` as
    /// `false`, or leaves it out. Tag `3`.
    ///
    /// No chat message is taken, whatever it carries.
    NoChat,
    /// The request carries what the agent's image does not take: by
    /// [`Lacking`], the modalities its prompt carries and the image's
    /// `prompt_modalities` state as `false`, and — a structured
    /// decision's — those its questions' instructions carry and
    /// `instruction_modalities` state as `false`, and those its
    /// choices carry and `choice_modalities` state as `false`. At
    /// least one of the three lists is not empty; a chat message's
    /// `instruction` and `choice` always are. Tag `4`.
    ///
    /// The whole request is refused, the text in it included.
    UnsupportedModalities(Lacking),
    /// The agent's image takes no structured decision: its document
    /// states `structured_decisions` as `false`, or leaves it out.
    /// Tag `5`.
    NoStructuredDecisions,
    /// One item of the agent's log, as a logs read gives it — an
    /// [`Entry`] of the agent's kind: sent to a request that watches,
    /// from its echo on. Tag `6`.
    Item(Entry),
    /// The agent's program accepted the request and its run kept
    /// nothing of it: sent to a request that watches, alone. Tag `7`.
    Dropped,
}

/// Tag for [`Frame::Delivered`].
const DELIVERED: u8 = 0;

/// Tag for [`Frame::Unauthorized`].
const UNAUTHORIZED: u8 = 1;

/// Tag for [`Frame::UnauthorizedWithError`].
const UNAUTHORIZED_WITH_ERROR: u8 = 8;

/// Tag for [`Frame::UnauthorizedWithMessage`].
const UNAUTHORIZED_WITH_MESSAGE: u8 = 9;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 2;

/// Tag for [`Frame::NoChat`].
const NO_CHAT: u8 = 3;

/// Tag for [`Frame::UnsupportedModalities`].
const UNSUPPORTED_MODALITIES: u8 = 4;

/// Tag for [`Frame::NoStructuredDecisions`].
const NO_STRUCTURED_DECISIONS: u8 = 5;

/// Tag for [`Frame::Item`].
const ITEM: u8 = 6;

/// Tag for [`Frame::Dropped`].
const DROPPED: u8 = 7;

/// A tag, and — for the error, the modalities and the item — that
/// variant's own JSON.
impl Encode for Frame {
    /// The ordinary JSON failure. The bare answers cannot fail.
    type Error = serde_json::Error;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(&self, out: &mut Writer<'_>) -> Result<(), serde_json::Error> {
        match self {
            Frame::Delivered => {
                out.extend_from_slice(&[DELIVERED]);
                Ok(())
            }
            Frame::Unauthorized => {
                out.extend_from_slice(&[UNAUTHORIZED]);
                Ok(())
            }
            Frame::UnauthorizedWithError(error) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_ERROR]);
                error.encode(out)
            }
            Frame::UnauthorizedWithMessage(message) => {
                out.extend_from_slice(&[UNAUTHORIZED_WITH_MESSAGE]);
                serde_json::to_writer(out, message)
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out)
            }
            Frame::NoChat => {
                out.extend_from_slice(&[NO_CHAT]);
                Ok(())
            }
            Frame::UnsupportedModalities(lacking) => {
                out.extend_from_slice(&[UNSUPPORTED_MODALITIES]);
                serde_json::to_writer(out, lacking)
            }
            Frame::NoStructuredDecisions => {
                out.extend_from_slice(&[NO_STRUCTURED_DECISIONS]);
                Ok(())
            }
            Frame::Item(item) => {
                out.extend_from_slice(&[ITEM]);
                serde_json::to_writer(out, item)
            }
            Frame::Dropped => {
                out.extend_from_slice(&[DROPPED]);
                Ok(())
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Five ways to fail, and three of them are JSON.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            DELIVERED => Ok(Frame::Delivered),
            UNAUTHORIZED => Ok(Frame::Unauthorized),
            UNAUTHORIZED_WITH_ERROR => Error::decode(rest).map(Frame::UnauthorizedWithError).map_err(FrameError::Error),
            UNAUTHORIZED_WITH_MESSAGE => serde_json::from_slice(rest).map(Frame::UnauthorizedWithMessage).map_err(FrameError::Error),
            ERROR => Error::decode(rest).map(Frame::Error).map_err(FrameError::Error),
            NO_CHAT => Ok(Frame::NoChat),
            UNSUPPORTED_MODALITIES => serde_json::from_slice(rest).map(Frame::UnsupportedModalities).map_err(FrameError::Modalities),
            NO_STRUCTURED_DECISIONS => Ok(Frame::NoStructuredDecisions),
            ITEM => serde_json::from_slice(rest).map(Frame::Item).map_err(FrameError::Item),
            DROPPED => Ok(Frame::Dropped),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A message response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's ten.
    UnknownTag(u8),
    /// The error or the message did not parse.
    Error(serde_json::Error),
    /// The modalities did not parse.
    Modalities(serde_json::Error),
    /// The item did not parse.
    Item(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => f.write_str("agents message response frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown agents message response frame tag {tag}"),
            FrameError::Error(error) => write!(f, "agents message error did not parse: {error}"),
            FrameError::Modalities(error) => write!(f, "agents message modalities did not parse: {error}"),
            FrameError::Item(error) => write!(f, "agents message item did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Error(error) | FrameError::Modalities(error) | FrameError::Item(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
