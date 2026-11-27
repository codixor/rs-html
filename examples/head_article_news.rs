use rs_html::HeadBuilder;

fn main() {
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

    println!("{}", head.to_head_string());
}
