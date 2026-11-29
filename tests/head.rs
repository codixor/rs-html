#![cfg(feature = "head")]

use pretty_assertions::assert_eq;
use rs_html::{ColorSchemeHint, HeadBuilder, HeadDirection, HeadValidationError, LinkTag, MetaTag};

#[test]
fn renders_core_head_metadata_in_stable_order() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Widget <Sale>")
        .description("Best \"widget\" & deals")
        .viewport("width=device-width,initial-scale=1")
        .canonical("https://example.com/products/widget?ref=home&lang=en")
        .robots(|robots| {
            robots
                .index()
                .follow()
                .max_image_preview_large()
                .max_snippet(140)
        })
        .alternate_locale("en-US", "https://example.com/en/products/widget")
        .alternate_locale("x-default", "https://example.com/products/widget")
        .open_graph(|og| {
            og.type_("product")
                .title("Widget <Sale>")
                .description("Best \"widget\" & deals")
                .url("https://example.com/products/widget?ref=home&lang=en")
                .image("https://cdn.example.com/widget.jpg?size=large&v=1")
                .locale("en_US")
                .alternate_locale("ar_AE")
                .site_name("Example Store")
                .image_alt("Widget \"hero\" image")
        })
        .twitter_card(|card| {
            card.summary_large_image()
                .site("@example")
                .title("Widget <Sale>")
                .description("Best \"widget\" & deals")
                .image("https://cdn.example.com/widget.jpg?size=large&v=1")
                .image_alt("Widget \"hero\" image")
        })
        .meta(MetaTag::name_content(
            "google-site-verification",
            "token-123",
        ))
        .link(LinkTag::new("icon", "/favicon.ico"))
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<title>Widget &lt;Sale&gt;</title>",
            "<meta name=\"description\" content=\"Best &quot;widget&quot; &amp; deals\">",
            "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">",
            "<meta name=\"robots\" content=\"index, follow, max-snippet:140, max-image-preview:large\">",
            "<link rel=\"canonical\" href=\"https://example.com/products/widget?ref=home&amp;lang=en\">",
            "<link rel=\"alternate\" href=\"https://example.com/en/products/widget\" hreflang=\"en-US\">",
            "<link rel=\"alternate\" href=\"https://example.com/products/widget\" hreflang=\"x-default\">",
            "<meta property=\"og:title\" content=\"Widget &lt;Sale&gt;\">",
            "<meta property=\"og:type\" content=\"product\">",
            "<meta property=\"og:url\" content=\"https://example.com/products/widget?ref=home&amp;lang=en\">",
            "<meta property=\"og:image\" content=\"https://cdn.example.com/widget.jpg?size=large&amp;v=1\">",
            "<meta property=\"og:image:alt\" content=\"Widget &quot;hero&quot; image\">",
            "<meta property=\"og:description\" content=\"Best &quot;widget&quot; &amp; deals\">",
            "<meta property=\"og:locale\" content=\"en_US\">",
            "<meta property=\"og:site_name\" content=\"Example Store\">",
            "<meta property=\"og:locale:alternate\" content=\"ar_AE\">",
            "<meta name=\"twitter:card\" content=\"summary_large_image\">",
            "<meta name=\"twitter:site\" content=\"@example\">",
            "<meta name=\"twitter:title\" content=\"Widget &lt;Sale&gt;\">",
            "<meta name=\"twitter:description\" content=\"Best &quot;widget&quot; &amp; deals\">",
            "<meta name=\"twitter:image\" content=\"https://cdn.example.com/widget.jpg?size=large&amp;v=1\">",
            "<meta name=\"twitter:image:alt\" content=\"Widget &quot;hero&quot; image\">",
            "<meta name=\"google-site-verification\" content=\"token-123\">",
            "<link rel=\"icon\" href=\"/favicon.ico\">",
            "</head>",
        )
    );
}

#[test]
fn renders_document_shell_with_lang_and_dir() {
    let head = HeadBuilder::new()
        .lang("ar-AE")
        .dir(HeadDirection::Rtl)
        .title("مرحبا")
        .build();

    assert_eq!(
        head.to_document_string(),
        "<html lang=\"ar-AE\" dir=\"rtl\"><head><meta charset=\"utf-8\"><title>مرحبا</title></head></html>"
    );
}

#[test]
fn supports_googlebot_and_escape_hatch_tags() {
    let head = HeadBuilder::new()
        .googlebot(|bot| bot.noindex().nofollow().noimageindex())
        .googlebot_news(|bot| bot.noindex().max_snippet(0))
        .notranslate()
        .meta_name("theme-color", "#ffffff")
        .link(LinkTag::new("manifest", "/site.webmanifest"))
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<meta name=\"googlebot\" content=\"noindex, nofollow, noimageindex\">",
            "<meta name=\"googlebot-news\" content=\"noindex, max-snippet:0\">",
            "<meta name=\"google\" content=\"notranslate\">",
            "<meta name=\"theme-color\" content=\"#ffffff\">",
            "<link rel=\"manifest\" href=\"/site.webmanifest\">",
            "</head>",
        )
    );
}

#[test]
fn supports_richer_open_graph_article_and_media_metadata() {
    let head = HeadBuilder::new()
        .open_graph(|og| {
            og.type_("article")
                .title("Launch Post")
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
                .audio_data(|audio| {
                    audio
                        .url("https://cdn.example.com/launch.mp3")
                        .secure_url("https://cdn.example.com/launch.mp3")
                        .mime_type("audio/mpeg")
                })
                .article(|article| {
                    article
                        .published_time("2026-04-08T10:00:00Z")
                        .modified_time("2026-04-08T12:00:00Z")
                        .expiration_time("2026-05-08T10:00:00Z")
                        .author("https://example.com/authors/alice")
                        .section("Launches")
                        .tag("release")
                        .tag("product")
                })
        })
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<meta property=\"og:title\" content=\"Launch Post\">",
            "<meta property=\"og:type\" content=\"article\">",
            "<meta property=\"og:url\" content=\"https://example.com/blog/launch-post\">",
            "<meta property=\"og:image\" content=\"https://cdn.example.com/launch.jpg\">",
            "<meta property=\"og:image:secure_url\" content=\"https://cdn.example.com/launch.jpg\">",
            "<meta property=\"og:image:type\" content=\"image/jpeg\">",
            "<meta property=\"og:image:width\" content=\"1200\">",
            "<meta property=\"og:image:height\" content=\"630\">",
            "<meta property=\"og:image:alt\" content=\"Launch hero image\">",
            "<meta property=\"og:video\" content=\"https://cdn.example.com/launch.mp4\">",
            "<meta property=\"og:video:secure_url\" content=\"https://cdn.example.com/launch.mp4\">",
            "<meta property=\"og:video:type\" content=\"video/mp4\">",
            "<meta property=\"og:video:width\" content=\"1280\">",
            "<meta property=\"og:video:height\" content=\"720\">",
            "<meta property=\"og:audio\" content=\"https://cdn.example.com/launch.mp3\">",
            "<meta property=\"og:audio:secure_url\" content=\"https://cdn.example.com/launch.mp3\">",
            "<meta property=\"og:audio:type\" content=\"audio/mpeg\">",
            "<meta property=\"article:published_time\" content=\"2026-04-08T10:00:00Z\">",
            "<meta property=\"article:modified_time\" content=\"2026-04-08T12:00:00Z\">",
            "<meta property=\"article:expiration_time\" content=\"2026-05-08T10:00:00Z\">",
            "<meta property=\"article:section\" content=\"Launches\">",
            "<meta property=\"article:author\" content=\"https://example.com/authors/alice\">",
            "<meta property=\"article:tag\" content=\"release\">",
            "<meta property=\"article:tag\" content=\"product\">",
            "</head>",
        )
    );
}

#[test]
fn supports_typed_twitter_player_and_app_cards() {
    let head = HeadBuilder::new()
        .twitter_card(|card| {
            card.player()
                .site("@example")
                .player_data(|player| {
                    player
                        .url("https://example.com/player?id=42")
                        .width(1280)
                        .height(720)
                        .stream("https://cdn.example.com/player.m3u8")
                })
                .app_data(|app| {
                    app.iphone("Example App", "12345", "example://launch")
                        .ipad("Example App HD", "67890", "example-hd://launch")
                        .googleplay("Example App", "com.example.app", "example://launch")
                })
        })
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<meta name=\"twitter:card\" content=\"player\">",
            "<meta name=\"twitter:site\" content=\"@example\">",
            "<meta name=\"twitter:player\" content=\"https://example.com/player?id=42\">",
            "<meta name=\"twitter:player:width\" content=\"1280\">",
            "<meta name=\"twitter:player:height\" content=\"720\">",
            "<meta name=\"twitter:player:stream\" content=\"https://cdn.example.com/player.m3u8\">",
            "<meta name=\"twitter:app:name:iphone\" content=\"Example App\">",
            "<meta name=\"twitter:app:id:iphone\" content=\"12345\">",
            "<meta name=\"twitter:app:url:iphone\" content=\"example://launch\">",
            "<meta name=\"twitter:app:name:ipad\" content=\"Example App HD\">",
            "<meta name=\"twitter:app:id:ipad\" content=\"67890\">",
            "<meta name=\"twitter:app:url:ipad\" content=\"example-hd://launch\">",
            "<meta name=\"twitter:app:name:googleplay\" content=\"Example App\">",
            "<meta name=\"twitter:app:id:googleplay\" content=\"com.example.app\">",
            "<meta name=\"twitter:app:url:googleplay\" content=\"example://launch\">",
            "</head>",
        )
    );
}

#[test]
fn supports_typed_app_and_verification_metadata() {
    let head = HeadBuilder::new()
        .theme_color("#101820")
        .color_scheme(ColorSchemeHint::LightDark)
        .manifest("/site.webmanifest")
        .icon("/favicon.ico")
        .apple_touch_icon("/apple-touch-icon.png")
        .google_site_verification("token-123")
        .verification("msvalidate.01", "bing-token")
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<meta name=\"theme-color\" content=\"#101820\">",
            "<meta name=\"color-scheme\" content=\"light dark\">",
            "<meta name=\"google-site-verification\" content=\"token-123\">",
            "<meta name=\"msvalidate.01\" content=\"bing-token\">",
            "<link rel=\"manifest\" href=\"/site.webmanifest\">",
            "<link rel=\"icon\" href=\"/favicon.ico\">",
            "<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">",
            "</head>",
        )
    );
}

#[test]
fn supports_raw_json_ld_scripts() {
    let head = HeadBuilder::new()
        .json_ld_raw(
            r#"{"@context":"https://schema.org","@type":"Thing","name":"Widget <!-- </script>"}"#,
        )
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<script type=\"application/ld+json\">",
            r#"{"@context":"https://schema.org","@type":"Thing","name":"Widget \u003c!-- \u003c/script>"}"#,
            "</script>",
            "</head>",
        )
    );
}

#[cfg(feature = "head-json-ld")]
#[test]
fn supports_typed_rs_json_json_ld_documents() {
    use rs_json::{JsonLdDocument, JsonLdObject};

    let document = JsonLdDocument::from_object(
        JsonLdObject::new()
            .context("https://schema.org")
            .ty("Organization")
            .field("name", "Example Store")
            .field("url", "https://example.com"),
    );

    let head = HeadBuilder::new()
        .json_ld_document(&document)
        .expect("json-ld serialization should succeed")
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<script type=\"application/ld+json\">",
            r#"{"@context":"https://schema.org","@type":"Organization","name":"Example Store","url":"https://example.com"}"#,
            "</script>",
            "</head>",
        )
    );
}

#[test]
fn localization_helper_applies_single_locale_and_alternates() {
    let head = HeadBuilder::new()
        .open_graph(|og| {
            og.type_("product")
                .image("https://cdn.example.com/widget.jpg")
        })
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
        .build();

    assert_eq!(
        head.to_head_string(),
        concat!(
            "<head>",
            "<meta charset=\"utf-8\">",
            "<title>Widget de luxe</title>",
            "<meta name=\"description\" content=\"Description localisee\">",
            "<link rel=\"alternate\" href=\"https://example.com/fr-fr/produits/widget\" hreflang=\"fr-FR\">",
            "<link rel=\"alternate\" href=\"https://example.com/en-us/products/widget\" hreflang=\"en-US\">",
            "<link rel=\"alternate\" href=\"https://example.com/products/widget\" hreflang=\"x-default\">",
            "<meta property=\"og:type\" content=\"product\">",
            "<meta property=\"og:image\" content=\"https://cdn.example.com/widget.jpg\">",
            "<meta property=\"og:image:alt\" content=\"Image principale du produit\">",
            "<meta property=\"og:locale\" content=\"fr_FR\">",
            "</head>",
        )
    );
}

#[test]
fn build_validated_rejects_relative_canonical_and_alternate_urls() {
    let canonical_error = HeadBuilder::new()
        .canonical("/products/widget")
        .build_validated()
        .expect_err("relative canonical URLs should fail validation");

    assert_eq!(
        canonical_error,
        HeadValidationError::RelativeCanonicalUrl {
            url: "/products/widget".into(),
        }
    );

    let alternate_error = HeadBuilder::new()
        .alternate_locale("en-US", "/en-us/products/widget")
        .build_validated()
        .expect_err("relative alternate URLs should fail validation");

    assert_eq!(
        alternate_error,
        HeadValidationError::RelativeAlternateUrl {
            hreflang: "en-US".into(),
            href: "/en-us/products/widget".into(),
        }
    );
}

#[test]
fn build_validated_rejects_invalid_social_combinations() {
    let player_error = HeadBuilder::new()
        .twitter_card(|card| {
            card.summary_large_image()
                .player_data(|player| player.url("https://example.com/player"))
        })
        .build_validated()
        .expect_err("player metadata requires a player card");

    assert_eq!(
        player_error,
        HeadValidationError::TwitterPlayerWithoutPlayerCard
    );

    let og_error = HeadBuilder::new()
        .open_graph(|og| og.image_alt("orphan alt text"))
        .build_validated()
        .expect_err("og:image:alt requires og:image");

    assert_eq!(og_error, HeadValidationError::OpenGraphImageAltWithoutImage);
}

#[test]
fn open_graph_and_twitter_stay_explicit_without_hidden_fallbacks() {
    let head = HeadBuilder::new()
        .title("Only page title")
        .open_graph(|og| og.title("Open Graph title only"))
        .build();

    let output = head.to_head_string();
    assert!(output.contains("og:title"));
    assert!(!output.contains("twitter:title"));
    assert!(!output.contains("twitter:card"));
}

/// Pin the overlay flow used by `dioxus-seo`'s
/// `route.seo_overlay(HeadBuilder::from_head(seed))` path: starting
/// a builder from an existing `Head` preserves every untouched field
/// and lets later setter calls layer on top without resetting.
#[test]
fn from_head_preserves_seed_and_overlays_setters() {
    let seed = HeadBuilder::new()
        .lang("en-US")
        .title("Original title")
        .description("Original description")
        .canonical("https://example.com/seed")
        .build();

    // Overlay: replace the title only — every other field on `seed`
    // must survive verbatim.
    let overlaid = HeadBuilder::from_head(seed.clone())
        .title("Overlaid title")
        .build();

    let rendered = overlaid.to_head_string();
    assert!(
        rendered.contains("<title>Overlaid title</title>"),
        "overlaid title must replace the seed title; got:\n{rendered}"
    );
    assert!(
        !rendered.contains("Original title"),
        "the original title must be replaced, not appended; got:\n{rendered}"
    );
    assert!(
        rendered.contains("Original description"),
        "untouched description must survive the overlay; got:\n{rendered}"
    );
    assert!(
        rendered.contains("https://example.com/seed"),
        "untouched canonical must survive the overlay; got:\n{rendered}"
    );

    // Confirm the seed is byte-identical when no setter overlays.
    let pure_round_trip = HeadBuilder::from_head(seed.clone()).build();
    assert_eq!(
        pure_round_trip.to_head_string(),
        seed.to_head_string(),
        "from_head followed by build with no setters must round-trip the seed byte-for-byte"
    );
}

/// Pin that `from_head` accepts the seed verbatim — no hidden
/// `new()` defaults get layered in. This is the contract that lets
/// overlay flows pre-seed a `Head` and have the builder carry that
/// choice through unchanged.
#[test]
fn from_head_does_not_apply_new_defaults() {
    // A fresh `HeadBuilder::new()` carries the canonical charset
    // default; that rendering is the baseline.
    let baseline = HeadBuilder::new().build();
    let baseline_render = baseline.to_head_string();

    // Round-tripping the same baseline through `from_head` must
    // produce byte-identical output — i.e. `from_head` is a pure
    // pass-through that does NOT re-apply `new()`'s defaults on top.
    let round_tripped = HeadBuilder::from_head(baseline.clone()).build();
    assert_eq!(
        round_tripped.to_head_string(),
        baseline_render,
        "from_head(seed).build() must equal the seed byte-for-byte"
    );
}

#[test]
fn renders_numeric_robots_and_structured_media_with_head_alone() {
    let html = HeadBuilder::new()
        .robots(|r| r.max_snippet(-1))
        .open_graph(|og| og.image("https://example.com/p.png").image_alt("portrait"))
        .build()
        .to_head_string();
    assert!(html.contains("max-snippet:-1"));
    assert!(html.contains(r#"<meta property="og:image:alt" content="portrait">"#));
}

#[test]
fn canonical_and_alternate_urls_require_http_authorities() {
    for valid in [
        "HTTPS://example.com/",
        "https://%65xample.test/",
        "hTtP://user@example.test:8080/x#y",
        "https://[::1]:123/",
    ] {
        assert!(
            HeadBuilder::new()
                .canonical(valid)
                .alternate_locale("en", valid)
                .build()
                .validate()
                .is_ok(),
            "{valid}"
        );
    }
    for invalid in [
        "https://",
        "https:///path",
        "https://?q=1",
        "https://u@:80",
        "https://host:fish",
        "http://[bad]/",
        "http://host:65536",
        "http://bad host",
        "https://%host/",
        "https://256.1.1.1/",
        "https://%20/",
        "https://%2fexample.test/",
        "//host/",
    ] {
        assert!(
            HeadBuilder::new()
                .canonical(invalid)
                .build()
                .validate()
                .is_err(),
            "{invalid}"
        );
        assert!(
            HeadBuilder::new()
                .alternate_locale("en", invalid)
                .build()
                .validate()
                .is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn head_setters_replace_matching_names_in_place() {
    let link = LinkTag::new("icon", "old.ico")
        .attr("HREF", "second.ico")
        .href("new.ico")
        .attr("REL", "preload")
        .hreflang("en")
        .hreflang("fr");
    let meta = MetaTag::name_content("old", "first")
        .attr("NAME", "new")
        .attr("data-état", "ok")
        .try_attr("CONTENT", "last")
        .unwrap();
    let out = HeadBuilder::new()
        .link(link)
        .meta(meta)
        .build_validated()
        .unwrap()
        .to_head_string();
    assert!(out.contains(r#"<link rel="preload" href="new.ico" hreflang="fr">"#));
    assert!(out.contains(r#"<meta name="new" content="last" data-état="ok">"#));
}

const INVALID_ATTRIBUTE_NAMES: &[&str] = &[
    "",
    "display mode",
    "line\nbreak",
    "no/yes",
    "no=yes",
    "q\"",
    "q'",
    "x<",
    "x>",
    "x\0",
    "a\u{a0}b",
    "a\u{fdd0}",
    "a\u{fdef}",
    "a\u{fffe}",
    "a\u{1ffff}",
    "a\u{10ffff}",
];

#[test]
fn build_validated_rejects_invalid_meta_attribute_names() {
    for &name in INVALID_ATTRIBUTE_NAMES {
        let tag = MetaTag::name_content("description", "text")
            .attr(name, "")
            .try_attr("data-good", "ok")
            .unwrap();
        let result = HeadBuilder::new().meta(tag).build_validated();
        assert_eq!(
            result,
            Err(HeadValidationError::InvalidAttributeName),
            "{name:?}"
        );
    }
}

#[test]
fn build_validated_rejects_invalid_link_attribute_names() {
    for &name in INVALID_ATTRIBUTE_NAMES {
        let tag = LinkTag::new("icon", "/icon")
            .attr(name, "value")
            .href("/new");
        let result = HeadBuilder::new().link(tag).build_validated();
        assert_eq!(
            result,
            Err(HeadValidationError::InvalidAttributeName),
            "{name:?}"
        );
    }
}

#[test]
fn custom_attribute_names_are_checked_before_rendering() {
    for &name in INVALID_ATTRIBUTE_NAMES {
        assert!(MetaTag::new().try_attr(name, "bad").is_err());
        assert!(LinkTag::default().try_attr(name, "bad").is_err());
        let out = HeadBuilder::new()
            .meta(MetaTag::new().attr(name, "bad").attr("data-good", "ok"))
            .link(LinkTag::default().attr(name, "bad").attr("data-good", "ok"))
            .build()
            .to_head_string();
        assert!(out.contains(r#"<meta data-good="ok">"#));
        assert!(out.contains(r#"<link data-good="ok">"#));
    }
}

#[test]
fn structured_image_properties_precede_the_next_root_property() {
    let out = HeadBuilder::new()
        .open_graph(|og| {
            og.image("picture.png")
                .image_alt("portrait")
                .description("excerpt")
                .site_name("site")
                .locale("en_US")
        })
        .build()
        .to_head_string();
    assert!(out.contains(concat!(
        r#"<meta property="og:image" content="picture.png">"#,
        r#"<meta property="og:image:alt" content="portrait">"#,
        r#"<meta property="og:description" content="excerpt">"#
    )));
}
