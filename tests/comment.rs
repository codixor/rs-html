use pretty_assertions::assert_eq;
#[cfg(feature = "std")]
use rs_html::encode_comment_to_writer;
use rs_html::{encode_comment, encode_comment_to_string, encode_comment_to_vec};

#[test]
fn encode_comment_escapes_only_comment_sensitive_bytes() {
    assert_eq!(encode_comment(&"plain text"), "plain text");
    assert_eq!(encode_comment(&"&plain"), "&amp;plain");
    assert_eq!(encode_comment(&">plain"), "&gt;plain");
    assert_eq!(encode_comment(&"a>b"), "a>b");
    assert_eq!(encode_comment(&"a->b"), "a-&gt;b");
    assert_eq!(encode_comment(&"a!>b"), "a!&gt;b");
}

#[test]
fn encode_comment_writer_helpers_match_the_core_encoder() {
    let input = ">start-&middle!>tail";
    let expected = encode_comment(&input);

    let mut string_output = String::new();
    assert_eq!(
        encode_comment_to_string(input, &mut string_output),
        expected.as_ref()
    );

    let mut vec_output = Vec::new();
    assert_eq!(
        core::str::from_utf8(encode_comment_to_vec(input, &mut vec_output)).expect("utf8"),
        expected.as_ref()
    );
}

#[cfg(feature = "std")]
#[test]
fn encode_comment_to_writer_matches_the_core_encoder() {
    let input = ">comment-&text";
    let expected = encode_comment(&input);

    let mut output = Vec::new();
    encode_comment_to_writer(input, &mut output).expect("writer should encode");
    assert_eq!(String::from_utf8(output).expect("utf8"), expected);
}
