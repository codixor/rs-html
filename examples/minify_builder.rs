use rs_html::MinifyBuilder;

fn main() {
    let out = MinifyBuilder::new()
        .minify_css(true)
        .minify_js(true)
        .minify_to_string(
            r#"
            <style>.a { color: red; }</style>
            <script>console.log(1 + 2);</script>
            <div style="color: red"> hello </div>
            "#,
        );

    println!("{out}");
}
