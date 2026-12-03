use crate::decode::html_entity::parse_html_entity;
use memchr::memchr;

pub fn decode_entities(mut code: &[u8], in_attr_val: bool) -> Vec<u8> {
    let mut res = Vec::<u8>::new();
    while !code.is_empty() {
        let (before, matched) = match memchr(b'&', code) {
            None => (code.len(), false),
            Some(n) => (n, true),
        };
        // HTML normalizes physical line endings before expanding references.
        let mut raw = &code[..before];
        while let Some(i) = memchr(b'\r', raw) {
            res.extend_from_slice(&raw[..i]);
            res.push(b'\n');
            raw = &raw[i + 1..];
            raw = raw.strip_prefix(b"\n").unwrap_or(raw);
        }
        res.extend_from_slice(raw);
        code = &code[before..];
        if matched {
            if let Some((read_len, decoded)) = parse_html_entity(code, in_attr_val) {
                decoded.push_to_vec(&mut res);
                code = &code[read_len..];
            } else {
                res.push(b'&');
                code = &code[1..];
            }
        }
    }
    res
}
