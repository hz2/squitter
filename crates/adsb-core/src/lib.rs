//! A `no_std`, allocation-free parser and encoder for ADS-B (Automatic
//! Dependent Surveillance-Broadcast) messages, per the Mode S extended
//! squitter format (Downlink Format 17), as commonly represented as raw hex
//! frames (e.g. dump1090's `*8D4840D6202CC371C32CE0576098;` format).
//!
//! # Layering
//!
//! - [`frame`] parses and CRC-24-validates a hex-encoded DF17 frame.
//! - [`bits`] reads and writes arbitrary-width fields directly against the
//!   frame's plain binary bytes.
//! - a `message` layer (not yet implemented) will decode/encode the
//!   bit-packed `ME` field into a typed message, one variant per supported
//!   type-code family.
//!
//! # No allocation
//!
//! Nothing in this crate uses `alloc`.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bits;
pub mod crc;
pub mod error;
pub mod frame;

pub use error::AdsbError;
pub use frame::Frame;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_real_frame() {
        let f = Frame::parse("8D406B902015A678D4D220AA4BDA").unwrap();
        assert_eq!(f.icao_address(), 0x0040_6B90);
    }
}
