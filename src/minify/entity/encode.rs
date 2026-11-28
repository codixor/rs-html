use crate::decode::html_entity::{MAX_NAMED_ENTITY_NAME_LEN, NAMED_ENTITIES, parse_html_entity};
use aho_corasick::AhoCorasick;
use aho_corasick::AhoCorasickBuilder;
use aho_corasick::MatchKind;
use once_cell::sync::Lazy;

static SHORTER_ENCODED_ENTITIES_ENCODED: &[&[u8]] = &[b"&nGt;", b"&nLt;"];
static SHORTER_ENCODED_ENTITIES_DECODED: &[&[u8]] = &[
    &[226, 137, 171, 226, 131, 146],
    &[226, 137, 170, 226, 131, 146],
];

static SHORTER_ENCODED_ENTITIES_ENCODED_SEARCHER: Lazy<AhoCorasick> = Lazy::new(|| {
    AhoCorasickBuilder::new()
        .match_kind(MatchKind::LeftmostLongest)
        .build(SHORTER_ENCODED_ENTITIES_DECODED)
        .unwrap()
});

fn could_continue_in_next_text_node(name: &[u8]) -> bool {
    if matches!(name, b"" | b"#" | b"#x" | b"#X") {
        return true;
    }
    if name.len() > MAX_NAMED_ENTITY_NAME_LEN || !name.iter().all(u8::is_ascii_alphanumeric) {
        return false;
    }
    let idx = NAMED_ENTITIES.partition_point(|(candidate, _)| *candidate < name);
    NAMED_ENTITIES
        .get(idx)
        .is_some_and(|(candidate, _)| candidate.starts_with(name))
}

pub fn encode_entities(code: &[u8], in_attr_val: bool) -> Vec<u8> {
    let mut res = Vec::with_capacity(code.len());
    let mut start = 0;
    for amp in memchr::memchr_iter(b'&', code) {
        if parse_html_entity(&code[amp..], in_attr_val).is_some()
            || (!in_attr_val && could_continue_in_next_text_node(&code[amp + 1..]))
        {
            res.extend_from_slice(&code[start..amp]);
            res.extend_from_slice(b"&amp;");
            start = amp + 1;
        }
    }
    res.extend_from_slice(&code[start..]);
    SHORTER_ENCODED_ENTITIES_ENCODED_SEARCHER
        .replace_all_bytes(&res, SHORTER_ENCODED_ENTITIES_ENCODED)
}
