//! Every request a client can open a scope with.

use std::convert::Infallible;
use std::fmt;

use super::{capacity, containers, expose, generation, images, info};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// The payload of a
/// [`Request`](crate::wire::frame::client::ClientFrame::Request).
///
/// One variant per scope, in tag order, plus
/// [`Invalid`](Self::Invalid). This is the only place the tag values
/// meet: each request states its own in its own module, and nothing
/// else can see all of them at once — so this is what the table in
/// [`endpoints`](super) is a table OF.
///
/// # Decoding cannot fail
///
/// There is no error type. A payload this does not understand — an
/// unknown tag, a body that will not parse, no bytes at all — becomes
/// [`Invalid`](Self::Invalid) rather than a failure, so a server
/// always has a request to answer and a malformed one is a scope like
/// any other.
///
/// The alternative was refusing to decode, which would leave a server
/// holding bytes it could not name and no scope to complain in. The
/// only thing left would be closing the connection, which punishes a
/// client's whole session for one bad frame.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientRequest<'a> {
    /// Tag `0`. Run an agent in a container.
    ContainersAgentsRun(containers::agents::run::client::request::Frame),
    /// Tag `1`. Run a tool server in a container.
    ContainersToolsRun(containers::tools::run::client::request::Frame),
    /// Tag `14`. List the images in the caller's Store.
    ImagesList(images::list::client::request::Frame),
    /// Tag `17`. Push one, without building it.
    ImagesPush(images::push::client::request::Frame),
    /// Tag `18`. Make one of the platforms of several.
    ImagesMerge(images::merge::client::request::Frame),
    /// Tag `19`. Send one to a registry.
    ImagesPublish(images::publish::client::request::Frame),
    /// Tag `20`. Destroy one.
    ImagesDelete(images::delete::client::request::Frame),
    /// Tag `21`. Ask whether one image can be supplied, and pull its
    /// manifests, its blobs and its proof.
    ImagesRead(images::read::client::request::Frame),
    /// Tag `22`. Ask what the provider is, and what it does.
    Info(info::client::request::Frame),
    /// Tag `23`. Ask how much the caller may still use.
    Capacity(capacity::client::request::Frame),
    /// Tag `24`. State which of the caller's connections are its own
    /// now.
    Generation(generation::client::request::Frame),
    /// Tag `30`. Ask for the base URL the caller's exposures are
    /// beneath.
    ExposeUrl(expose::url::client::request::Frame),
    /// Tag `31`. Expose one path beneath it.
    ExposeRun(expose::run::client::request::Frame),
    /// Something this version cannot read, kept as it arrived.
    ///
    /// No tag of its own. It is not a request a client sends — it is
    /// what a request BECOMES when a server cannot make one of the
    /// others out of it, so it carries the payload verbatim and
    /// encodes back to exactly those bytes.
    ///
    /// # It is answered, not dropped
    ///
    /// A server finishes the scope over it, with nothing in front:
    /// thirteen endpoints have thirteen error vocabularies, and an
    /// invalid request names none of them — where a finish with nothing before
    /// it is already what the wire means by a request that could not
    /// be served, and every executor reads it as its own "unanswered".
    /// Which is the point all the same: a client that sent something
    /// wrong learns so, in the scope it opened, and its other work
    /// carries on.
    ///
    /// # Why it carries no reason
    ///
    /// A server that wants one has the bytes and can ask the specific
    /// request to decode them, which answers precisely: an unknown
    /// tag, a body that would not parse, or nothing at all. Storing a
    /// reason here would mean this type choosing which of thirteen
    /// error vocabularies to speak, and choosing wrong for twelve of
    /// them.
    Invalid(&'a [u8]),
}

impl Encode for ClientRequest<'_> {
    /// Two ways to fail, because thirteen requests use two encodings
    /// between them — and four of the thirteen use neither: they have
    /// nothing to encode.
    type Error = ClientRequestEncodeError;

    fn encode(
        &self,
        out: &mut Writer<'_>,
    ) -> Result<(), ClientRequestEncodeError> {
        match self {
            ClientRequest::ContainersAgentsRun(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Json)
            }
            ClientRequest::ContainersToolsRun(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Json)
            }
            ClientRequest::ImagesList(frame) => {
                // Its error is `Infallible`, and an empty match on one
                // is how you say so: there is no value to handle.
                frame.encode(out).map_err(|error| match error {})
            }
            ClientRequest::ImagesPush(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Json)
            }
            ClientRequest::ImagesMerge(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Postcard)
            }
            ClientRequest::ImagesPublish(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Postcard)
            }
            ClientRequest::ImagesDelete(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Postcard)
            }
            ClientRequest::ImagesRead(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Json)
            }
            ClientRequest::Info(frame) => {
                // Its error is `Infallible`, and an empty match on one
                // is how you say so: there is no value to handle.
                frame.encode(out).map_err(|error| match error {})
            }
            ClientRequest::Capacity(frame) => frame.encode(out).map_err(|error| match error {}),
            ClientRequest::Generation(frame) => frame.encode(out).map_err(ClientRequestEncodeError::Json),
            ClientRequest::ExposeUrl(frame) => frame.encode(out).map_err(|error| match error {}),
            ClientRequest::ExposeRun(frame) => {
                frame.encode(out).map_err(ClientRequestEncodeError::Json)
            }
            ClientRequest::Invalid(bytes) => {
                out.extend_from_slice(bytes);
                Ok(())
            }
        }
    }
}

/// Dispatch on the tag, and fall back to
/// [`Invalid`](ClientRequest::Invalid) rather than refusing.
///
/// Each request is handed the WHOLE payload, tag included, because
/// each checks its own tag — this reads the byte to choose a decoder
/// and does not strip it.
impl<'a> Decode<'a> for ClientRequest<'a> {
    /// [`Infallible`]: a payload that cannot be read is a request all
    /// the same.
    type Error = Infallible;

    fn decode(bytes: &'a [u8]) -> Result<Self, Infallible> {
        let Some(tag) = bytes.first() else {
            return Ok(ClientRequest::Invalid(bytes));
        };
        let request = match *tag {
            0 => containers::agents::run::client::request::Frame::decode(bytes)
                .map(ClientRequest::ContainersAgentsRun)
                .ok(),
            1 => containers::tools::run::client::request::Frame::decode(bytes)
                .map(ClientRequest::ContainersToolsRun)
                .ok(),
            14 => images::list::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesList)
                .ok(),
            17 => images::push::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesPush)
                .ok(),
            18 => images::merge::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesMerge)
                .ok(),
            19 => images::publish::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesPublish)
                .ok(),
            20 => images::delete::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesDelete)
                .ok(),
            21 => images::read::client::request::Frame::decode(bytes)
                .map(ClientRequest::ImagesRead)
                .ok(),
            22 => info::client::request::Frame::decode(bytes)
                .map(ClientRequest::Info)
                .ok(),
            23 => capacity::client::request::Frame::decode(bytes)
                .map(ClientRequest::Capacity)
                .ok(),
            24 => generation::client::request::Frame::decode(bytes)
                .map(ClientRequest::Generation)
                .ok(),
            // `25` through `29` are unused: see the table in
            // [`endpoints`](super).
            30 => expose::url::client::request::Frame::decode(bytes)
                .map(ClientRequest::ExposeUrl)
                .ok(),
            31 => expose::run::client::request::Frame::decode(bytes)
                .map(ClientRequest::ExposeRun)
                .ok(),
            _ => None,
        };
        Ok(request.unwrap_or(ClientRequest::Invalid(bytes)))
    }
}

/// A request that could not be written.
///
/// Named for the encoding rather than for the request, because
/// nine requests share two of them and a variant per request
/// would be nine names that mean the same failure —
/// nine, because the other four use neither.
#[derive(Debug)]
pub enum ClientRequestEncodeError {
    /// A JSON request did not serialize.
    Json(serde_json::Error),
    /// A postcard request did not serialize.
    Postcard(postcard::Error),
}

impl fmt::Display for ClientRequestEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientRequestEncodeError::Json(error) => {
                write!(f, "request did not serialize as json: {error}")
            }
            ClientRequestEncodeError::Postcard(error) => {
                write!(f, "request did not serialize as postcard: {error}")
            }
        }
    }
}

impl std::error::Error for ClientRequestEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ClientRequestEncodeError::Json(error) => Some(error),
            ClientRequestEncodeError::Postcard(error) => Some(error),
        }
    }
}

/// What each request says of cancels, by its payload: the table a
/// connection carrying a provider's requests is opened with, at either end
/// — [`Session::new`](crate::wire::server::session::Session::new) and
/// [`Handle::open`](crate::wire::client::handle::Handle::open). See
/// [`cancel`](crate::wire::cancel).
///
/// The rules:
///
/// 1. A request is known by the tag its payload leads with, the one
///    [`ClientRequest`] is decoded by; nothing else of it is read.
/// 2. A request that has a `client::channel_request` says so itself,
///    in the `CANCELS` beside its frame, and this names it.
/// 3. Every other request — one that answers once, an unknown tag, an
///    empty payload — has nothing that is cancelled.
pub fn cancels(payload: &[u8]) -> crate::wire::cancel::Cancels {
    let Some(tag) = payload.first() else {
        return crate::wire::cancel::Cancels::NONE;
    };
    match *tag {
        0 => containers::agents::run::client::channel_request::CANCELS,
        1 => containers::tools::run::client::channel_request::CANCELS,
        14 => images::list::client::channel_request::CANCELS,
        17 => images::push::client::channel_request::CANCELS,
        19 => images::publish::client::channel_request::CANCELS,
        21 => images::read::client::channel_request::CANCELS,
        31 => expose::run::client::channel_request::CANCELS,
        _ => crate::wire::cancel::Cancels::NONE,
    }
}
