# rs-html

Context-aware HTML encoding and entity decoding with `no_std` support, plus an
optional root-owned HTML minifier.

This crate focuses on HTML string processing rather than general document
manipulation. It provides specialized helpers for the common contexts where raw
text must be encoded safely or HTML entities must be decoded back into plain
text. With the optional `minify` feature enabled, it also exposes a builder-first
HTML minification API under `rs_html::minify`, routing inline CSS through `rs-stylis`
and inline JavaScript through `rs-js`.

Requires Rust 1.100 or later. Install with `cargo add rs-html`. HTML minification preserves the original input when nesting exceeds 64 elements. `minify_with_report` exposes that condition as a warning. Use a sanitizer when accepting untrusted markup.

## What it covers

- Text-node encoding such as `a > b` -> `a &gt; b`
- Attribute encoding for quoted and unquoted values
- Script, style, and comment encoding helpers
- Named and numeric HTML entity decoding
- `Cow<str>`, `Vec<u8>`, `String`, and `Write`-based APIs
- `no_std` support when default features are disabled
- Optional HTML minification via `rs_html::minify`
- Optional head metadata rendering via `rs_html::head`

## Quick start

```rust
assert_eq!("a &gt; b &amp;&amp; a &lt; c", rs_html::encode_text("a > b && a < c"));
assert_eq!("Hello world!", rs_html::decode_html_entities("Hello&#x20;world&#x21;"));
```

When you need to build output incrementally, use the `*_to_string`, `*_to_vec`,
or `*_to_writer` variants:

```rust
let mut out = String::from("<input value=");
assert_eq!(
    "Hello&#x20;world&#x21;",
    rs_html::encode_unquoted_attribute_to_string("Hello world!", &mut out)
);
out.push('>');

assert_eq!("<input value=Hello&#x20;world&#x21;>", out);
```

Use the attribute-aware decoder when browser attribute parsing rules matter:

```rust
assert_eq!("&amp=token", rs_html::decode_html_entities_in_attribute("&amp=token"));
```

Enable the `minify` feature when you want the root HTML minifier:

```rust
# #[cfg(feature = "minify")] {
use rs_html::MinifyBuilder;

let out = MinifyBuilder::new()
    .minify_css(true)
    .minify_js(true)
    .minify_to_string(
        r#"<style>.a { color: red; }</style><script>console.log(1 + 2);</script>"#,
    );

assert!(out.contains(".a{color:red}"));
assert!(out.contains("console.log("));
# }
```

In `rs-html` 0.4, the optional `minify` feature uses `rs-js` 0.2 and
`rs-stylis` 0.3. If you pass `rs_stylis::Browsers` directly, update your
Stylis dependency to 0.3. You can also use `rs_html::CssBrowsers` without
depending on Stylis directly.

With CSS minification enabled, the default preserves traditional media queries
such as `(min-width: 600px)` for browsers including Safari 16.3. Set minimum
browser versions to control CSS syntax and vendor prefixes in both `<style>`
blocks and `style` attributes. Explicit targets apply even when the compatible
CSS is longer.

```rust
# #[cfg(feature = "minify")] {
use rs_html::{CssBrowsers, MinifyBuilder};

let minifier = MinifyBuilder::new().minify_css(true).build_with_css_targets(CssBrowsers {
    safari: Some((16 << 16) | (3 << 8)), // Safari 16.3.0
    ..Default::default()
});
let html = "<style>@media (width>=600px){p{color:red}}</style>";
assert_eq!(minifier.minify_to_string(html), "<style>@media (min-width:600px){p{color:red}}</style>");
# }
```

Enable the `head` feature when you want builder-first `<head>` metadata
rendering for SEO and social tags:

```rust
# #[cfg(feature = "head")] {
use rs_html::{HeadBuilder, HeadDirection};

let head = HeadBuilder::new()
    .lang("en-US")
    .dir(HeadDirection::Ltr)
    .title("Widget")
    .description("Short search snippet")
    .canonical("https://example.com/products/widget")
    .robots(|robots| robots.index().follow().max_image_preview_large())
    .open_graph(|og| {
        og.type_("product")
            .title("Widget")
            .url("https://example.com/products/widget")
            .image("https://cdn.example.com/widget.jpg")
    })
    .twitter_card_summary_large_image()
    .build_validated()
    .expect("head metadata should be valid");

assert!(head.to_head_string().contains("og:title"));
# }
```

For production pages, prefer `build_validated()` when you want explicit checks
for the easy-to-misassemble cases:

- canonical and `hreflang` alternate URLs must be absolute `http`/`https` URLs
- `twitter:player` / `twitter:app` metadata must match the selected card type
- `og:image:alt` is rejected unless an `og:image` URL is present
- invalid names passed to `MetaTag::attr` or `LinkTag::attr` return
  `HeadValidationError::InvalidAttributeName` at validation time

The head API also has a plain-data localization helper so multi-locale heads do
not turn into repetitive manual wiring:

```rust
# #[cfg(feature = "head")] {
use rs_html::HeadBuilder;

let head = HeadBuilder::new()
    .canonical("https://example.com/fr-fr/produits/widget")
    .open_graph(|og| og.type_("product").image("https://cdn.example.com/widget.jpg"))
    .localized(|localized| {
        localized
            .lang("fr-FR")
            .title("Widget de luxe")
            .description("Description localisee")
            .open_graph_locale("fr_FR")
            .image_alt("Image principale du produit")
            .alternate_locale("fr-FR", "https://example.com/fr-fr/produits/widget")
            .alternate_locale("en-US", "https://example.com/en-us/products/widget")
            .x_default("https://example.com/products/widget")
    })
    .build_validated()
    .expect("localized head should be valid");

assert!(head.to_head_string().contains("hreflang=\"fr-FR\""));
# }
```

The typed head surface also covers the richer metadata families that usually
turn into hand-written tag soup:

- `googlebot-news` and `notranslate`
- typed site verification plus a generic verification escape hatch
- structured Open Graph image / video / audio metadata
- Open Graph article fields such as publish time, section, authors, and tags
- X player and app cards

That keeps the common head cases builder-first without forcing you into raw tag
strings unless the metadata is genuinely uncommon.

Deliberate non-goals for the typed core API:

- `meta name="keywords"`
- Google `nositelinkssearchbox`
- `link rel="next"` / `rel="prev"` as SEO signals

Those stay out of the typed surface on purpose. If you really need something
vendor-specific, use the `MetaTag` / `LinkTag` escape hatches explicitly.

For typed JSON-LD, enable `head-json-ld` and use `rs-json` 0.6. The document and error
types in `HeadBuilder::json_ld_document` come from that version.

```toml
[dependencies]
rs-html = { version = "0.4", features = ["head-json-ld"] }
rs-json = { version = "0.6", default-features = false, features = ["ld"] }
```

```rust
# #[cfg(feature = "head-json-ld")] {
use rs_html::HeadBuilder;
use rs_json::{JsonLdDocument, JsonLdObject};

let document = JsonLdDocument::from_object(
    JsonLdObject::new()
        .context("https://schema.org")
        .ty("Organization")
        .field("name", "Example Store")
        .field("url", "https://example.com"),
);

let head = HeadBuilder::new()
    .title("Example Store")
    .json_ld_document(&document)
    .expect("json-ld serialization should succeed")
    .build();

assert!(head.to_head_string().contains("application/ld+json"));
# }
```

Older minifier-style names are also available directly from the root crate when
the `minify` feature is enabled:

```rust
# #[cfg(feature = "minify")] {
let cfg = rs_html::Cfg::default();
let out = rs_html::minify("<div> x </div>".as_bytes(), &cfg);
assert!(!out.is_empty());
# }
```

If you want to keep the current best-effort minification behavior but still see
embedded CSS/JS fallback issues, use the report API:

```rust
# #[cfg(feature = "minify")] {
use rs_html::{MinifyBuilder, MinifyWarning};

let cfg = MinifyBuilder::new().minify_js(true).build();
let output = rs_html::minify_with_report(b"<script>const =</script>", &cfg);

assert!(matches!(
    output.warnings().first(),
    Some(MinifyWarning::InlineJsMinify { .. })
));
# }
```

## Performance at a glance

The crate is designed around cheap fast paths for already-safe input and
specialized APIs for heavier contexts.

Recommended default perf setup:

- `std + perf-memchr + perf-compact-str`

Representative single-item results from the retained Criterion runs:

| Use case | API | Result |
| --- | --- | ---: |
| Fast text-node escaping on plain input | `encode_text` | `13.101 ns` |
| Fast quoted-attribute streaming on plain input | `encode_quoted_attribute_to_writer` | `28.317 ns` |
| Fast plain entity decoding into a buffer | `decode_html_entities_to_vec` | `19.590 ns` |

Representative batch results with `rayon` enabled on a 12-thread machine:

| Batch use case | API | Result |
| --- | --- | ---: |
| Escape-heavy quoted attributes, batch `4096` | `encode_quoted_attribute_many` | `2.04x` faster than sequential |
| Dense entity decoding, batch `4096` | `decode_html_entities_many` | `2.97x` faster than sequential |

Best-fit guidance:

- Use `encode_text`, `encode_quoted_attribute`, and `encode_unquoted_attribute`
  on request-path or template-path work where latency matters.
- Use `decode_html_entities` when importing, scraping, or normalizing external
  HTML text.
- Use `*_many` APIs with `rayon` only for large batches of independent strings.
  Tiny batches usually lose to the single-thread path.

## Feature flags

- `std`:
  Enabled by default. Adds the writer-based APIs that accept `std::io::Write`.
- `perf`:
  Enabled by default. Turns on the crate's optional performance helpers.
- `perf-memchr`:
  Accelerates byte scanning in the hot encode/decode paths.
- `perf-compact-str`:
  Optimizes some short-string reconstruction paths.
- `perf-smallvec`:
  Uses a small inline buffer for short writer-side entity payloads.
- `perf-zerocopy`:
  Reduces overhead when writing fixed byte arrays.
- `rayon`:
  Enables outer parallel batch APIs for processing many independent strings at
  once. This feature implies `std`.
- `minify`:
  Enables the root HTML minifier, including inline CSS minification through
  `rs-stylis` and inline JavaScript minification through `rs-js`.
- `head`:
  Enables the builder-first HTML head metadata API under `rs_html::head`.
- `head-json-ld`:
  Adds the optional typed JSON-LD adapter so `rs_html::head` can accept
  `rs_json::JsonLdDocument` directly, while still keeping a raw JSON-LD path.

For the smallest build, disable default features:

```toml
[dependencies]
html = { version = "*", default-features = false }
```

## Context-specific APIs

Different HTML contexts have different escaping rules, so this crate exposes
separate entry points instead of a single catch-all encoder.

- `encode_text` for text nodes
- `encode_quoted_attribute` and `encode_unquoted_attribute` for attributes
- `encode_script_quoted_text` and `encode_style_quoted_text` serialize raw string values for either quote delimiter. Add the enclosing quotes in the surrounding JavaScript or CSS. CSS represents NUL as U+FFFD.
- `encode_script` and `encode_style` protect HTML delimiters in existing language source. These source helpers preserve existing language escapes.
- `encode_comment` for comment bodies
- `decode_html_entities` for general entity decoding
- `decode_html_entities_in_attribute` for attribute-aware decoding

With the optional `rayon` feature enabled, the crate also exposes `*_many`
helpers for parallel batch workloads:

```rust
# #[cfg(feature = "rayon")] {
let inputs = ["a < b", "\"quoted\"", "&amp;done"];
let outputs = rs_html::encode_text_many(&inputs);

assert_eq!(outputs[0], "a &lt; b");
assert_eq!(rs_html::decode_html_entities_many(&inputs)[2], "&done");
# }
```

## Notes

- This crate does not parse HTML documents.
- It assumes you already know the context where the string will be inserted.
- The public APIs preserve behavior across allocation strategies, so switching
  from `Cow<str>` to writer or buffer APIs should not change output.
- The optional minifier is intentionally builder-first and keeps graceful
  fallbacks when inline CSS or JS cannot be safely minified.

## Minify spec data

The root crate now owns the minifier spec/runtime data directly. The checked-in
JSON source inputs live under `data/upstream/`, and the checked-in
generated Rust modules live under `src/minify/gen/`.

The expensive generated entity trie is gone. The minifier now reuses the root
HTML entity tables directly, so `src/minify/gen/` only carries the smaller
codepoint/attribute lookup data that still benefits from generation.

Normal builds do not parse JSON or run build-script codegen. Refresh the
generated files explicitly when the upstream JSON changes:

```bash
cargo run -p rs-html --bin sync-spec-data --features __sync-spec-data
```

Or use the small wrapper script:

```bash
bash html/scripts/sync-spec-data.sh
```

Add `--check` to either form to verify the checked-in generated files are
already in sync.

## Benchmarking

```bash
cargo bench -p rs-html --bench feature_matrix
cargo bench -p rs-html --bench minify_core --features minify
bash scripts/bench-feature-matrix.sh
```

Representative retained `rs_html::minify` results from the current Criterion run:

| Use case | Result |
| --- | ---: |
| Plain HTML minify | `4.70-5.19 µs` |
| HTML with inline CSS | `19.52-24.17 µs` |
| HTML with inline JS | `13.00-13.98 µs` |
| Entity-heavy HTML | `5.03-5.87 µs` |
| Whitespace-heavy HTML | `10.07-10.61 µs` |
| Mixed HTML + CSS + JS document | `65.94-71.95 µs` |
| SVG fragment with style attributes | `17.13-18.20 µs` |
| Template-preserved document | `5.31-5.69 µs` |

Representative retained `rs_html::minify_with_report` fallback-path results:

| Use case | Result |
| --- | ---: |
| Invalid inline JS with warning collection | `4.45-4.68 µs` |
| Invalid style-attribute CSS with warning collection | `7.09-7.47 µs` |
