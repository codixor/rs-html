use crate::ast::NodeData;
use crate::ast::ScriptOrStyleLang;
use crate::parse::Code;
use crate::parse::content::ParsedContent;
use aho_corasick::AhoCorasick;
use aho_corasick::AhoCorasickBuilder;
use once_cell::sync::Lazy;

static END: Lazy<AhoCorasick> = Lazy::new(|| {
    AhoCorasickBuilder::new()
        .ascii_case_insensitive(true)
        .build(["</script"])
        .unwrap()
});

pub fn parse_script_content(code: &mut Code, lang: ScriptOrStyleLang) -> ParsedContent {
    let (len, closing_tag_omitted) = code.raw_text_extent(&END);
    ParsedContent {
        closing_tag_omitted,
        children: vec![NodeData::ScriptOrStyleContent {
            code: code.copy_and_shift(len),
            lang,
        }],
    }
}
