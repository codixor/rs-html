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
