use indoc::indoc;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use std::{fs, path::PathBuf};

#[cfg(feature = "std")]
use rs_html::decode_html_entities_in_attribute_to_writer;
#[cfg(feature = "std")]
use rs_html::decode_html_entities_to_writer;
use rs_html::{
    decode_html_entities, decode_html_entities_in_attribute,
    decode_html_entities_in_attribute_to_string, decode_html_entities_in_attribute_to_vec,
    decode_html_entities_to_string, decode_html_entities_to_vec,
};

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    #[cfg(feature = "std")]
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        fs::create_dir_all(path.parent().expect("golden dir")).expect("golden dir should build");
        fs::write(&path, actual).expect("golden should write");
    }
    let expected = fs::read_to_string(&path).expect("golden should exist");
    #[cfg(not(feature = "std"))]
    let expected: String = expected
        .split_inclusive('\n')
        .filter(|line| {
            !line
                .split_once('=')
                .is_some_and(|(label, _)| label.ends_with(".writer"))
        })
        .collect();
    assert_eq!(actual, expected, "golden mismatch for {name}");
}

#[test]
fn decode_html_entities_matches_the_production_golden() {
    let mut lines = Vec::new();
    for (label, input) in [
        ("named_semicolon", "rock &amp; roll"),
        ("named_no_semicolon", "rock &amp roll"),
        ("windows_1252_decimal", "&#128;"),
        ("windows_1252_hex", "&#x80;"),
        ("null_replacement", "&#0;"),
        ("surrogate_replacement", "&#xD800;"),
        ("too_large_replacement", "&#x110000;"),
        ("unknown_named", "&doesnotexist;"),
        ("numeric_no_semicolon", "&#169 copyright"),
    ] {
        let decoded = decode_html_entities(&input);
        lines.push(format!("{label}={decoded}"));

        let mut string_output = String::new();
        let string_decoded = decode_html_entities_to_string(input, &mut string_output);
        lines.push(format!("{label}.string={string_decoded}"));

        let mut vec_output = Vec::new();
        let vec_decoded = core::str::from_utf8(decode_html_entities_to_vec(input, &mut vec_output))
            .expect("utf8 output");
        lines.push(format!("{label}.vec={vec_decoded}"));

        #[cfg(feature = "std")]
        {
            let mut writer_output = Vec::new();
            decode_html_entities_to_writer(input, &mut writer_output).expect("writer decode");
            let writer_decoded = String::from_utf8(writer_output).expect("utf8 output");
            lines.push(format!("{label}.writer={writer_decoded}"));
        }
    }

    let mut actual = lines.join("\n");
    actual.push('\n');
    assert_golden("decode_surface.txt", &actual);
}

#[test]
fn decode_html_entities_in_attribute_matches_the_production_golden() {
    let mut lines = Vec::new();
    for (label, input) in [
        ("attribute_equal_guard", "&amp=roll"),
        ("attribute_semicolon", "&amp;=roll"),
        ("attribute_prefix_guard", "&nbspx"),
        ("attribute_numeric", "&#169 copyright"),
        ("attribute_windows_1252", "&#128;"),
    ] {
        let decoded = decode_html_entities_in_attribute(&input);
        lines.push(format!("{label}={decoded}"));

        let mut string_output = String::new();
        let string_decoded = decode_html_entities_in_attribute_to_string(input, &mut string_output);
        lines.push(format!("{label}.string={string_decoded}"));

        let mut vec_output = Vec::new();
        let vec_decoded = core::str::from_utf8(decode_html_entities_in_attribute_to_vec(
            input,
            &mut vec_output,
        ))
        .expect("utf8 output");
        lines.push(format!("{label}.vec={vec_decoded}"));

        #[cfg(feature = "std")]
        {
            let mut writer_output = Vec::new();
            decode_html_entities_in_attribute_to_writer(input, &mut writer_output)
                .expect("writer decode");
            let writer_decoded = String::from_utf8(writer_output).expect("utf8 output");
            lines.push(format!("{label}.writer={writer_decoded}"));
        }
    }

    let mut actual = lines.join("\n");
    actual.push('\n');
    assert_golden("decode_attribute_surface.txt", &actual);
}

#[test]
fn decode_html_entities_handles_multiline_input() {
    let input = indoc! {"
        &lt;section&gt;
          fish &amp; chips
        &lt;/section&gt;
    "};
    let expected = indoc! {"
        <section>
          fish & chips
        </section>
    "};

    let decoded = decode_html_entities(input);
    assert_eq!(decoded, expected);

    let contains_text = predicate::str::contains("fish & chips");
    let starts_with_tag = predicate::str::starts_with("<section>");
    assert!(contains_text.eval(decoded.as_ref()));
    assert!(starts_with_tag.eval(decoded.as_ref()));
}

#[test]
fn legacy_prefixes_follow_text_and_attribute_tokenizer_rules() {
    use rs_html::{decode_html_entities, decode_html_entities_in_attribute};
    assert_eq!(
        decode_html_entities("&notit; &notin; &ampx; &not="),
        "¬it; ∉ &x; ¬="
    );
    assert_eq!(
        decode_html_entities_in_attribute("&notit; &notin; &ampx; &not= &not!"),
        "&notit; ∉ &ampx; &not= ¬!"
    );
}

#[test]
fn quoted_attribute_encoders_preserve_dense_and_sparse_matches() {
    use rs_html::{
        encode_double_quoted_attribute, encode_quoted_attribute, encode_single_quoted_attribute,
    };
    let long_query = "&".repeat(65_536);
    let expected = "&amp;".repeat(65_536);
    assert_eq!(encode_double_quoted_attribute(&long_query), expected);
    assert_eq!(encode_single_quoted_attribute(&long_query), expected);
    assert_eq!(encode_quoted_attribute(&long_query), expected);
    let trailing_quotes = format!("{}\"<&", "'".repeat(8192));
    assert_eq!(
        decode_html_entities_in_attribute(&encode_quoted_attribute(&trailing_quotes)),
        trailing_quotes
    );
}
