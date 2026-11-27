#![cfg(feature = "minify")]

use indoc::indoc;
use pretty_assertions::assert_eq;
use rs_html::MinifyBuilder;
use std::{fs, path::PathBuf};

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        fs::create_dir_all(path.parent().expect("golden dir")).expect("golden dir should build");
        fs::write(&path, actual).expect("golden should write");
    }
    let expected = fs::read_to_string(&path).expect("golden should exist");
    assert_eq!(actual, expected, "golden mismatch for {name}");
}

#[test]
fn minify_basic_html_matches_golden() {
    let input = indoc! {r#"
        <div class="hero">
          hello <span> world </span>
        </div>
    "#};

    let actual = rs_html::minify::minify_to_string(input, &rs_html::MinifyCfg::default());
    assert_golden("minify_basic.html", &actual);
}

#[test]
fn minify_inline_css_matches_golden() {
    let input = indoc! {r#"
        <style>
          .card {
            color: red;
            margin: 0 0 0 0;
          }
        </style>
        <div style="color: red; margin: 0 0 0 0"></div>
    "#};

    let actual = MinifyBuilder::new()
        .minify_css(true)
        .minify_to_string(input);
    assert_golden("minify_inline_css.html", &actual);
}

#[test]
fn minify_inline_js_matches_golden() {
    let input = indoc! {r"
        <script>
          function add(a, b) {
            return a + b;
          }
          console.log(add(1, 2));
        </script>
    "};

    let actual = MinifyBuilder::new().minify_js(true).minify_to_string(input);
    assert_golden("minify_inline_js.html", &actual);
}

#[test]
fn minify_entity_heavy_content_matches_golden() {
    let input = indoc! {r#"
        <div title="rock &amp; roll &#169;">
          5 &lt; 7 &amp;&amp; 8 &gt; 3 &amp; &#169;
        </div>
    "#};

    let actual = rs_html::minify::minify_to_string(input, &rs_html::MinifyCfg::default());
    assert_golden("minify_entity_heavy.html", &actual);
}

#[test]
fn minify_whitespace_and_optional_tags_matches_golden() {
    let input = indoc! {r"
        <!doctype html>
        <html>
          <head>
            <title>  Hello  </title>
          </head>
          <body>
            <ul>
              <li> one </li>
              <li> two </li>
            </ul>
          </body>
        </html>
    "};

    let actual = MinifyBuilder::new()
        .minify_doctype(true)
        .minify_to_string(input);
    assert_golden("minify_whitespace_optional_tags.html", &actual);
}

#[test]
fn minify_template_preservation_matches_golden() {
    let input = indoc! {r"
        <div>
          {{ user.name }}
          <% if user %>
            <span> active </span>
          <% end %>
        </div>
    "};

    let actual = MinifyBuilder::new()
        .preserve_brace_template_syntax(true)
        .preserve_chevron_percent_template_syntax(true)
        .minify_to_string(input);
    assert_golden("minify_template_preserved.html", &actual);
}

#[test]
fn minify_mixed_app_matches_golden() {
    let input = indoc! {r#"
        <!doctype html>
        <html>
          <head>
            <!-- build:remove -->
            <style>
              .app, .app > .item {
                color: red;
                margin: 0 0 0 0;
              }
            </style>
            <script type="module">
              export function boot() {
                console.log("boot", 1 + 2);
              }
              boot();
            </script>
          </head>
          <body>
            <main class="app" style="margin: 0 0 0 0; color: red">
              <section class="item"> Hello <span> world </span> </section>
            </main>
          </body>
        </html>
    "#};

    let actual = MinifyBuilder::new()
        .minify_css(true)
        .minify_js(true)
        .minify_doctype(true)
        .minify_to_string(input);
    assert_golden("minify_mixed_app.html", &actual);
}

#[test]
fn minify_svg_fragment_matches_golden() {
    let input = indoc! {r#"
        <svg viewBox="0 0 10 10">
          <g style="stroke: red; fill: none">
            <path d="M0 0 L10 10"></path>
            <path d="M10 0 L0 10"></path>
          </g>
        </svg>
    "#};

    let actual = MinifyBuilder::new()
        .minify_css(true)
        .minify_to_string(input);
    assert_golden("minify_svg_fragment.html", &actual);
}
