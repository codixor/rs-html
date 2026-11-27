#![cfg(feature = "minify")]

#[test]
fn deep_document_is_returned_intact_with_a_warning() {
    let input = format!("{}text{}", "<span>".repeat(65), "</span>".repeat(65));
    let result = rs_html::minify_with_report(input.as_bytes(), &rs_html::MinifyCfg::default());
    assert_eq!(result.code(), input.as_bytes());
    assert!(matches!(
        result.warnings(),
        [rs_html::MinifyWarning::NestingLimit]
    ));
    let mut output = Vec::new();
    let error = rs_html::canonicalize(&mut output, input.as_bytes()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(output.len(), 0);
}

#[test]
fn raw_text_closes_only_at_the_matching_name() {
    for element in ["title", "textarea", "script", "style"] {
        let html = format!("<{element}>one</{element}extra>two</{element}><p>after</p>");
        let output = rs_html::minify_to_string(&html, &rs_html::MinifyCfg::default());
        assert!(
            output.contains("extra") && output.contains("two"),
            "{element}: {output}"
        );
        assert!(output.contains("after"), "{element}: {output}");
    }
}
