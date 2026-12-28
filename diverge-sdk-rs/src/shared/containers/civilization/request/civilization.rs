//! Which civilization connection a channel belongs to.

use std::error::Error;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// One civilization connection, by the id the proxy minted when the program
/// dialed `/civilization`: what both halves of the pair carry, and the only
/// thing that ties them together. See
/// [`civilization`](crate::shared::containers::civilization) for the pair.
///
/// Four bytes, the id big-endian, and nothing else: the id is unique
/// among the connections the proxy has announced and the caller has
/// not finished, and the proxy does not reuse one while either half
/// is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Civilization {
    /// The connection, by the id the proxy minted.
    pub connection_id: u32,
}

/// The bytes an id occupies.
const CONNECTION_ID_LEN: usize = 4;

impl Encode for Civilization {
    /// [`Infallible`](std::convert::Infallible): four bytes copied.
    type Error = std::convert::Infallible;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&self.connection_id.to_be_bytes());
        Ok(())
    }
}

impl Decode<'_> for Civilization {
    /// The one way four bytes fail.
    type Error = CivilizationError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        <[u8; CONNECTION_ID_LEN]>::try_from(bytes)
            .map(|bytes| Civilization {
                connection_id: u32::from_be_bytes(bytes),
            })
            .map_err(|_| CivilizationError::Length(bytes.len()))
    }
}

/// A civilization connection ask that could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CivilizationError {
    /// Not exactly four bytes.
    Length(usize),
}

impl fmt::Display for CivilizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CivilizationError::Length(length) => write!(f, "civilization connection ask is {length} bytes, not {CONNECTION_ID_LEN}"),
        }
    }
}

impl Error for CivilizationError {}
