#![no_main]

use isni::Isni;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = Isni::new(data);
});
