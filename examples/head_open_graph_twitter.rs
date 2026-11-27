use rs_html::{ColorSchemeHint, HeadBuilder};

fn main() {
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
        .expect("valid social head");

    println!("{}", head.to_head_string());
}
