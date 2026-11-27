#![cfg(feature = "head")]

use pretty_assertions::assert_eq;
use rs_html::{ColorSchemeHint, HeadBuilder};

#[test]
fn matches_minimal_marketing_head_golden() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Example Store")
        .description("Short search snippet for Example Store")
        .viewport("width=device-width,initial-scale=1")
        .canonical("https://example.com/")
        .robots(|robots| robots.index().follow())
        .build_validated()
        .expect("valid minimal head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/minimal_marketing.html").trim_end()
    );
}

#[test]
fn matches_article_head_golden() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Launch Post")
        .description("News-style article head")
        .canonical("https://example.com/blog/launch-post")
        .googlebot_news(|bot| bot.index().max_snippet(200))
        .open_graph(|og| {
            og.type_("article")
                .title("Launch Post")
                .description("News-style article head")
                .url("https://example.com/blog/launch-post")
                .image("https://cdn.example.com/launch.jpg")
                .article(|article| {
                    article
                        .published_time("2026-04-08T10:00:00Z")
                        .modified_time("2026-04-08T12:00:00Z")
                        .author("https://example.com/authors/alice")
                        .section("Launches")
                        .tag("release")
                })
        })
        .build_validated()
        .expect("valid article head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/article_page.html").trim_end()
    );
}

#[test]
fn matches_product_head_golden() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Widget Deluxe")
        .description("Short search snippet with social preview.")
        .canonical("https://example.com/products/widget-deluxe")
        .open_graph(|og| {
            og.type_("product")
                .title("Widget Deluxe")
                .description("Short search snippet with social preview.")
                .url("https://example.com/products/widget-deluxe")
                .image("https://cdn.example.com/widget-deluxe.jpg")
                .site_name("Example Store")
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
        .build_validated()
        .expect("valid product head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/product_page.html").trim_end()
    );
}

#[test]
fn matches_localized_head_golden() {
    let head = HeadBuilder::new()
        .canonical("https://example.com/fr-fr/produits/widget")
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
        .build_validated()
        .expect("valid localized head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/localized_page.html").trim_end()
    );
}

#[test]
fn matches_noindex_admin_head_golden() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Admin Dashboard")
        .robots(|robots| robots.noindex().nofollow().nosnippet().noimageindex())
        .googlebot(|bot| bot.noindex().nofollow().noimageindex())
        .notranslate()
        .build_validated()
        .expect("valid noindex admin head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/noindex_admin.html").trim_end()
    );
}

#[cfg(feature = "head-json-ld")]
#[test]
fn matches_json_ld_plus_og_head_golden() {
    use rs_json::{JsonLdDocument, JsonLdObject};

    let document = JsonLdDocument::from_object(
        JsonLdObject::new()
            .context("https://schema.org")
            .ty("Product")
            .field("name", "Widget Deluxe")
            .field("description", "Short search snippet with social preview.")
            .field("sku", "widget-deluxe-001"),
    );

    let head = HeadBuilder::new()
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
        .build_validated()
        .expect("valid json-ld head");

    assert_eq!(
        head.to_head_string(),
        include_str!("fixtures/head/json_ld_plus_og.html").trim_end()
    );
}
