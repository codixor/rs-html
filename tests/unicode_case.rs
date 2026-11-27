use rs_html::{UNICODE_CASE_FOLDINGS, lookup_unicode_case_folding};

#[test]
fn unicode_case_table_matches_expected_shape() {
    assert_eq!(UNICODE_CASE_FOLDINGS.len(), 1557);
}

#[test]
fn unicode_case_lookup_covers_key_foldings() {
    assert_eq!(lookup_unicode_case_folding('A'), Some("a"));
    assert_eq!(lookup_unicode_case_folding('\u{00DF}'), Some("ss"));
    assert_eq!(lookup_unicode_case_folding('\u{0130}'), Some("i\u{307}"));
    assert_eq!(lookup_unicode_case_folding('\u{0149}'), Some("\u{2bc}n"));
    assert_eq!(lookup_unicode_case_folding('a'), None);
}
