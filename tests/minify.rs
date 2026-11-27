#![cfg(feature = "minify")]

use rs_html::{MinifyBuilder, MinifyCfg, MinifyWarning};

#[test]
fn minifies_basic_html_content() {
    let out =
        rs_html::minify::minify_to_string("<div>  hello world  </div>", &MinifyCfg::default());
    assert_eq!(out, "<div>hello world</div>");
}

#[test]
fn minifies_inline_css_with_stylis() {
    let cfg = MinifyBuilder::new().minify_css(true).build();
    let out = rs_html::minify::minify_to_string("<style>.a { color: red; }</style>", &cfg);
    assert_eq!(out, "<style>.a{color:red}</style>");
}

#[test]
fn minifies_style_attributes_with_stylis() {
    let out = MinifyBuilder::new()
        .minify_css(true)
        .minify_to_string(r#"<div style="color: red"></div>"#);
    assert!(out.contains("style=color:red"));
}

#[test]
fn minifies_inline_javascript_with_js_crate() {
    let cfg = MinifyBuilder::new().minify_js(true).build();
    let input = "<script>console.log(1 + 2);</script>";
    let out = rs_html::minify::minify_to_string(input, &cfg);

    assert!(out.starts_with("<script>"));
    assert!(out.ends_with("</script>"));
    assert!(out.len() < input.len());
    assert!(!out.contains(" + "));
}

#[test]
fn minifies_module_scripts_with_js_module_mode() {
    let cfg = MinifyBuilder::new().minify_js(true).build();
    let input = r#"<script type="module">export const answer = 1 + 2;console.log(answer)</script>"#;
    let out = rs_html::minify::minify_to_string(input, &cfg);

    assert!(out.contains("<script type=module>"));
    assert!(out.contains("export"));
    assert!(out.ends_with("</script>"));
    assert!(out.len() < input.len());
}

#[test]
fn keeps_only_ssi_comments_when_configured() {
    let cfg = MinifyBuilder::new().keep_ssi_comments(true).build();
    let input = "<div><!--plain--><!--#include virtual=\"x\" --><span>x</span></div>";
    let out = rs_html::minify::minify_to_string(input, &cfg);

    assert_eq!(
        out,
        "<div><!--#include virtual=\"x\" --><span>x</span></div>"
    );
}

#[test]
fn keeps_all_comments_when_configured() {
    let cfg = MinifyBuilder::new().keep_comments(true).build();
    let input = "<div><!--plain--><!--#include virtual=\"x\" --><span>x</span></div>";
    let out = rs_html::minify::minify_to_string(input, &cfg);

    assert_eq!(
        out,
        "<div><!--plain--><!--#include virtual=\"x\" --><span>x</span></div>"
    );
}

#[test]
fn minifies_svg_style_attributes() {
    let cfg = MinifyBuilder::new().minify_css(true).build();
    let input = r#"<svg viewBox="0 0 10 10"><g style="stroke: red; fill: none"><path d="M0 0 L10 10"></path></g></svg>"#;
    let out = rs_html::minify::minify_to_string(input, &cfg);

    assert!(out.starts_with("<svg"));
    assert!(out.contains("style=stroke:red;fill:none"));
    assert!(out.contains("<path d=\"M0 0 L10 10\">"));
}

#[test]
fn collects_warning_for_invalid_inline_css_utf8() {
    let cfg = MinifyBuilder::new().minify_css(true).build();
    let out = rs_html::minify::minify_with_report(b"<style>\xFF</style>", &cfg);

    assert_eq!(out.warnings(), &[MinifyWarning::InlineCssInvalidUtf8]);
    assert_eq!(out.code(), b"<style>\xFF</style>");
}

#[test]
fn collects_warning_for_invalid_style_attribute_css_utf8() {
    let cfg = MinifyBuilder::new().minify_css(true).build();
    let out = rs_html::minify::minify_with_report(b"<div style=\"\xFF\"></div>", &cfg);

    assert_eq!(out.warnings().len(), 1);
    assert!(matches!(
        out.warnings()[0],
        MinifyWarning::StyleAttributeCssInvalidUtf8
    ));
}

#[test]
fn collects_warning_for_invalid_inline_js() {
    let cfg = MinifyBuilder::new().minify_js(true).build();
    let out = rs_html::minify::minify_with_report(b"<script>const =</script>", &cfg);

    assert_eq!(out.warnings().len(), 1);
    assert!(matches!(
        out.warnings()[0],
        MinifyWarning::InlineJsMinify { .. }
    ));
    assert_eq!(out.code(), b"<script>const =</script>");
}

#[test]
fn collects_warning_for_invalid_inline_module_js() {
    let cfg = MinifyBuilder::new().minify_js(true).build();
    let out =
        rs_html::minify::minify_with_report(b"<script type=module>export const =</script>", &cfg);

    assert_eq!(out.warnings().len(), 1);
    assert!(matches!(
        out.warnings()[0],
        MinifyWarning::InlineJsMinify { .. }
    ));
    assert_eq!(out.code(), b"<script type=module>export const =</script>");
    assert!(out.warnings()[0].to_string().contains("module"));
}
