//! Aircraft Identification and Category message — type codes 1-4.

use crate::bits::{BitReader, BitWriter};
use crate::error::{BitError, MessageError};
use crate::string::{ascii_to_sixbit, sixbit_to_ascii};

/// An 8-character callsign, as carried by an [`Identification`] message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CallSign {
    buf: [u8; 8],
}

impl CallSign {
    /// The callsign text, with trailing spaces (and any unused/`#` filler
    /// code points) trimmed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        let mut end = self.buf.len();
        while end > 0 && matches!(self.buf[end - 1], b' ' | b'#') {
            end -= 1;
        }
        core::str::from_utf8(&self.buf[..end]).unwrap_or_default()
    }
}

// debug shows the text, not the raw buffer
impl core::fmt::Debug for CallSign {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("CallSign").field(&self.as_str()).finish()
    }
}

impl core::fmt::Display for CallSign {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Aircraft Identification and Category message (type codes 1-4, 56 bits).
///
/// The type code itself (`1`-`4`) indicates the aircraft's broad emitter set
/// (e.g. `4` = no ADS-B emitter category information, `3` = fixed-wing
/// aircraft categories, `2` = surface vehicle categories, `1` = reserved);
/// [`category`](Self::category) is the finer-grained 3-bit subtype within
/// that set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identification {
    /// Type code (`1..=4`), selecting the emitter category set.
    pub type_code: u8,
    /// Emitter category within the type code's set (raw 3-bit value; its
    /// meaning depends on `type_code` per ICAO Annex 10 Vol IV Table 2-14).
    pub category: u8,
    /// Aircraft callsign / flight identification.
    pub callsign: CallSign,
}

impl Identification {
    pub(crate) fn decode(type_code: u8, r: &mut BitReader<'_>) -> Result<Self, MessageError> {
        let category = r.read_u8(3)?;
        let mut buf = [0u8; 8];
        for slot in &mut buf {
            let sixbit = r.read_u8(6)?;
            *slot = sixbit_to_ascii(sixbit);
        }
        Ok(Self {
            type_code,
            category,
            callsign: CallSign { buf },
        })
    }

    pub(crate) fn encode(&self, w: &mut BitWriter<'_>) -> Result<(), BitError> {
        w.write_bits(u64::from(self.type_code), 5)?;
        w.write_bits(u64::from(self.category), 3)?;
        for &ch in &self.callsign.buf {
            w.write_bits(u64::from(ascii_to_sixbit(ch)), 6)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(callsign: &str) -> Identification {
        let mut buf = [b' '; 8];
        buf[..callsign.len()].copy_from_slice(callsign.as_bytes());
        Identification {
            type_code: 4,
            category: 0,
            callsign: CallSign { buf },
        }
    }

    fn round_trip(original: Identification) -> Identification {
        let mut me = [0u8; 7];
        let mut w = BitWriter::new(&mut me);
        original.encode(&mut w).unwrap();

        let mut r = BitReader::new(&me);
        let type_code = r.read_u8(5).unwrap();
        Identification::decode(type_code, &mut r).unwrap()
    }

    #[test]
    fn round_trips_a_callsign() {
        let original = sample("KLM1023");
        let decoded = round_trip(original);
        assert_eq!(decoded, original);
        assert_eq!(decoded.callsign.as_str(), "KLM1023");
    }

    #[test]
    fn decodes_a_real_captured_message() {
        // ME field of !AIVDM-style hex frame 8D4840D6202CC371C32CE0576098,
        // independently verified: TC=4, category=0, callsign="KLM1023".
        let me = [0x20, 0x2C, 0xC3, 0x71, 0xC3, 0x2C, 0xE0];
        let mut r = BitReader::new(&me);
        let type_code = r.read_u8(5).unwrap();
        assert_eq!(type_code, 4);
        let msg = Identification::decode(type_code, &mut r).unwrap();
        assert_eq!(msg.category, 0);
        assert_eq!(msg.callsign.as_str(), "KLM1023");
    }
}
