#![no_main]
// any 14 bytes, parity recomputed so every frame reaches the message decoder
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(bytes) = <[u8; 14]>::try_from(data) {
        let _ = squitter::Frame::from_data(bytes).decode_message();
    }
});
