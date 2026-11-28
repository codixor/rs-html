use rs_html::{decode_script, decode_style, encode_script, encode_style};

#[test]
fn raw_text_encoding_recognizes_adjacent_delimiters() {
    for prefix in ["<", "<<", "<!"] {
        for tail in [">", "/>", " "] {
            let script = format!("{prefix}</ScRiPt{tail}");
            let style = format!("{prefix}</StYlE{tail}");
            let encoded_script = encode_script(&script);
            let encoded_style = encode_style(&style);
            assert!(encoded_script.contains(r"<\/ScRiPt"));
            assert!(encoded_style.contains(r"<\/StYlE"));
            assert_eq!(decode_script(&encoded_script), script);
            assert_eq!(decode_style(&encoded_style), style);
        }
    }
}

#[test]
fn quoted_helpers_serialize_raw_javascript_and_css_values() {
    use rs_html::{
        decode_script_double_quoted_text, decode_script_quoted_text,
        decode_script_single_quoted_text, decode_style_double_quoted_text,
        decode_style_quoted_text, decode_style_single_quoted_text,
        encode_script_double_quoted_text, encode_script_quoted_text,
        encode_script_single_quoted_text, encode_style_double_quoted_text,
        encode_style_quoted_text, encode_style_single_quoted_text,
    };

    let raw = "C:\\new\\\"'\r\nA\\</sTyLe></ScRiPt><!--";
    let js = r#"C:\\new\\\"\'\r\nA\\\x3c/sTyLe>\x3c/ScRiPt>\x3c!--"#;
    let css = r#"C:\\new\\\"\'\d \a A\\\3c /sTyLe>\3c /ScRiPt>\3c !--"#;
    assert_eq!(encode_script_quoted_text(raw), js);
    assert_eq!(encode_style_quoted_text(raw), css);
    assert_eq!(decode_script_quoted_text(js), raw);
    assert_eq!(decode_style_quoted_text(css), raw);
    assert_eq!(
        decode_script_single_quoted_text(&encode_script_single_quoted_text(raw)),
        raw
    );
    assert_eq!(
        decode_script_double_quoted_text(&encode_script_double_quoted_text(raw)),
        raw
    );
    assert_eq!(
        decode_style_single_quoted_text(&encode_style_single_quoted_text(raw)),
        raw
    );
    assert_eq!(
        decode_style_double_quoted_text(&encode_style_double_quoted_text(raw)),
        raw
    );
    assert_eq!(encode_style_quoted_text("\0"), "\u{fffd}");
    assert_eq!(
        decode_script_quoted_text(&encode_script_quoted_text("\0\u{2028}\u{2029}")),
        "\0\u{2028}\u{2029}"
    );
}
