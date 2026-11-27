use rs_html::MinifyCfg;

fn main() {
    let cfg = MinifyCfg::default();
    let html = "<div>  hello <span> world </span> </div>";
    let out = rs_html::minify::minify_to_string(html, &cfg);

    println!("{out}");
}
