use ahash::AHashMap;
use arrayvec::ArrayVec;
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use hashbrown::HashMap as HashBrownMap;
use indexmap::IndexMap;
use rs_html::{ColorSchemeHint, Head, HeadBuilder};
use std::fmt::Write as _;
use std::hint::black_box;

#[cfg(feature = "head-json-ld")]
use rs_json::{JsonLdDocument, JsonLdObject};

#[derive(Clone, Copy)]
enum RobotsPreviewFixture {
    Large,
}

impl RobotsPreviewFixture {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Large => "large",
        }
    }
}

struct RobotsFixture<'a> {
    index: Option<bool>,
    follow: Option<bool>,
    nosnippet: bool,
    index_if_embedded: bool,
    noimageindex: bool,
    max_snippet: Option<i32>,
    max_image_preview: Option<RobotsPreviewFixture>,
    max_video_preview: Option<i32>,
    unavailable_after: Option<&'a str>,
}

#[derive(Clone, Copy)]
enum RobotsDirective<'a> {
    Static(&'static str),
    MaxSnippet(i32),
    MaxImagePreview(RobotsPreviewFixture),
    MaxVideoPreview(i32),
    UnavailableAfter(&'a str),
}

const HEAD_STAGING_FIELDS: [(&str, &str); 12] = [
    ("lang", "en-US"),
    ("title", "Widget Deluxe"),
    ("description", "Short search snippet with social preview."),
    ("canonical", "https://example.com/products/widget-deluxe"),
    ("og:type", "product"),
    ("og:title", "Widget Deluxe"),
    ("og:url", "https://example.com/products/widget-deluxe"),
    ("og:image", "https://cdn.example.com/widget-deluxe.jpg"),
    ("twitter:card", "summary_large_image"),
    ("twitter:title", "Widget Deluxe"),
    ("theme-color", "#ffffff"),
    ("manifest", "/site.webmanifest"),
];

fn social_robots_fixture() -> RobotsFixture<'static> {
    RobotsFixture {
        index: Some(true),
        follow: Some(true),
        nosnippet: false,
        index_if_embedded: false,
        noimageindex: false,
        max_snippet: None,
        max_image_preview: Some(RobotsPreviewFixture::Large),
        max_video_preview: None,
        unavailable_after: None,
    }
}

fn article_robots_fixture() -> RobotsFixture<'static> {
    RobotsFixture {
        index: Some(true),
        follow: Some(true),
        nosnippet: false,
        index_if_embedded: false,
        noimageindex: false,
        max_snippet: Some(200),
        max_image_preview: None,
        max_video_preview: Some(3600),
        unavailable_after: Some("2026-04-08T10:00:00Z"),
    }
}

fn robots_content_current(fixture: &RobotsFixture<'_>) -> String {
    let mut parts = Vec::with_capacity(8);

    if let Some(index) = fixture.index {
        parts.push(if index {
            "index".into()
        } else {
            "noindex".into()
        });
    }
    if let Some(follow) = fixture.follow {
        parts.push(if follow {
            "follow".into()
        } else {
            "nofollow".into()
        });
    }
    if fixture.nosnippet {
        parts.push("nosnippet".into());
    }
    if fixture.index_if_embedded {
        parts.push("indexifembedded".into());
    }
    if fixture.noimageindex {
        parts.push("noimageindex".into());
    }
    if let Some(value) = fixture.max_snippet {
        parts.push(format!("max-snippet:{value}"));
    }
    if let Some(value) = fixture.max_image_preview {
        parts.push(format!("max-image-preview:{}", value.as_str()));
    }
    if let Some(value) = fixture.max_video_preview {
        parts.push(format!("max-video-preview:{value}"));
    }
    if let Some(value) = fixture.unavailable_after {
        parts.push(format!("unavailable_after:{value}"));
    }

    parts.join(", ")
}

fn push_robots_separator(out: &mut String, is_first: &mut bool) {
    if *is_first {
        *is_first = false;
    } else {
        out.push_str(", ");
    }
}

fn push_i32_itoa(out: &mut String, value: i32) {
    let mut buffer = itoa::Buffer::new();
    out.push_str(buffer.format(value));
}

fn push_u32_itoa(out: &mut String, value: u32) {
    let mut buffer = itoa::Buffer::new();
    out.push_str(buffer.format(value));
}

fn render_robots_directive(out: &mut String, directive: RobotsDirective<'_>, is_first: &mut bool) {
    push_robots_separator(out, is_first);
    match directive {
        RobotsDirective::Static(value) => out.push_str(value),
        RobotsDirective::MaxSnippet(value) => {
            out.push_str("max-snippet:");
            push_i32_itoa(out, value);
        }
        RobotsDirective::MaxImagePreview(value) => {
            out.push_str("max-image-preview:");
            out.push_str(value.as_str());
        }
        RobotsDirective::MaxVideoPreview(value) => {
            out.push_str("max-video-preview:");
            push_i32_itoa(out, value);
        }
        RobotsDirective::UnavailableAfter(value) => {
            out.push_str("unavailable_after:");
            out.push_str(value);
        }
    }
}

fn robots_content_arrayvec(fixture: &RobotsFixture<'_>) -> String {
    let mut directives = ArrayVec::<RobotsDirective<'_>, 8>::new();

    if let Some(index) = fixture.index {
        directives.push(if index {
            RobotsDirective::Static("index")
        } else {
            RobotsDirective::Static("noindex")
        });
    }
    if let Some(follow) = fixture.follow {
        directives.push(if follow {
            RobotsDirective::Static("follow")
        } else {
            RobotsDirective::Static("nofollow")
        });
    }
    if fixture.nosnippet {
        directives.push(RobotsDirective::Static("nosnippet"));
    }
    if fixture.index_if_embedded {
        directives.push(RobotsDirective::Static("indexifembedded"));
    }
    if fixture.noimageindex {
        directives.push(RobotsDirective::Static("noimageindex"));
    }
    if let Some(value) = fixture.max_snippet {
        directives.push(RobotsDirective::MaxSnippet(value));
    }
    if let Some(value) = fixture.max_image_preview {
        directives.push(RobotsDirective::MaxImagePreview(value));
    }
    if let Some(value) = fixture.max_video_preview {
        directives.push(RobotsDirective::MaxVideoPreview(value));
    }
    if let Some(value) = fixture.unavailable_after {
        directives.push(RobotsDirective::UnavailableAfter(value));
    }

    let mut out = String::with_capacity(96);
    let mut is_first = true;
    for directive in directives {
        render_robots_directive(&mut out, directive, &mut is_first);
    }
    out
}

fn robots_content_direct_write(fixture: &RobotsFixture<'_>) -> String {
    let mut out = String::with_capacity(96);
    let mut is_first = true;

    if let Some(index) = fixture.index {
        render_robots_directive(
            &mut out,
            if index {
                RobotsDirective::Static("index")
            } else {
                RobotsDirective::Static("noindex")
            },
            &mut is_first,
        );
    }
    if let Some(follow) = fixture.follow {
        render_robots_directive(
            &mut out,
            if follow {
                RobotsDirective::Static("follow")
            } else {
                RobotsDirective::Static("nofollow")
            },
            &mut is_first,
        );
    }
    if fixture.nosnippet {
        render_robots_directive(
            &mut out,
            RobotsDirective::Static("nosnippet"),
            &mut is_first,
        );
    }
    if fixture.index_if_embedded {
        render_robots_directive(
            &mut out,
            RobotsDirective::Static("indexifembedded"),
            &mut is_first,
        );
    }
    if fixture.noimageindex {
        render_robots_directive(
            &mut out,
            RobotsDirective::Static("noimageindex"),
            &mut is_first,
        );
    }
    if let Some(value) = fixture.max_snippet {
        render_robots_directive(&mut out, RobotsDirective::MaxSnippet(value), &mut is_first);
    }
    if let Some(value) = fixture.max_image_preview {
        render_robots_directive(
            &mut out,
            RobotsDirective::MaxImagePreview(value),
            &mut is_first,
        );
    }
    if let Some(value) = fixture.max_video_preview {
        render_robots_directive(
            &mut out,
            RobotsDirective::MaxVideoPreview(value),
            &mut is_first,
        );
    }
    if let Some(value) = fixture.unavailable_after {
        render_robots_directive(
            &mut out,
            RobotsDirective::UnavailableAfter(value),
            &mut is_first,
        );
    }

    out
}

fn media_dimensions_std_to_string() -> String {
    let mut out = String::with_capacity(128);
    for (name, value) in [
        ("og:image:width", 1200_u32),
        ("og:image:height", 630_u32),
        ("og:video:width", 1280_u32),
        ("og:video:height", 720_u32),
        ("twitter:player:width", 1280_u32),
        ("twitter:player:height", 720_u32),
    ] {
        let _ = write!(out, "{name}={value};");
    }
    out
}

fn media_dimensions_itoa() -> String {
    let mut out = String::with_capacity(128);
    for (name, value) in [
        ("og:image:width", 1200_u32),
        ("og:image:height", 630_u32),
        ("og:video:width", 1280_u32),
        ("og:video:height", 720_u32),
        ("twitter:player:width", 1280_u32),
        ("twitter:player:height", 720_u32),
    ] {
        out.push_str(name);
        out.push('=');
        push_u32_itoa(&mut out, value);
        out.push(';');
    }
    out
}

fn render_head_pairs<'a>(out: &mut String, entries: impl IntoIterator<Item = (&'a str, &'a str)>) {
    out.clear();
    out.push_str("<head>");
    for (name, value) in entries {
        out.push('<');
        out.push_str(name);
        out.push('=');
        out.push_str(value);
        out.push('>');
    }
    out.push_str("</head>");
}

fn staging_store_vec() -> String {
    let mut entries = Vec::with_capacity(HEAD_STAGING_FIELDS.len());
    entries.extend_from_slice(&HEAD_STAGING_FIELDS);
    let mut out = String::with_capacity(512);
    render_head_pairs(&mut out, entries);
    out
}

fn staging_store_indexmap() -> String {
    let mut map = IndexMap::with_capacity(HEAD_STAGING_FIELDS.len());
    for (name, value) in HEAD_STAGING_FIELDS {
        map.insert(name, value);
    }
    let mut out = String::with_capacity(512);
    render_head_pairs(&mut out, map);
    out
}

fn staging_store_hashbrown() -> String {
    let mut map = HashBrownMap::with_capacity(HEAD_STAGING_FIELDS.len());
    for (name, value) in HEAD_STAGING_FIELDS {
        map.insert(name, value);
    }
    let mut entries = Vec::with_capacity(map.len());
    entries.extend(map);
    entries.sort_unstable_by(|left, right| left.0.cmp(right.0));
    let mut out = String::with_capacity(512);
    render_head_pairs(&mut out, entries);
    out
}

fn staging_store_ahash() -> String {
    let mut map = AHashMap::with_capacity(HEAD_STAGING_FIELDS.len());
    for (name, value) in HEAD_STAGING_FIELDS {
        map.insert(name, value);
    }
    let mut entries = Vec::with_capacity(map.len());
    entries.extend(map);
    entries.sort_unstable_by(|left, right| left.0.cmp(right.0));
    let mut out = String::with_capacity(512);
    render_head_pairs(&mut out, entries);
    out
}

fn small_head() -> Head {
    HeadBuilder::new()
        .lang("en-US")
        .title("Widget")
        .description("Short search snippet")
        .canonical("https://example.com/products/widget")
        .robots(|robots| robots.index().follow())
        .build()
}

fn social_head() -> Head {
    HeadBuilder::new()
        .lang("en-US")
        .title("Widget Deluxe")
        .description("Short search snippet with social preview.")
        .canonical("https://example.com/products/widget-deluxe")
        .robots(|robots| robots.index().follow().max_image_preview_large())
        .open_graph(|og| {
            og.type_("product")
                .title("Widget Deluxe")
                .description("Short search snippet with social preview.")
                .url("https://example.com/products/widget-deluxe")
                .image("https://cdn.example.com/widget-deluxe.jpg")
                .site_name("Example Store")
                .locale("en_US")
        })
        .twitter_card(|card| {
            card.summary_large_image()
                .site("@example")
                .title("Widget Deluxe")
                .description("Short search snippet with social preview.")
                .image("https://cdn.example.com/widget-deluxe.jpg")
        })
        .theme_color("#ffffff")
        .color_scheme(ColorSchemeHint::LightDark)
        .manifest("/site.webmanifest")
        .icon("/favicon.ico")
        .apple_touch_icon("/apple-touch-icon.png")
        .google_site_verification("token-123")
        .build()
}

fn article_media_head() -> Head {
    HeadBuilder::new()
        .lang("en-US")
        .title("Launch Post")
        .description("A rich article head with media metadata.")
        .canonical("https://example.com/blog/launch-post")
        .robots(|robots| robots.index().follow())
        .googlebot_news(|bot| bot.index().max_snippet(200))
        .open_graph(|og| {
            og.type_("article")
                .title("Launch Post")
                .description("A rich article head with media metadata.")
                .url("https://example.com/blog/launch-post")
                .image_data(|image| {
                    image
                        .url("https://cdn.example.com/launch.jpg")
                        .secure_url("https://cdn.example.com/launch.jpg")
                        .mime_type("image/jpeg")
                        .width(1200)
                        .height(630)
                        .alt("Launch hero image")
                })
                .video_data(|video| {
                    video
                        .url("https://cdn.example.com/launch.mp4")
                        .secure_url("https://cdn.example.com/launch.mp4")
                        .mime_type("video/mp4")
                        .width(1280)
                        .height(720)
                })
                .article(|article| {
                    article
                        .published_time("2026-04-08T10:00:00Z")
                        .modified_time("2026-04-08T12:00:00Z")
                        .author("https://example.com/authors/alice")
                        .section("Launches")
                        .tag("release")
                        .tag("product")
                })
        })
        .twitter_card(|card| {
            card.player()
                .site("@example")
                .title("Launch Post")
                .description("A rich article head with media metadata.")
                .player_data(|player| {
                    player
                        .url("https://example.com/player?id=42")
                        .width(1280)
                        .height(720)
                        .stream("https://cdn.example.com/player.m3u8")
                })
        })
        .build()
}

fn localized_head() -> Head {
    let mut builder = HeadBuilder::new()
        .lang("en-US")
        .title("Localized Widget")
        .description("Localized metadata with many alternates.")
        .canonical("https://example.com/en-us/products/widget");

    for (hreflang, href) in [
        ("en-US", "https://example.com/en-us/products/widget"),
        ("en-GB", "https://example.com/en-gb/products/widget"),
        ("fr-FR", "https://example.com/fr-fr/products/widget"),
        ("de-DE", "https://example.com/de-de/products/widget"),
        ("es-ES", "https://example.com/es-es/products/widget"),
        ("it-IT", "https://example.com/it-it/products/widget"),
        ("pt-BR", "https://example.com/pt-br/products/widget"),
        ("ar-AE", "https://example.com/ar-ae/products/widget"),
        ("ja-JP", "https://example.com/ja-jp/products/widget"),
        ("ko-KR", "https://example.com/ko-kr/products/widget"),
        ("zh-CN", "https://example.com/zh-cn/products/widget"),
        ("x-default", "https://example.com/products/widget"),
    ] {
        builder = builder.alternate_locale(hreflang, href);
    }

    builder
        .open_graph(|og| {
            og.type_("product")
                .title("Localized Widget")
                .url("https://example.com/en-us/products/widget")
                .image("https://cdn.example.com/widget.jpg")
                .locale("en_US")
                .alternate_locale("fr_FR")
                .alternate_locale("ar_AE")
        })
        .build()
}

#[cfg(feature = "head-json-ld")]
fn combined_json_ld_head() -> Head {
    let document = JsonLdDocument::from_object(
        JsonLdObject::new()
            .context("https://schema.org")
            .ty("Product")
            .field("name", "Widget Deluxe")
            .field("description", "Short search snippet with social preview.")
            .field("sku", "widget-deluxe-001"),
    );

    HeadBuilder::new()
        .lang("en-US")
        .title("Widget Deluxe")
        .description("Short search snippet with social preview.")
        .canonical("https://example.com/products/widget-deluxe")
        .open_graph(|og| {
            og.type_("product")
                .title("Widget Deluxe")
                .url("https://example.com/products/widget-deluxe")
                .image("https://cdn.example.com/widget-deluxe.jpg")
        })
        .json_ld_document(&document)
        .expect("json-ld serialization should succeed")
        .build()
}

fn bench_head_render(c: &mut Criterion) {
    let mut group = c.benchmark_group("head/render");

    for (name, head) in [
        ("small_single_locale", small_head()),
        ("social_heavy", social_head()),
        ("article_media_rich", article_media_head()),
        ("localized_hreflang", localized_head()),
    ] {
        group.bench_with_input(BenchmarkId::new("to_string", name), &head, |b, head| {
            b.iter(|| black_box(head.to_head_string()));
        });

        group.bench_with_input(
            BenchmarkId::new("write_to_string", name),
            &head,
            |b, head| {
                let mut out = String::new();
                b.iter(|| {
                    out.clear();
                    head.write_head_to(&mut out)
                        .expect("writing to String should succeed");
                    black_box(out.len())
                });
            },
        );
    }

    #[cfg(feature = "head-json-ld")]
    {
        let head = combined_json_ld_head();
        group.bench_with_input(
            BenchmarkId::new("to_string", "json_ld_plus_og"),
            &head,
            |b, head| b.iter(|| black_box(head.to_head_string())),
        );
    }

    group.finish();
}

fn bench_head_builder(c: &mut Criterion) {
    let mut group = c.benchmark_group("head/builder");

    group.bench_function("fresh_social_build", |b| {
        b.iter(|| {
            black_box(
                HeadBuilder::new()
                    .lang("en-US")
                    .title("Widget Deluxe")
                    .description("Short search snippet with social preview.")
                    .canonical("https://example.com/products/widget-deluxe")
                    .robots(|robots| robots.index().follow().max_image_preview_large())
                    .open_graph(|og| {
                        og.type_("product")
                            .title("Widget Deluxe")
                            .description("Short search snippet with social preview.")
                            .url("https://example.com/products/widget-deluxe")
                            .image("https://cdn.example.com/widget-deluxe.jpg")
                    })
                    .twitter_card_summary_large_image()
                    .theme_color("#ffffff")
                    .color_scheme(ColorSchemeHint::LightDark)
                    .manifest("/site.webmanifest")
                    .icon("/favicon.ico")
                    .build(),
            )
        });
    });

    let reusable = social_head();
    group.bench_function("reused_render_to_string", |b| {
        b.iter(|| black_box(reusable.to_head_string()));
    });

    group.finish();
}

fn bench_head_experiments(c: &mut Criterion) {
    let mut robots_group = c.benchmark_group("head/experiment/robots");
    let social = social_robots_fixture();
    let article = article_robots_fixture();

    robots_group.bench_function("current/social", |b| {
        b.iter(|| black_box(robots_content_current(&social)));
    });
    robots_group.bench_function("arrayvec/social", |b| {
        b.iter(|| black_box(robots_content_arrayvec(&social)));
    });
    robots_group.bench_function("direct_itoa/social", |b| {
        b.iter(|| black_box(robots_content_direct_write(&social)));
    });
    robots_group.bench_function("current/article", |b| {
        b.iter(|| black_box(robots_content_current(&article)));
    });
    robots_group.bench_function("arrayvec/article", |b| {
        b.iter(|| black_box(robots_content_arrayvec(&article)));
    });
    robots_group.bench_function("direct_itoa/article", |b| {
        b.iter(|| black_box(robots_content_direct_write(&article)));
    });
    robots_group.finish();

    let mut numeric_group = c.benchmark_group("head/experiment/media_dimensions");
    numeric_group.bench_function("std_to_string", |b| {
        b.iter(|| black_box(media_dimensions_std_to_string()));
    });
    numeric_group.bench_function("itoa", |b| b.iter(|| black_box(media_dimensions_itoa())));
    numeric_group.finish();

    let mut store_group = c.benchmark_group("head/experiment/staging_store");
    store_group.bench_function("vec_pairs", |b| b.iter(|| black_box(staging_store_vec())));
    store_group.bench_function("indexmap", |b| {
        b.iter(|| black_box(staging_store_indexmap()));
    });
    store_group.bench_function("hashbrown_sorted", |b| {
        b.iter(|| black_box(staging_store_hashbrown()));
    });
    store_group.bench_function("ahash_sorted", |b| {
        b.iter(|| black_box(staging_store_ahash()));
    });
    store_group.finish();
}

criterion_group!(
    head_metadata,
    bench_head_render,
    bench_head_builder,
    bench_head_experiments
);
criterion_main!(head_metadata);
