//! Bit-level reader over plain binary data (a decoded Mode S frame).

use crate::error::BitError;

/// Reads arbitrary-width unsigned/signed integer fields, MSB-first, directly
/// out of plain bytes (a Mode S frame's bytes, unlike AIS there is no
/// six-bit-per-character armor to unpack: hex-decoded ADS-B data is already
/// plain binary).
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
    bit_len: usize,
}

impl<'a> BitReader<'a> {
    /// Builds a reader over every bit of `data`.
    #[must_use]
    pub const fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            bit_pos: 0,
            bit_len: data.len() * 8,
        }
    }

    /// Number of unread bits remaining.
    #[must_use]
    pub const fn remaining_bits(&self) -> usize {
        self.bit_len.saturating_sub(self.bit_pos)
    }

    /// Reads a single bit as a `bool`.
    ///
    /// # Errors
    /// Returns [`BitError::UnexpectedEof`] if no bits remain.
    pub fn read_bool(&mut self) -> Result<bool, BitError> {
        Ok(self.read_u64(1)? != 0)
    }

    /// Reads an unsigned field of `nbits` bits (`1..=8`) into a `u8`.
    ///
    /// # Errors
    /// Returns [`BitError::OutOfRange`] if `nbits` is `0` or greater than `8`,
    /// or [`BitError::UnexpectedEof`] if not enough bits remain.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "nbits <= 8 checked above, value fits u8"
    )]
    pub fn read_u8(&mut self, nbits: u32) -> Result<u8, BitError> {
        if nbits == 0 || nbits > 8 {
            return Err(BitError::OutOfRange { field: "read_u8" });
        }
        Ok(self.read_u64(nbits)? as u8)
    }

    /// Reads an unsigned field of `nbits` bits (`1..=16`) into a `u16`.
    ///
    /// # Errors
    /// Returns [`BitError::OutOfRange`] if `nbits` is `0` or greater than `16`,
    /// or [`BitError::UnexpectedEof`] if not enough bits remain.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "nbits <= 16 checked above, value fits u16"
    )]
    pub fn read_u16(&mut self, nbits: u32) -> Result<u16, BitError> {
        if nbits == 0 || nbits > 16 {
            return Err(BitError::OutOfRange { field: "read_u16" });
        }
        Ok(self.read_u64(nbits)? as u16)
    }

    /// Reads an unsigned field of `nbits` bits (`1..=32`) into a `u32`.
    ///
    /// # Errors
    /// Returns [`BitError::OutOfRange`] if `nbits` is `0` or greater than `32`,
    /// or [`BitError::UnexpectedEof`] if not enough bits remain.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "nbits <= 32 checked above, value fits u32"
    )]
    pub fn read_u32(&mut self, nbits: u32) -> Result<u32, BitError> {
        if nbits == 0 || nbits > 32 {
            return Err(BitError::OutOfRange { field: "read_u32" });
        }
        Ok(self.read_u64(nbits)? as u32)
    }

    /// Reads an unsigned field of `nbits` bits (`1..=64`) into a `u64`.
    ///
    /// This is the workhorse that every other unsigned/signed reader delegates to.
    ///
    /// # Errors
    /// Returns [`BitError::OutOfRange`] if `nbits` is `0` or greater than `64`,
    /// or [`BitError::UnexpectedEof`] if not enough bits remain.
    pub fn read_u64(&mut self, nbits: u32) -> Result<u64, BitError> {
        if nbits == 0 || nbits > 64 {
            return Err(BitError::OutOfRange { field: "read_u64" });
        }
        let nbits = nbits as usize;
        if self.bit_pos + nbits > self.bit_len {
            return Err(BitError::UnexpectedEof);
        }
        let mut value: u64 = 0;
        for _ in 0..nbits {
            value = (value << 1) | u64::from(self.get_bit(self.bit_pos));
            self.bit_pos += 1;
        }
        Ok(value)
    }

    /// Skips `nbits` bits without interpreting them (for spare/reserved fields).
    ///
    /// # Errors
    /// Returns [`BitError::UnexpectedEof`] if not enough bits remain.
    pub fn skip(&mut self, nbits: u32) -> Result<(), BitError> {
        let nbits = nbits as usize;
        if self.bit_pos + nbits > self.bit_len {
            return Err(BitError::UnexpectedEof);
        }
        self.bit_pos += nbits;
        Ok(())
    }

    /// Value of bit `i` (0 = first/most-significant bit of `data`).
    const fn get_bit(&self, i: usize) -> u8 {
        let byte = self.data[i / 8];
        (byte >> (7 - (i % 8))) & 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_unsigned_values() {
        // 0b1010_1100, 0b0000_0011
        let data = [0b1010_1100, 0b0000_0011];
        let mut r = BitReader::new(&data);
        assert_eq!(r.read_u8(4).unwrap(), 0b1010);
        assert_eq!(r.read_u8(4).unwrap(), 0b1100);
        assert_eq!(r.read_u16(8).unwrap(), 0b0000_0011);
    }

    #[test]
    fn eof_when_reading_past_end() {
        let data = [0xFFu8];
        let mut r = BitReader::new(&data);
        assert_eq!(r.read_u8(8).unwrap(), 0xFF);
        assert_eq!(r.read_bool().unwrap_err(), BitError::UnexpectedEof);
    }

    #[test]
    fn skip_advances_position() {
        let data = [0b1111_0000u8];
        let mut r = BitReader::new(&data);
        r.skip(4).unwrap();
        assert_eq!(r.read_u8(4).unwrap(), 0b0000);
    }

    #[test]
    fn remaining_bits_counts_down() {
        let data = [0u8; 2];
        let mut r = BitReader::new(&data);
        assert_eq!(r.remaining_bits(), 16);
        r.read_u8(5).unwrap();
        assert_eq!(r.remaining_bits(), 11);
    }
}
