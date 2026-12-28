//! What a client's channel request frame carries on a read scope.

use std::fmt;

use crate::shared::containers::oci;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// What a caller asks a provider for on a read scope the provider
/// answered held: three of the asks of
/// [`oci`](crate::shared::containers::oci) — the same request bodies
/// and the same answers as on a run, each over the scope's image —
/// the cancel that ends the scope, the image's own document, its
/// three icons, the word to look no further, and the cancel of one
/// blob.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`OciManifest`](Self::OciManifest) |
/// | `1` | [`OciBlob`](Self::OciBlob) |
/// | `2` | [`OciProve`](Self::OciProve) |
/// | `3` | [`Cancel`](Self::Cancel) |
/// | `4` | [`Info`](Self::Info) |
/// | `5` | [`IconSvg`](Self::IconSvg) |
/// | `6` | [`Icon512`](Self::Icon512) |
/// | `7` | [`Icon64`](Self::Icon64) |
/// | `8` | [`Enough`](Self::Enough) |
/// | `9` | [`OciBlobCancel`](Self::OciBlobCancel) |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Frame {
    /// A manifest the scope's image reaches, by digest. Tag `0`.
    ///
    /// Answered with at most one frame, the media type and the bytes,
    /// then the finish; the empty finish for a digest the image does
    /// not reach. See
    /// [`oci::manifest`](crate::shared::containers::oci::manifest).
    OciManifest(oci::manifest::request::Request),
    /// A blob the scope's image reaches, by digest. Tag `1`.
    ///
    /// Answered with the blob's bytes as zero or more frames, each
    /// appending, then the finish; zero frames is a digest the image
    /// does not reach. See
    /// [`oci::blob`](crate::shared::containers::oci::blob).
    OciBlob(oci::blob::request::Request),
    /// The proof over the scope's image, under the ask's platform and
    /// nonce. Tag `2`.
    ///
    /// Answered with at most one frame, the 32 bytes of the proof,
    /// then the finish; the empty finish for a platform that breaks
    /// the rule of
    /// [`oci::prove`](crate::shared::containers::oci::prove). See
    /// there.
    OciProve(oci::prove::request::Request),
    /// End the scope. Tag `3`.
    ///
    /// Carries nothing — the variant is bare — and it is the scope's
    /// cancel, as [`cancel`](crate::wire::cancel) states one: it needs
    /// no room, the provider acts on it where it arrives, and this
    /// channel is answered with a bare finish. What follows is the
    /// scope's finish, and nothing else: an ask still being answered
    /// ends with the scope, with no finish of its own.
    Cancel,
    /// The scope's image's `/.diverge/DIVERGE.md`. Tag `4`.
    ///
    /// Carries nothing — the variant is bare. Answered with exactly
    /// one frame, then the finish: the document parsed, that the image
    /// ships none, or an error. The provider reads the file out of the
    /// image without running it. See
    /// [`info`](crate::shared::containers::info).
    Info,
    /// The scope's image's SVG icon: its `/.diverge/icon.svg`. Tag
    /// `5`.
    ///
    /// Carries nothing — the variant is bare. Answered with exactly
    /// one frame, then the finish: the file's bytes, that the image
    /// ships no such icon, an error — the file is no valid SVG image
    /// among them — or that the file is too large.
    /// See [`icon`](crate::shared::containers::icon).
    IconSvg,
    /// The scope's image's 512 by 512 PNG icon: its
    /// `/.diverge/icon-512.png`. Tag `6`.
    ///
    /// Carries nothing, and is answered as [`IconSvg`](Self::IconSvg)
    /// is.
    Icon512,
    /// The scope's image's 64 by 64 PNG icon: its
    /// `/.diverge/icon-64.png`. Tag `7`.
    ///
    /// Carries nothing, and is answered as [`IconSvg`](Self::IconSvg)
    /// is.
    Icon64,
    /// Look no further. Tag `8`.
    ///
    /// Carries nothing — the variant is bare. It is a civilization's read
    /// scope that looks on after its first answer, finding platforms
    /// source by source: asked this, it stops looking, lets go of
    /// every source it has not kept, and settles the scope with what
    /// it holds. Answered with the finish and nothing before it. A
    /// provider, which answers once and looks no further, answers it
    /// the same way and does nothing.
    Enough,
    /// Stop a blob. Tag `9`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`OciBlob`](Self::OciBlob): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    OciBlobCancel(u32),
}

/// Tag for [`Frame::OciManifest`].
const OCI_MANIFEST: u8 = 0;

/// Tag for [`Frame::OciBlob`].
const OCI_BLOB: u8 = 1;

/// Tag for [`Frame::OciProve`].
const OCI_PROVE: u8 = 2;

/// Tag for [`Frame::Cancel`].
const CANCEL: u8 = 3;

/// Tag for [`Frame::Info`].
const INFO: u8 = 4;

/// Tag for [`Frame::IconSvg`].
const ICON_SVG: u8 = 5;

/// Tag for [`Frame::Icon512`].
const ICON_512: u8 = 6;

/// Tag for [`Frame::Icon64`].
const ICON_64: u8 = 7;

/// Tag for [`Frame::Enough`].
const ENOUGH: u8 = 8;

/// Tag for [`Frame::OciBlobCancel`].
const OCI_BLOB_CANCEL: u8 = 9;

/// What the request says of cancels: [`Frame::Cancel`] ends its scope,
/// and each of these channels is stopped by a cancel of its own —
/// a blob.
pub const CANCELS: crate::wire::cancel::Cancels = crate::wire::cancel::Cancels::scope(CANCEL).with_channels(&[(OCI_BLOB, OCI_BLOB_CANCEL)]);

/// A tag, then the ask's own JSON; the cancel, the info, the three
/// icons and the enough are the tag alone, and a blob's cancel is the
/// tag and the channel's number.
impl Encode for Frame {
    /// The ordinary JSON failure, from the three variants that have
    /// one. A lone tag byte cannot fail.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::OciManifest(request) => {
                out.extend_from_slice(&[OCI_MANIFEST]);
                request.encode(out)
            }
            Frame::OciBlob(request) => {
                out.extend_from_slice(&[OCI_BLOB]);
                request.encode(out)
            }
            Frame::OciProve(request) => {
                out.extend_from_slice(&[OCI_PROVE]);
                request.encode(out)
            }
            Frame::Cancel => {
                out.extend_from_slice(&[CANCEL]);
                Ok(())
            }
            Frame::Info => {
                out.extend_from_slice(&[INFO]);
                Ok(())
            }
            Frame::IconSvg => {
                out.extend_from_slice(&[ICON_SVG]);
                Ok(())
            }
            Frame::Icon512 => {
                out.extend_from_slice(&[ICON_512]);
                Ok(())
            }
            Frame::Icon64 => {
                out.extend_from_slice(&[ICON_64]);
                Ok(())
            }
            Frame::Enough => {
                out.extend_from_slice(&[ENOUGH]);
                Ok(())
            }
            Frame::OciBlobCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(OCI_BLOB_CANCEL, *channel));
                Ok(())
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Four ways to fail: nothing, a tag that is none of the ten, an
    /// ask that did not parse, or a blob's cancel that holds no channel
    /// number.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            OCI_MANIFEST => oci::manifest::request::Request::decode(rest).map(Frame::OciManifest).map_err(FrameError::Oci),
            OCI_BLOB => oci::blob::request::Request::decode(rest).map(Frame::OciBlob).map_err(FrameError::Oci),
            OCI_PROVE => oci::prove::request::Request::decode(rest).map(Frame::OciProve).map_err(FrameError::Oci),
            CANCEL => Ok(Frame::Cancel),
            INFO => Ok(Frame::Info),
            ICON_SVG => Ok(Frame::IconSvg),
            ICON_512 => Ok(Frame::Icon512),
            ICON_64 => Ok(Frame::Icon64),
            ENOUGH => Ok(Frame::Enough),
            OCI_BLOB_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::OciBlobCancel).ok_or(FrameError::Cancel),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A read scope's channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's ten.
    UnknownTag(u8),
    /// An ask did not parse.
    Oci(serde_json::Error),
    /// A channel's cancel that held no channel number.
    Cancel,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Cancel => f.write_str("a channel cancel held no channel number"),
            FrameError::Empty => f.write_str("image read channel request frame is empty"),
            FrameError::UnknownTag(tag) => write!(f, "unknown image read channel request tag {tag}"),
            FrameError::Oci(error) => write!(f, "image read ask did not parse: {error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Cancel => None,
            FrameError::Oci(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
