use rs_html::HeadBuilder;
use rs_json::{JsonLdDocument, JsonLdObject};

fn main() {
    let document = JsonLdDocument::from_object(
        JsonLdObject::new()
            .context("https://schema.org")
            .ty("Organization")
            .field("name", "Example Store")
            .field("url", "https://example.com"),
    );

    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Example Store")
        .canonical("https://example.com/")
        .json_ld_document(&document)
        .expect("json-ld serialization should succeed")
        .build_validated()
        .expect("valid json-ld head");

    println!("{}", head.to_head_string());
}
