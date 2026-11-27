use rs_html::HeadBuilder;

fn main() {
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
        .expect("valid localized ecommerce head");

    println!("{}", head.to_head_string());
}
