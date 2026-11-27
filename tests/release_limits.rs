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
