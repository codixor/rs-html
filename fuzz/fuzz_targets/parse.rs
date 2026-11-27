#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let _ = rs_html::minify(bytes, &Default::default());
    if let Ok(text) = std::str::from_utf8(bytes) {
        let _ = rs_html::decode_html_entities(text);
        let _ = rs_html::encode_text(text);
    }
});
