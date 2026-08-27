//! Cross-validated against a bulk decode of real captured DF17 frames from
//! pyModeS's own test corpus
//! (<https://github.com/junzis/pyModeS/blob/main/tests/data/sample_data_adsb.csv>),
//! independently decoded with pyModeS itself (v3's `pyModeS.decode()`), not
//! hand-derived. `tests/fixtures/pymodes_sample.txt` holds one
//! `HEX|KIND|...fields...` line per unique, CRC-valid DF17 frame pyModeS
//! accepted from that corpus.
//!
//! Track/heading angle is intentionally not compared: this crate doesn't
//! decode it yet (see `airborne_velocity.rs`, it needs `atan2`, which has no
//! clean `core`-only shortcut the way `NL(lat)` does for CPR).

use squitter::message::{Altitude, CprFormat};
use squitter::{AdsbMessage, decode_line};

const FIXTURES: &str = include_str!("fixtures/pymodes_sample.txt");

fn parse_opt<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.parse().ok()
}

#[test]
fn matches_pymodes_on_real_captured_frames() {
    let mut checked = 0usize;

    for line in FIXTURES.lines() {
        let mut parts = line.split('|');
        let hex = parts.next().unwrap();
        let kind = parts.next().unwrap();

        let msg = decode_line(hex).unwrap_or_else(|e| panic!("failed to decode {hex}: {e}"));

        match kind {
            "IDENT" => {
                let expected_callsign = parts.next().unwrap();
                let AdsbMessage::Identification(id) = msg else {
                    panic!("expected Identification for {hex}");
                };
                assert_eq!(
                    id.callsign.as_str(),
                    expected_callsign,
                    "callsign mismatch for {hex}"
                );
            }
            "APOS" => {
                let tc: u8 = parts.next().unwrap().parse().unwrap();
                let altitude: i32 = parts.next().unwrap().parse().unwrap();
                let cpr_format: u8 = parts.next().unwrap().parse().unwrap();
                let lat_cpr: u32 = parts.next().unwrap().parse().unwrap();
                let lon_cpr: u32 = parts.next().unwrap().parse().unwrap();

                let AdsbMessage::AirbornePosition(pos) = msg else {
                    panic!("expected AirbornePosition for {hex}");
                };
                assert_eq!(pos.type_code, tc, "type code mismatch for {hex}");
                assert_eq!(
                    pos.altitude,
                    Altitude::BarometricFeet(altitude),
                    "altitude mismatch for {hex}"
                );
                assert_eq!(
                    pos.cpr_format,
                    if cpr_format == 0 {
                        CprFormat::Even
                    } else {
                        CprFormat::Odd
                    },
                    "cpr format mismatch for {hex}"
                );
                assert_eq!(pos.lat_cpr, lat_cpr, "lat_cpr mismatch for {hex}");
                assert_eq!(pos.lon_cpr, lon_cpr, "lon_cpr mismatch for {hex}");
            }
            "VEL" => {
                let subtype: u8 = parts.next().unwrap().parse().unwrap();
                let gs: Option<f64> = parse_opt(parts.next().unwrap());
                let _track_or_heading: Option<f64> = parse_opt(parts.next().unwrap());
                let vr: Option<i32> = parse_opt(parts.next().unwrap());
                let gmb: Option<i32> = parse_opt(parts.next().unwrap());

                let AdsbMessage::AirborneVelocity(vel) = msg else {
                    panic!("expected AirborneVelocity for {hex}");
                };
                assert_eq!(vel.subtype, subtype, "subtype mismatch for {hex}");
                if let Some(expected_gs) = gs {
                    let actual_gs = vel
                        .ground_speed_knots()
                        .unwrap_or_else(|| panic!("missing ground speed for {hex}"));
                    assert!(
                        (actual_gs - expected_gs).abs() < 1.0,
                        "ground speed mismatch for {hex}: got {actual_gs}, expected {expected_gs}"
                    );
                }
                assert_eq!(
                    vel.vertical_rate_fpm, vr,
                    "vertical rate mismatch for {hex}"
                );
                assert_eq!(
                    vel.geo_minus_baro_feet, gmb,
                    "geo/baro diff mismatch for {hex}"
                );
            }
            other => panic!("unknown fixture kind {other}"),
        }
        checked += 1;
    }

    assert!(
        checked > 1000,
        "expected a large real-world corpus, only checked {checked}"
    );
}
