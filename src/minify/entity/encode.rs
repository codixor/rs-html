use crate::decode::html_entity::NAMED_ENTITIES;
use crate::decode::html_entity::parse_html_entity;
use aho_corasick::AhoCorasick;
use aho_corasick::AhoCorasickBuilder;
use aho_corasick::MatchKind;
use memchr::memchr;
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

enum EntityPrefixMatch {
    Found(usize),
    Partial(usize),
}

fn has_named_entity_prefix(prefix: &[u8]) -> bool {
    let index = NAMED_ENTITIES.partition_point(|(name, _)| *name < prefix);
    NAMED_ENTITIES
        .get(index)
        .is_some_and(|(name, _)| name.starts_with(prefix))
}

fn classify_entity_prefix(code: &[u8], in_attr_val: bool) -> EntityPrefixMatch {
    if let Some((read_len, _)) = parse_html_entity(code, in_attr_val) {
        return EntityPrefixMatch::Found(read_len);
    }

    if !code.starts_with(b"&") {
        return EntityPrefixMatch::Partial(0);
    }

    if code.get(1) == Some(&b'#') {
        let mut reached = 2;
        if matches!(code.get(2), Some(b'x' | b'X')) {
            reached = 3;
            while matches!(
                code.get(reached),
                Some(b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')
            ) {
                reached += 1;
            }
            return EntityPrefixMatch::Partial(reached);
        }

        while matches!(code.get(reached), Some(b'0'..=b'9')) {
            reached += 1;
        }
        return EntityPrefixMatch::Partial(reached);
    }

    let mut reached = 1usize;
    let mut index = 1usize;
    while matches!(code.get(index), Some(byte) if byte.is_ascii_alphanumeric()) {
        if has_named_entity_prefix(&code[1..=index]) {
            reached = index + 1;
            index += 1;
        } else {
            break;
        }
    }
    EntityPrefixMatch::Partial(reached)
}

pub fn encode_entities(
    mut code: &[u8],
    in_attr_val: bool,
    _must_end_with_semicolon: bool,
) -> Vec<u8> {
    let mut res = Vec::<u8>::new();
    while !code.is_empty() {
        let (before, matched) = match memchr(b'&', code) {
            None => (code.len(), false),
            Some(n) => (n, true),
        };
        res.extend_from_slice(&code[..before]);
        code = &code[before..];
        if matched {
            match classify_entity_prefix(code, in_attr_val) {
                EntityPrefixMatch::Found(read_len) | EntityPrefixMatch::Partial(read_len) => {
                    res.extend_from_slice(&code[..read_len]);
                    code = &code[read_len..];
                }
            }
        }
    }
    SHORTER_ENCODED_ENTITIES_ENCODED_SEARCHER
        .replace_all_bytes(&res, SHORTER_ENCODED_ENTITIES_ENCODED)
}
