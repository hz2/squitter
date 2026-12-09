//! Browser demo for squitter. The page writes a line into the input buffer,
//! calls [`decode`], and reads the result text back out of the output buffer.
//! No wasm-bindgen: three exports and a few lines of JavaScript.

use core::fmt::Write;
use std::cell::RefCell;

const INPUT_CAP: usize = 256;

thread_local! {
    static INPUT: RefCell<[u8; INPUT_CAP]> = const { RefCell::new([0; INPUT_CAP]) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Returns the address of the input buffer the page writes a line into.
#[unsafe(no_mangle)]
pub extern "C" fn input_ptr() -> *mut u8 {
    INPUT.with(|b| b.borrow_mut().as_mut_ptr())
}

/// Decodes the first `len` bytes of the input buffer and returns the length
/// of the result text, which [`output_ptr`] points at.
#[unsafe(no_mangle)]
pub extern "C" fn decode(len: usize) -> usize {
    let text = INPUT.with(|b| {
        let b = b.borrow();
        let line = core::str::from_utf8(&b[..len.min(INPUT_CAP)]).unwrap_or("");
        render(line.trim())
    });
    OUTPUT.with(|o| {
        *o.borrow_mut() = text;
        o.borrow().len()
    })
}

/// Returns the address of the last result text.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

fn render(line: &str) -> String {
    let mut out = String::new();
    match squitter::Frame::parse(line) {
        Err(e) => {
            let _ = write!(out, "frame error: {e:?}");
        }
        Ok(frame) => {
            let _ = writeln!(out, "icao address: {:06X}", frame.icao_address());
            let _ = writeln!(out, "capability:   {}", frame.capability());
            match frame.decode_message() {
                Ok(msg) => {
                    let _ = write!(out, "{}\n--- decoded fields ---\n{msg:#?}", summary(&msg));
                }
                Err(e) => {
                    let _ = write!(out, "message error: {e:?}");
                }
            }
        }
    }
    out
}

// one plain-language line per message, in everyday units
fn summary(msg: &squitter::AdsbMessage) -> String {
    use squitter::AdsbMessage as M;
    use squitter::message::{Altitude, VelocityData};
    match msg {
        M::Identification(id) => format!("callsign {}", id.callsign),
        M::AirbornePosition(p) => {
            let alt = match p.altitude {
                Altitude::BarometricFeet(ft) => format!("{ft} ft (barometric)"),
                Altitude::GnssMeters(m) => format!("{m} m (GNSS)"),
                Altitude::Gillham(raw) => format!("Gillham-coded altitude {raw}"),
                Altitude::NotAvailable => "altitude not available".to_string(),
            };
            format!(
                "{alt}; latitude and longitude need an even and an odd frame (CPR), so one frame cannot give them"
            )
        }
        M::AirborneVelocity(v) => {
            let vs = v
                .vertical_rate_fpm
                .map_or(String::new(), |r| format!(", vertical rate {r} ft/min"));
            match v.velocity {
                VelocityData::GroundSpeed {
                    east_west_knots: Some(ew),
                    north_south_knots: Some(ns),
                } => {
                    let track = f64::from(ew)
                        .atan2(f64::from(ns))
                        .to_degrees()
                        .rem_euclid(360.0);
                    let gs = v.ground_speed_knots().unwrap_or_default();
                    format!("ground speed {gs:.0} kt, track {track:.1} deg{vs}")
                }
                VelocityData::AirSpeed {
                    heading_degrees,
                    airspeed_knots,
                    ..
                } => {
                    let h = heading_degrees
                        .map_or("heading n/a".to_string(), |h| format!("heading {h:.1} deg"));
                    let a = airspeed_knots
                        .map_or("airspeed n/a".to_string(), |a| format!("airspeed {a} kt"));
                    format!("{a}, {h}{vs}")
                }
                VelocityData::GroundSpeed { .. } => format!("ground speed not available{vs}"),
            }
        }
        M::SurfacePosition(_) => {
            "surface position (on the ground); see the fields below".to_string()
        }
        // the enum is non_exhaustive
        other => format!(
            "{}",
            format!("{other:?}").split('(').next().unwrap_or_default()
        ),
    }
}
