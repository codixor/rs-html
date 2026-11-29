use super::rcdata::minify_rcdata;
use crate::ast::NodeData;
use crate::ast::ScriptOrStyleLang;
use crate::entity::encode::encode_entities;
use crate::minify::Minifier;
use crate::minify::bang::minify_bang;
use crate::minify::comment::minify_comment;
use crate::minify::css::minify_css;
use crate::minify::doctype::minify_doctype;
use crate::minify::element::minify_element;
use crate::minify::error::MinifyReport;
use crate::minify::instruction::minify_instruction;
use crate::minify::js::TopLevelMode;
use crate::minify::js::minify_js;
use crate::pattern::Replacer;
use crate::spec::tag::ns::Namespace;
use crate::spec::tag::whitespace::WhitespaceMinification;
use crate::spec::tag::whitespace::get_whitespace_minification_for_tag;
use crate::whitespace::collapse_whitespace;
use crate::whitespace::is_all_whitespace;
use crate::whitespace::left_trim;
use crate::whitespace::right_trim;
use aho_corasick::AhoCorasickBuilder;
use aho_corasick::MatchKind;
use once_cell::sync::Lazy;

fn build_optimal_chevron_replacer() -> Replacer {
    let mut patterns = Vec::<Vec<u8>>::new();
    let mut replacements = Vec::<Vec<u8>>::new();

    // Replace all `<` with a `&LT` if it's followed by an ASCII letter, `/`, `!`, or `?`.
    for c in 0u8..128u8 {
        // TODO Create single lookup.
        if c.is_ascii_alphabetic() || c == b'/' || c == b'!' || c == b'?' {
            patterns.push(vec![b'<', c]);
            replacements.push(vec![b'&', b'L', b'T', c]);
        };
    }

    Replacer::new(
        AhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostLongest)
            .build(patterns)
            .unwrap(),
        replacements,
    )
}

fn build_whatwg_chevron_replacer() -> Replacer {
    Replacer::new(
        AhoCorasickBuilder::new().build(["<"]).unwrap(),
        vec!["&lt;".into()],
    )
}

static OPTIMAL_CHEVRON_REPLACER: Lazy<Replacer> = Lazy::new(|| build_optimal_chevron_replacer());
static WHATWG_CHEVRON_REPLACER: Lazy<Replacer> = Lazy::new(|| build_whatwg_chevron_replacer());

// Unknown elements (including custom elements) may participate in inline layout.
fn inline_boundary(node: &NodeData) -> Option<bool> {
    match node {
        NodeData::Element { name, .. }
            if matches!(
                name.as_slice(),
                b"head"
                    | b"script"
                    | b"style"
                    | b"link"
                    | b"meta"
                    | b"title"
                    | b"base"
                    | b"template"
            ) =>
        {
            None
        }
        NodeData::Element { name, .. } => Some(!matches!(
            name.as_slice(),
            b"address"
                | b"article"
                | b"aside"
                | b"blockquote"
                | b"body"
                | b"br"
                | b"caption"
                | b"dd"
                | b"details"
                | b"dialog"
                | b"div"
                | b"dl"
                | b"dt"
                | b"fieldset"
                | b"figcaption"
                | b"figure"
                | b"footer"
                | b"form"
                | b"h1"
                | b"h2"
                | b"h3"
                | b"h4"
                | b"h5"
                | b"h6"
                | b"header"
                | b"hgroup"
                | b"hr"
                | b"li"
                | b"main"
                | b"menu"
                | b"nav"
                | b"ol"
                | b"p"
                | b"pre"
                | b"section"
                | b"table"
                | b"tbody"
                | b"td"
                | b"tfoot"
                | b"th"
                | b"thead"
                | b"tr"
                | b"ul"
        )),
        NodeData::Text { value } if !is_all_whitespace(value) => Some(true),
        NodeData::Opaque { .. } => Some(true),
        _ => None,
    }
}

// Visit each run of whitespace and non-rendering nodes once. A missing
// boundary at either end of the parent behaves like a block boundary.
fn trim_layout_whitespace(nodes: &mut [NodeData]) {
    let mut start = 0;
    let mut previous_inline = false;
    for end in 0..=nodes.len() {
        let next_inline = match nodes.get(end) {
            None => false,
            Some(node) => match inline_boundary(node) {
                Some(inline) => inline,
                None => continue,
            },
        };
        if !(previous_inline && next_inline) {
            for node in &mut nodes[start..end] {
                if let NodeData::Text { value } = node {
                    value.clear();
                }
            }
        }
        start = end + 1;
        previous_inline = next_inline;
    }
}

#[allow(clippy::too_many_lines)]
pub fn minify_content(
    minifier: &Minifier,
    report: &mut MinifyReport,
    out: &mut Vec<u8>,
    ns: Namespace,
    descendant_of_pre: bool,
    // Use empty slice if none.
    parent: &[u8],
    mut nodes: Vec<NodeData>,
) {
    let cfg = &minifier.cfg;
    let &WhitespaceMinification {
        collapse,
        destroy_whole,
        trim,
    } = get_whitespace_minification_for_tag(ns, parent, descendant_of_pre);

    if destroy_whole && ns == Namespace::Html {
        trim_layout_whitespace(&mut nodes);
    }

    // TODO Document or fix: even though bangs/comments/etc. don't affect layout, we don't collapse/destroy-whole/trim combined text nodes across bangs/comments/etc., as that's too complex and is ambiguous about which nodes should whitespace be deleted from.
    let mut found_first_text_or_elem = false;
    let mut index_of_last_nonempty_text_or_elem: isize = -1;
    let mut index_of_last_text_or_elem: isize = -1;
    for i in 0..nodes.len() {
        let (previous_nodes, next_nodes) = nodes.split_at_mut(i);
        let n = &mut next_nodes[0];
        match n {
            NodeData::Element { name, .. } => {
                if index_of_last_nonempty_text_or_elem > -1 {
                    if let NodeData::Element {
                        next_sibling_element_name,
                        ..
                    } = &mut previous_nodes[index_of_last_nonempty_text_or_elem as usize]
                    {
                        debug_assert_eq!(next_sibling_element_name.len(), 0);
                        next_sibling_element_name.extend_from_slice(name);
                    };
                };
                found_first_text_or_elem = true;
                index_of_last_nonempty_text_or_elem = i as isize;
                index_of_last_text_or_elem = i as isize;
            }
            NodeData::Text { value } => {
                if !found_first_text_or_elem {
                    // This is the first element or text node, and it's a text node.
                    found_first_text_or_elem = true;
                    if trim {
                        left_trim(value);
                    };
                };
                // Our parser is guaranteed to output contiguous text as a single node,
                // so the adjacent nodes to a text node (not counting comments/bangs/etc.) should be elements.
                // TODO debug_assert this and add tests.
                if destroy_whole && ns != Namespace::Html && is_all_whitespace(value) {
                    value.clear();
                } else if collapse {
                    collapse_whitespace(value);
                };
                // Set AFTER processing.
                index_of_last_text_or_elem = i as isize;
                if !value.is_empty() {
                    index_of_last_nonempty_text_or_elem = i as isize;
                };
            }
            _ => {}
        };
    }
    if trim && index_of_last_text_or_elem > -1 {
        if let NodeData::Text { value } =
            nodes.get_mut(index_of_last_text_or_elem as usize).unwrap()
        {
            right_trim(value);
        };
    }

    for (i, c) in nodes.into_iter().enumerate() {
        match c {
            NodeData::Bang { code, ended } => minify_bang(cfg, out, &code, ended),
            NodeData::Comment { code, ended } => minify_comment(cfg, out, &code, ended),
            NodeData::Doctype { legacy, ended } => minify_doctype(cfg, out, &legacy, ended),
            NodeData::Element {
                attributes,
                children,
                closing_tag,
                name,
                namespace: child_ns,
                next_sibling_element_name,
            } => minify_element(
                minifier,
                report,
                out,
                descendant_of_pre,
                child_ns,
                parent,
                &next_sibling_element_name,
                (i as isize) == index_of_last_nonempty_text_or_elem,
                &name,
                attributes,
                closing_tag,
                children,
            ),
            NodeData::Instruction { code, ended } => minify_instruction(cfg, out, &code, ended),
            NodeData::RcdataContent { typ, text } => minify_rcdata(cfg, out, typ, &text),
            NodeData::ScriptOrStyleContent { code, lang: _ } if code.is_empty() => {}
            NodeData::ScriptOrStyleContent { code, lang } => match lang {
                ScriptOrStyleLang::CSS => minify_css(minifier, report, out, &code),
                ScriptOrStyleLang::Data => out.extend_from_slice(&code),
                ScriptOrStyleLang::JS => {
                    minify_js(cfg, report, TopLevelMode::Global, out, &code);
                }
                ScriptOrStyleLang::JSModule => {
                    minify_js(cfg, report, TopLevelMode::Module, out, &code);
                }
            },
            NodeData::Text { value } => {
                let min = encode_entities(&value, false);
                let min = if cfg.allow_optimal_entities {
                    OPTIMAL_CHEVRON_REPLACER.replace_all(&min)
                } else {
                    WHATWG_CHEVRON_REPLACER.replace_all(&min)
                };
                out.extend_from_slice(&min);
            }
            NodeData::Opaque { raw_source } => out.extend_from_slice(&raw_source),
        };
    }
}
