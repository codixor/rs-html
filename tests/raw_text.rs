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
    assert_eq!(
        decode_script_quoted_text(r"<\/ScRiPt><\!--"),
        "</ScRiPt><!--"
    );
    assert_eq!(decode_style_quoted_text(r"<\/StYlE>"), "</StYlE>");
    assert_eq!(decode_style_quoted_text(r"<\/path<\!"), r"<\/path<\!");
    assert_eq!(encode_style_quoted_text("\0"), "\u{fffd}");
    assert_eq!(
        decode_script_quoted_text(&encode_script_quoted_text("\0\u{2028}\u{2029}")),
        "\0\u{2028}\u{2029}"
    );
}

#[test]
fn quoted_output_adapters_emit_identical_values() {
    use rs_html::{
        decode_style_single_quoted_text_to_string, decode_style_single_quoted_text_to_vec,
        encode_script_double_quoted_text_to_string, encode_script_double_quoted_text_to_vec,
    };
    let raw = "\\\"'\n<";
    let js = r#"\\\"'\n\x3c"#;
    let css = r#"\\"\'\a \3c "#;
    assert_eq!(
        encode_script_double_quoted_text_to_string(raw, &mut String::from("prefix")),
        js
    );
    assert_eq!(
        encode_script_double_quoted_text_to_vec(raw, &mut vec![1]),
        js.as_bytes()
    );
    assert_eq!(
        decode_style_single_quoted_text_to_string(css, &mut String::from("prefix")),
        raw
    );
    assert_eq!(
        decode_style_single_quoted_text_to_vec(css, &mut vec![1]),
        raw.as_bytes()
    );
    #[cfg(feature = "std")]
    {
        let mut bytes = Vec::new();
        rs_html::encode_script_double_quoted_text_to_writer(raw, &mut bytes).unwrap();
        assert_eq!(bytes, js.as_bytes());
        bytes.clear();
        rs_html::decode_style_single_quoted_text_to_writer(css, &mut bytes).unwrap();
        assert_eq!(bytes, raw.as_bytes());
    }
}
