//! Type-code-dispatched decoding/encoding of a DF17 frame's `ME` field into
//! a typed [`AdsbMessage`].

mod airborne_position;
mod identification;

pub mod cpr;

pub use airborne_position::{AirbornePosition, Altitude, CprFormat, PositionPair};
pub use identification::{CallSign, Identification};

use crate::bits::{BitReader, BitWriter};
use crate::error::{BitError, MessageError};

/// A decoded ADS-B message, one variant per supported type-code family.
///
/// `#[non_exhaustive]`: more type-code families (surface position, airborne
/// velocity) are still being added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdsbMessage {
    /// Aircraft identification and category (type codes 1-4).
    Identification(Identification),
    /// Airborne position, barometric altitude or GNSS height (type codes
    /// 9-18, 20-22).
    AirbornePosition(AirbornePosition),
}

impl AdsbMessage {
    pub(crate) fn decode(me: &[u8]) -> Result<Self, MessageError> {
        let mut r = BitReader::new(me);
        let type_code = r.read_u8(5)?;
        match type_code {
            1..=4 => Ok(Self::Identification(Identification::decode(
                type_code, &mut r,
            )?)),
            9..=18 | 20..=22 => Ok(Self::AirbornePosition(AirbornePosition::decode(
                type_code, &mut r,
            )?)),
            other => Err(MessageError::UnknownTypeCode(other)),
        }
    }

    pub(crate) fn encode(&self, w: &mut BitWriter<'_>) -> Result<(), BitError> {
        match self {
            Self::Identification(m) => m.encode(w),
            Self::AirbornePosition(m) => m.encode(w),
        }
    }
}
