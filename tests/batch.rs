#![cfg(feature = "rayon")]

use pretty_assertions::assert_eq;
use rs_html::{
    decode_html_entities, decode_html_entities_in_attribute,
    decode_html_entities_in_attribute_many, decode_html_entities_many, encode_comment,
    encode_comment_many, encode_quoted_attribute, encode_quoted_attribute_many, encode_text,
    encode_text_many,
};

#[test]
fn parallel_decode_helpers_match_single_item_behavior() {
    let inputs = ["Fish &amp; Chips", "&amp=token", "10 &lt; 20", "plain"];

    assert_eq!(
        decode_html_entities_many(&inputs),
        inputs.iter().map(decode_html_entities).collect::<Vec<_>>()
    );
    assert_eq!(
        decode_html_entities_in_attribute_many(&inputs),
        inputs
            .iter()
            .map(decode_html_entities_in_attribute)
            .collect::<Vec<_>>()
    );
}

#[test]
fn parallel_encode_helpers_match_single_item_behavior() {
    let inputs = ["a < b", "\"quoted\" & raw", "plain text", "<!--&-->"];

    assert_eq!(
        encode_text_many(&inputs),
        inputs.iter().map(encode_text).collect::<Vec<_>>()
    );
    assert_eq!(
        encode_quoted_attribute_many(&inputs),
        inputs
            .iter()
            .map(encode_quoted_attribute)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        encode_comment_many(&inputs),
        inputs.iter().map(encode_comment).collect::<Vec<_>>()
    );
}
