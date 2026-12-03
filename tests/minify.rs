#![cfg(feature = "minify")]

use rs_html::{CssBrowsers, MinifyBuilder, MinifyCfg, MinifyWarning};

#[test]
fn empty_form_values_and_searchable_hidden_state_survive_minification() {
    for kind in ["checkbox", "radio"] {
        for checked in ["", " checked"] {
            let input = format!("<input type={kind} name=answer{checked}");
            let empty = MinifyBuilder::new().minify_to_string(&format!("{input} value=\"\">"));
            let missing = MinifyBuilder::new().minify_to_string(&format!("{input}>"));
            assert!(empty.contains(" value>"), "{empty}");
            assert!(!missing.contains(" value"), "{missing}");
        }
    }
    for state in ["until-found", "Until-Found"] {
        let html = format!("<div hidden={state}>text</div>");
        assert_eq!(MinifyBuilder::new().minify_to_string(&html), html);
    }
    assert_eq!(
        MinifyBuilder::new().minify_to_string("<div hidden>text</div>"),
        "<div hidden>text</div>"
    );
}

#[test]
fn default_inline_css_preserves_min_width_media_queries() {
    let html = "<style>@media (min-width: 600px) { .demo { color: red; } }</style>";
    let out = MinifyBuilder::new().minify_css(true).minify_to_string(html);
    assert_eq!(
        out,
        "<style>@media (min-width:600px){.demo{color:red}}</style>"
    );
}

#[test]
fn empty_browser_targets_use_the_same_compatible_default() {
    let html = "<style>@media (min-width: 600px) { .demo { color: red; } }</style>";
    let minifier = MinifyBuilder::new()
        .minify_css(true)
        .build_with_css_targets(CssBrowsers::default());
    assert_eq!(
        minifier.minify_to_string(html),
        "<style>@media (min-width:600px){.demo{color:red}}</style>"
    );
}

#[test]
fn media_range_syntax_depends_on_every_target_browser() {
    let html = "<style>@media (min-width: 600px) { .a { color: red } }</style>";
    for (minor, expected) in [(3, "min-width:600px"), (4, "width>=600px")] {
        let minifier = MinifyBuilder::new()
            .minify_css(true)
            .build_with_css_targets(CssBrowsers {
                safari: Some((16 << 16) | (minor << 8)),
                chrome: Some(120 << 16),
                ..Default::default()
            });
        assert_eq!(
            minifier.minify_to_string(html),
            format!("<style>@media ({expected}){{.a{{color:red}}}}</style>")
        );
    }
}

#[test]
fn ios_safari_target_lowers_an_already_compact_media_range() {
    let minifier = MinifyCfg {
        minify_css: true,
        ..Default::default()
    }
    .with_css_targets(CssBrowsers {
        ios_saf: Some((16 << 16) | (3 << 8)),
        ..Default::default()
    });
    let input = b"<style>@media (width>=600px){.a{color:red}}</style>";
    let output = minifier.minify(input);
    assert_eq!(
        output,
        b"<style>@media (min-width:600px){.a{color:red}}</style>"
    );
}

#[test]
fn browser_prefixes_apply_to_blocks_and_html_and_svg_style_attributes() {
    let html = r#"<style>.a{user-select:none}</style><div style="user-select:none"></div><svg><g style="user-select:none"></g></svg>"#;
    for (browsers, expected) in [
        (
            CssBrowsers {
                safari: Some((16 << 16) | (3 << 8)),
                ..Default::default()
            },
            3,
        ),
        (
            CssBrowsers {
                chrome: Some(120 << 16),
                ..Default::default()
            },
            0,
        ),
    ] {
        let output = MinifyBuilder::new()
            .minify_css(true)
            .build_with_css_targets(browsers)
            .minify_to_string(html);
        assert_eq!(
            output
                .matches("-webkit-user-select:none;user-select:none")
                .count(),
            expected,
            "{output}"
        );
        assert_eq!(
            output.matches("user-select:none").count(),
            expected + 3,
            "{output}"
        );
    }
}

#[test]
fn choosing_targets_keeps_css_minification_opt_in() {
    let html = "<style>@media (min-width: 600px) { .a { color: red } }</style>";
    let minifier = MinifyBuilder::new().build_with_css_targets(CssBrowsers {
        chrome: Some(120 << 16),
        ..Default::default()
    });
    assert_eq!(minifier.minify_to_string(html), html);
}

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
fn stylis_targets_and_module_reexports_work_in_the_same_document() {
    let targets = rs_stylis::Browsers {
        safari: Some((16 << 16) | (3 << 8)),
        ..Default::default()
    };
    let minifier = MinifyBuilder::new()
        .minify_css(true)
        .minify_js(true)
        .build_with_css_targets(targets);
    let output = minifier.minify_to_string(concat!(
        "<style>@media (width>=600px) { p { color: red } }</style>",
        r#"<script type="module">export { boot   as   start } from "./boot.js";</script>"#,
    ));

    assert!(output.contains("(min-width:600px)"), "{output}");
    assert!(output.contains("boot as start"), "{output}");
    assert!(output.contains("./boot.js"), "{output}");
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

#[test]
fn literal_entity_text_survives_minification_in_every_reference_context() {
    let joined = MinifyBuilder::new().minify_to_string("<div>&co<!--removed-->py;</div>");
    assert_eq!(rs_html::decode_html_entities(&joined), "<div>&copy;</div>");
    let literal = "&copy; &#169; &#xA9; &notit;";
    let escaped = rs_html::encode_text(literal);
    for optimal in [false, true] {
        for tag in ["div", "textarea", "title"] {
            let html = format!("<{tag}>{escaped}</{tag}>");
            let out = MinifyBuilder::new()
                .allow_optimal_entities(optimal)
                .minify_to_string(&html);
            let body = out
                .strip_prefix(&format!("<{tag}>"))
                .unwrap()
                .strip_suffix(&format!("</{tag}>"))
                .unwrap();
            assert_eq!(rs_html::decode_html_entities(body), literal);
        }
        let html = format!(r#"<div data-value="{escaped}"></div>"#);
        let out = MinifyBuilder::new()
            .allow_optimal_entities(optimal)
            .minify_to_string(&html);
        let attr = out
            .strip_prefix("<div data-value=")
            .unwrap()
            .strip_suffix("></div>")
            .unwrap();
        assert_eq!(
            rs_html::decode_html_entities_in_attribute(attr.trim_matches(['"', '\''])),
            literal
        );
    }
}

#[test]
fn inline_siblings_keep_their_word_separator() {
    for separator in [" ", " \n\t ", "<!-- editorial -->\n"] {
        let input =
            format!("<div><span>Hello</span>{separator}<custom-word>world</custom-word></div>");
        let out = MinifyBuilder::new().minify_to_string(&input);
        let visible = out
            .replace("<div>", "")
            .replace("</div>", "")
            .replace("<span>", "")
            .replace("</span>", "")
            .replace("<custom-word>", "")
            .replace("</custom-word>", "");
        assert_eq!(visible, "Hello world");
    }
}

#[test]
fn custom_element_names_survive_both_tag_scans() {
    for name in ["my-widget.v2", "my_widget-v2", "my-élève", "my-模式"] {
        let html = format!(r#"<{name} data-test="ok">yes</{name}><b>no</b>"#);
        assert_eq!(
            MinifyBuilder::new().minify_to_string(&html),
            format!("<{name} data-test=ok>yes</{name}><b>no</b>")
        );
    }
}

#[test]
fn mathml_handles_foreign_children_and_html_integration_points() {
    let html = r#"<math><mspace/><mi>x</mi><mtext><mglyph/><span title="a">word</span><br></mtext><annotation-xml encoding="TEXT/HTML"><input disabled="disabled"></annotation-xml></math><span>after</span>"#;
    assert_eq!(
        MinifyBuilder::new().minify_to_string(html),
        "<math><mspace/><mi>x</mi><mtext><mglyph/><span title=a>word</span><br></mtext><annotation-xml encoding=TEXT/HTML><input disabled></annotation-xml></math><span>after</span>"
    );
}

#[test]
fn viewport_minification_only_compacts_content() {
    let html = r#"<meta name="viewport" class="layout mobile" data-note="keep  this" content="width=device-width, initial-scale=1">"#;
    let out = MinifyBuilder::new().minify_to_string(html);
    assert!(out.contains(r#"class="layout mobile""#));
    assert!(out.contains(r#"data-note="keep  this""#));
    assert!(out.contains("width=device-width,initial-scale=1"));
}

#[test]
fn rcdata_preserves_case_of_literal_closing_tag_text() {
    for (tag, text) in [
        ("title", "</TiTle></TITLE>"),
        ("textarea", "</TEXTAREA></tExtArea>"),
    ] {
        for optimal in [false, true] {
            let html = format!("<{tag}>{}</{tag}>", rs_html::encode_text(text));
            let out = MinifyBuilder::new()
                .allow_optimal_entities(optimal)
                .minify_to_string(&html);
            let body = out
                .strip_prefix(&format!("<{tag}>"))
                .unwrap()
                .strip_suffix(&format!("</{tag}>"))
                .unwrap();
            assert_eq!(rs_html::decode_html_entities(body), text);
        }
    }
}

#[test]
fn duplicate_attributes_keep_the_first_value() {
    let out = MinifyBuilder::new()
        .keep_closing_tags(true)
        .minify_to_string("<p ID=first id=second iD=third>x</p>");
    assert_eq!(out, "<p id=first>x</p>");
}

#[test]
fn preserves_viewport_separators() {
    let out = MinifyBuilder::new().minify_to_string(r#"<meta name=viewport content=" width = device-width   initial-scale = 1 , maximum-scale=2 ">"#);
    assert!(
        out.contains("width=device-width initial-scale=1,maximum-scale=2"),
        "{out}"
    );
}

#[test]
fn referenced_cr_survives_html_preprocessing() {
    let min = MinifyBuilder::new();
    let out = min
        .minify_to_string("<div data-lines='a&#13;b'><textarea>a&#xD;b\r\nc\rd</textarea></div>");
    assert_eq!(out.matches("a&#13;b").count(), 2, "{out}");
    assert!(out.contains("b\nc\nd"));
    assert_eq!(MinifyBuilder::new().minify_to_string(&out), out);
}

#[test]
fn inherited_svg_text_spacing_survives() {
    for attr in ["xml:space='preserve'", "style='white-space:pre'"] {
        let html =
            format!("<svg><g {attr}><text> A   B <tspan> C   D </tspan> E </text></g></svg>");
        let out = MinifyBuilder::new().minify_to_string(&html);
        assert!(out.contains("> A   B <tspan> C   D </tspan> E <"), "{out}");
    }
}

#[test]
fn pre_newline_is_protected_only_when_newly_exposed() {
    let input = "<pre><!--note-->\nfirst</pre>";
    assert_eq!(
        MinifyBuilder::new().minify_to_string(input),
        "<pre>\n\nfirst</pre>"
    );
    assert_eq!(
        MinifyBuilder::new()
            .keep_comments(true)
            .minify_to_string(input),
        input
    );
    let plain = "<pre>\nfirst</pre>";
    assert_eq!(MinifyBuilder::new().minify_to_string(plain), plain);
}

#[test]
fn script_type_matching_ignores_ascii_case() {
    for kind in ["MODULE", "MoDuLe", "TEXT/JAVASCRIPT", "application/json"] {
        let input = format!("<script type='{kind}'>const =</script>");
        let cfg = MinifyBuilder::new().minify_js(true).build();
        let report = rs_html::minify::minify_with_report(input.as_bytes(), &cfg);
        assert_eq!(
            report.warnings().is_empty(),
            kind == "application/json",
            "{kind}"
        );
    }
}
