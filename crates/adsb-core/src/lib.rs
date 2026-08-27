//! A `no_std`, allocation-free parser and encoder for ADS-B (Automatic
//! Dependent Surveillance-Broadcast) messages, per the Mode S extended
//! squitter format (Downlink Format 17), as commonly represented as raw hex
//! frames (e.g. dump1090's `*8D4840D6202CC371C32CE0576098;` format).
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
