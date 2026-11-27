use rs_html::HeadBuilder;

fn main() {
    let head = HeadBuilder::new()
        .lang("en-US")
        .title("Example Store")
        .description("Short search snippet for Example Store")
        .canonical("https://example.com/")
        .robots(|robots| robots.index().follow())
        .build_validated()
        .expect("valid minimal SEO head");

    println!("{}", head.to_head_string());
}
