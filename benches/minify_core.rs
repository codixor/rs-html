#[cfg(not(feature = "minify"))]
compile_error!("minify_core bench requires the `minify` feature");

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use indoc::indoc;
use rs_html::{MinifyBuilder, MinifyCfg};
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Sample {
    name: &'static str,
    html: &'static str,
    cfg: fn() -> MinifyCfg,
}

fn plain_cfg() -> MinifyCfg {
    MinifyCfg::default()
}

fn css_cfg() -> MinifyCfg {
    MinifyBuilder::new().minify_css(true).build()
}

fn js_cfg() -> MinifyCfg {
    MinifyBuilder::new().minify_js(true).build()
}

fn doctype_cfg() -> MinifyCfg {
    MinifyBuilder::new().minify_doctype(true).build()
}

fn css_js_doctype_cfg() -> MinifyCfg {
    MinifyBuilder::new()
        .minify_css(true)
        .minify_js(true)
        .minify_doctype(true)
        .build()
}

fn template_cfg() -> MinifyCfg {
    MinifyBuilder::new()
        .preserve_brace_template_syntax(true)
        .preserve_chevron_percent_template_syntax(true)
        .build()
}

const SAMPLES: [Sample; 8] = [
    Sample {
        name: "plain_html",
        html: indoc! {r#"
            <div class="hero">
              hello <span> world </span>
            </div>
        "#},
        cfg: plain_cfg,
    },
    Sample {
        name: "inline_css",
        html: indoc! {r#"
            <style>
              .card {
                color: red;
                margin: 0 0 0 0;
              }
            </style>
            <div style="color: red; margin: 0 0 0 0"></div>
        "#},
        cfg: css_cfg,
    },
    Sample {
        name: "inline_js",
        html: indoc! {r"
            <script>
              function add(a, b) {
                return a + b;
              }
              console.log(add(1, 2));
            </script>
        "},
        cfg: js_cfg,
    },
    Sample {
        name: "entity_heavy",
        html: indoc! {r#"
            <div title="rock &amp; roll &#169;">
              5 &lt; 7 &amp;&amp; 8 &gt; 3 &amp; &#169;
            </div>
        "#},
        cfg: plain_cfg,
    },
    Sample {
        name: "whitespace_heavy",
        html: indoc! {r"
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
        "},
        cfg: doctype_cfg,
    },
    Sample {
        name: "mixed_app",
        html: indoc! {r#"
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
        "#},
        cfg: css_js_doctype_cfg,
    },
    Sample {
        name: "svg_fragment",
        html: indoc! {r#"
            <svg viewBox="0 0 10 10">
              <g style="stroke: red; fill: none">
                <path d="M0 0 L10 10"></path>
                <path d="M10 0 L0 10"></path>
              </g>
            </svg>
        "#},
        cfg: css_cfg,
    },
    Sample {
        name: "template_preserved",
        html: indoc! {r"
            <div>
              {{ user.name }}
              <% if user %>
                <span> active </span>
              <% end %>
            </div>
        "},
        cfg: template_cfg,
    },
];

const REPORT_SAMPLES: [Sample; 2] = [
    Sample {
        name: "invalid_inline_js",
        html: "<script>const =</script>",
        cfg: js_cfg,
    },
    Sample {
        name: "invalid_style_attr_css",
        html: r#"<div style='content:"unterminated'></div>"#,
        cfg: css_cfg,
    },
];

fn bench_minify(c: &mut Criterion) {
    let mut group = c.benchmark_group("html_minify");

    for sample in SAMPLES {
        let cfg = (sample.cfg)();
        group.throughput(Throughput::Bytes(sample.html.len() as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(sample.name),
            &sample,
            |b, sample| {
                b.iter(|| {
                    black_box(rs_html::minify::minify(
                        black_box(sample.html.as_bytes()),
                        black_box(&cfg),
                    ))
                });
            },
        );
    }

    group.finish();
}

fn bench_minify_with_report(c: &mut Criterion) {
    let mut group = c.benchmark_group("html_minify_with_report");

    for sample in REPORT_SAMPLES {
        let cfg = (sample.cfg)();
        group.throughput(Throughput::Bytes(sample.html.len() as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(sample.name),
            &sample,
            |b, sample| {
                b.iter(|| {
                    let output = rs_html::minify::minify_with_report(
                        black_box(sample.html.as_bytes()),
                        black_box(&cfg),
                    );
                    black_box(output.code().len() + output.warnings().len())
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_minify, bench_minify_with_report);
criterion_main!(benches);
