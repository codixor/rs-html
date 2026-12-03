#![allow(clippy::struct_excessive_bools)]

use serde::Deserialize;
use std::collections::BTreeMap;
use std::env;
use std::fmt::Write;
use std::fs;
use std::ops::{Add, BitAnd, BitOr};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Hash, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum HtmlDataNamespace {
    Html,
    Svg,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HtmlDataAttrConfig {
    #[serde(default)]
    boolean: bool,
    #[serde(default)]
    case_insensitive: bool,
    #[serde(default)]
    collapse: bool,
    default_value: Option<String>,
    #[serde(default)]
    redundant_if_empty: bool,
    #[serde(default)]
    trim: bool,
}

#[derive(Deserialize)]
struct HtmlData {
    tags: BTreeMap<HtmlDataNamespace, Vec<String>>,
    attributes: BTreeMap<String, BTreeMap<HtmlDataNamespace, BTreeMap<String, HtmlDataAttrConfig>>>,
}

#[derive(Deserialize)]
struct HtmlEntitySpec {
    characters: String,
}

fn gen_attr_min_struct(
    HtmlDataAttrConfig {
        boolean,
        case_insensitive,
        collapse,
        default_value,
        redundant_if_empty,
        trim,
    }: &HtmlDataAttrConfig,
) -> String {
    let default_value = default_value
        .as_ref()
        .map_or_else(|| "None".to_string(), |v| format!(r#"Some(b"{v}")"#));
    format!(
        r"
      AttributeMinification {{
        boolean: {boolean},
        case_insensitive: {case_insensitive},
        collapse: {collapse},
        default_value: {default_value},
        redundant_if_empty: {redundant_if_empty},
        trim: {trim},
      }}
    "
    )
}

#[allow(clippy::too_many_lines)]
fn gen_attrs_rs(html_data: &HtmlData) -> String {
    let _ = &html_data.tags;
    let mut code = r"
use crate::spec::tag::ns::Namespace;

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy)]
pub struct AttributeMinification {
    pub boolean: bool,
    pub case_insensitive: bool,
    pub collapse: bool,
    pub default_value: Option<&'static [u8]>,
    pub redundant_if_empty: bool,
    pub trim: bool,
}

#[derive(Clone, Copy)]
struct AttrRule {
    attr: &'static [u8],
    ns: Namespace,
    tag: Option<&'static [u8]>,
    min: AttributeMinification,
}

pub struct AttrMap(&'static [AttrRule]);

impl AttrMap {
    pub fn get(&self, ns: Namespace, tag: &[u8], attr: &[u8]) -> Option<&AttributeMinification> {
        let start = self.0.partition_point(|rule| rule.attr < attr);
        let end = start + self.0[start..].partition_point(|rule| rule.attr <= attr);

        if start == end {
            return None;
        }

        let mut fallback = None;
        for rule in &self.0[start..end] {
            if rule.ns != ns {
                continue;
            }

            match rule.tag {
                Some(rule_tag) if rule_tag == tag => return Some(&rule.min),
                None => fallback = Some(&rule.min),
                _ => {}
            }
        }

        fallback
    }
}

static ATTR_RULES: &[AttrRule] = &[
"
    .to_string();

    for (attr_name, namespaces) in &html_data.attributes {
        for ns in [HtmlDataNamespace::Html, HtmlDataNamespace::Svg] {
            let Some(tags_map) = namespaces.get(&ns) else {
                continue;
            };

            for (tag_name, tag_attr) in tags_map {
                // The upstream snapshot treats every empty input value as redundant.
                // A checked radio or checkbox without a value submits "on".
                let mut rule = tag_attr.clone();
                match (ns, tag_name.as_str(), attr_name.as_str()) {
                    (HtmlDataNamespace::Html, "input", "value") => rule.redundant_if_empty = false,
                    // The enumerated hidden attribute also supports "until-found".
                    (HtmlDataNamespace::Html, "*", "hidden") => rule.boolean = false,
                    _ => {}
                }
                let ns_name = match ns {
                    HtmlDataNamespace::Html => "Html",
                    HtmlDataNamespace::Svg => "Svg",
                };
                let tag_expr = if tag_name == "*" {
                    "None".to_string()
                } else {
                    format!(r#"Some(b"{tag_name}")"#)
                };
                writeln!(
                    &mut code,
                    r#"    AttrRule {{ attr: b"{attr_name}", ns: Namespace::{ns_name}, tag: {tag_expr}, min: {} }},"#,
                    gen_attr_min_struct(&rule)
                )
                .unwrap();
            }
        }
    }

    code.push_str(
        r"];

pub static ATTRS: AttrMap = AttrMap(ATTR_RULES);
",
    );
    code
}

#[derive(Clone, Copy)]
struct CodePoints([bool; 256]);

fn c(c: u8) -> CodePoints {
    CodePoints::new() & c
}

impl CodePoints {
    fn new() -> Self {
        Self([false; 256])
    }

    fn contains(&self, v: u8) -> bool {
        self.0[v as usize]
    }
}

impl<I: IntoIterator<Item = u8>> Add<I> for CodePoints {
    type Output = Self;

    fn add(self, rhs: I) -> Self::Output {
        let mut lut = self.0;
        for v in rhs {
            lut[v as usize] = true;
        }
        CodePoints(lut)
    }
}

impl BitAnd<u8> for CodePoints {
    type Output = Self;

    fn bitand(self, rhs: u8) -> Self::Output {
        let mut lut = self.0;
        lut[rhs as usize] = true;
        CodePoints(lut)
    }
}

impl BitOr<CodePoints> for CodePoints {
    type Output = Self;

    fn bitor(self, rhs: CodePoints) -> Self::Output {
        let mut lut = self.0;
        for (i, v) in rhs.0.iter().enumerate() {
            if *v {
                lut[i] = true;
            }
        }
        CodePoints(lut)
    }
}

impl<I: IntoIterator<Item = u8>> From<I> for CodePoints {
    fn from(value: I) -> Self {
        CodePoints::new() + value
    }
}

fn gen_codepoints_rs() -> String {
    let whitespace: CodePoints = [0x09u8, 0x0a, 0x0c, 0x0d, 0x20].into();
    let c0_control: CodePoints = (0u8..=0x1f).into();
    let control = c0_control + (0x7f..=0x9f);
    let digit: CodePoints = (b'0'..=b'9').into();
    let upper_hex_alpha: CodePoints = (b'A'..=b'F').into();
    let lower_hex_alpha: CodePoints = (b'a'..=b'f').into();
    let hex_digit = digit | upper_hex_alpha | lower_hex_alpha;
    let upper_alpha: CodePoints = (b'A'..=b'Z').into();
    let lower_alpha: CodePoints = (b'a'..=b'z').into();
    let alpha = upper_alpha | lower_alpha;
    let alphanumeric_or_equals = digit | alpha & b'=';

    let whitespace_or_slash = whitespace & b'/';
    let whitespace_or_slash_or_equals = whitespace_or_slash & b'=';
    let whitespace_or_slash_or_equals_or_right_chevron = whitespace_or_slash_or_equals & b'>';

    let double_quote = c(b'"');
    let single_quote = c(b'\'');
    let whatwg_attr_name_char: CodePoints = (0..=255)
        .filter(|&c| match c {
            b' ' | b'"' | b'\'' | b'>' | b'/' | b'=' => false,
            c if control.contains(c) => false,
            _ => true,
        })
        .into();
    let attr_quote = double_quote | single_quote;
    let not_unquoted_attr_val_char = whitespace & b'>';

    let mut code = r"
pub struct Lookup {
    table: [bool; 256],
}

impl std::ops::Index<u8> for Lookup {
    type Output = bool;

    fn index(&self, c: u8) -> &Self::Output {
        &self.table[c as usize]
    }
}
"
    .to_string();

    for (name, cp) in [
        ("WHITESPACE", whitespace),
        ("DIGIT", digit),
        ("UPPER_HEX_ALPHA", upper_hex_alpha),
        ("LOWER_HEX_ALPHA", lower_hex_alpha),
        ("HEX_DIGIT", hex_digit),
        ("ALPHANUMERIC_OR_EQUALS", alphanumeric_or_equals),
        ("WHITESPACE_OR_SLASH", whitespace_or_slash),
        (
            "WHITESPACE_OR_SLASH_OR_EQUALS_OR_RIGHT_CHEVRON",
            whitespace_or_slash_or_equals_or_right_chevron,
        ),
        ("WHATWG_ATTR_NAME_CHAR", whatwg_attr_name_char),
        ("DOUBLE_QUOTE", double_quote),
        ("SINGLE_QUOTE", single_quote),
        ("ATTR_QUOTE", attr_quote),
        ("NOT_UNQUOTED_ATTR_VAL_CHAR", not_unquoted_attr_val_char),
    ] {
        write!(
            &mut code,
            r"
pub static {name}: &Lookup = &Lookup {{
    table: {:?},
}};
",
            cp.0
        )
        .unwrap();
    }

    code
}

#[allow(clippy::too_many_lines)]
fn gen_html_entity_tables_rs(entities: &BTreeMap<String, HtmlEntitySpec>) -> String {
    let ordered_entities: Vec<_> = entities
        .iter()
        .map(|(name, entity)| {
            let raw_name = name
                .strip_prefix('&')
                .expect("entity keys from entities.json always start with '&'");
            (raw_name, entity.characters.as_str())
        })
        .collect();
    let mut exact_entities = ordered_entities.clone();
    exact_entities.sort_unstable_by(|(lhs_name, _), (rhs_name, _)| {
        lhs_name.as_bytes()[0]
            .cmp(&rhs_name.as_bytes()[0])
            .then(lhs_name.len().cmp(&rhs_name.len()))
            .then(lhs_name.as_bytes().cmp(rhs_name.as_bytes()))
    });
    let max_name_len = exact_entities
        .iter()
        .map(|(raw_name, _)| raw_name.len())
        .max()
        .unwrap_or(0);
    let bucket_stride = max_name_len + 1;
    let mut exact_buckets = vec![(0u16, 0u16); (usize::from(u8::MAX) + 1) * bucket_stride];
    let mut exact_index = 0usize;
    for first_byte in u8::MIN..=u8::MAX {
        for name_len in 0..=max_name_len {
            let bucket_start = exact_index;
            while exact_index < exact_entities.len()
                && exact_entities[exact_index].0.as_bytes()[0] == first_byte
                && exact_entities[exact_index].0.len() == name_len
            {
                exact_index += 1;
            }
            let bucket_index = usize::from(first_byte) * bucket_stride + name_len;
            exact_buckets[bucket_index] = (
                u16::try_from(bucket_start).expect("entity table fits into u16"),
                u16::try_from(exact_index).expect("entity table fits into u16"),
            );
        }
    }
    assert_eq!(exact_index, exact_entities.len());

    let mut code = String::from(
        "/// The table of HTML named entities ordered by the raw entity names.\n\
///\n\
/// Source: <https://html.spec.whatwg.org/entities.json>\n\
///\n\
/// This table keeps the full WHATWG entity key set, including the legacy\n\
/// no-semicolon aliases alongside their semicolon forms.\n",
    );
    writeln!(
        &mut code,
        "pub static NAMED_ENTITIES: [(&[u8], &str); {}] = [",
        entities.len()
    )
    .unwrap();

    for (raw_name, characters) in &ordered_entities {
        writeln!(
            &mut code,
            "    (b\"{}\", \"{}\"),",
            raw_name.escape_default(),
            characters.escape_default()
        )
        .unwrap();
    }

    code.push_str("];\n\n");
    writeln!(
        &mut code,
        "pub const MAX_NAMED_ENTITY_NAME_LEN: usize = {max_name_len};"
    )
    .unwrap();
    code.push('\n');
    writeln!(
        &mut code,
        "pub const EXACT_NAMED_ENTITY_BUCKET_STRIDE: usize = {bucket_stride};"
    )
    .unwrap();
    code.push('\n');
    code.push_str(
        "/// The exact-lookup table of named entities grouped by first byte and raw name length.\n",
    );
    writeln!(
        &mut code,
        "pub static EXACT_NAMED_ENTITIES: [(&[u8], &str); {}] = [",
        exact_entities.len()
    )
    .unwrap();
    for (raw_name, characters) in &exact_entities {
        writeln!(
            &mut code,
            "    (b\"{}\", \"{}\"),",
            raw_name.escape_default(),
            characters.escape_default()
        )
        .unwrap();
    }
    code.push_str("];\n\n");
    code.push_str(
        "/// Index ranges into `EXACT_NAMED_ENTITIES`, keyed by `first_byte * EXACT_NAMED_ENTITY_BUCKET_STRIDE + raw_name_len`.\n",
    );
    writeln!(
        &mut code,
        "pub static EXACT_NAMED_ENTITY_BUCKETS: [(u16, u16); {}] = [",
        exact_buckets.len()
    )
    .unwrap();
    for (start, end) in exact_buckets {
        writeln!(&mut code, "    ({start}, {end}),").unwrap();
    }
    code.push_str("];\n");
    code
}

fn read_json<T>(path: &Path) -> T
where
    T: for<'de> Deserialize<'de>,
{
    let bytes =
        fs::read(path).unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    serde_json::from_slice(&bytes)
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn write_generated(path: &Path, contents: String, check: bool) -> bool {
    let mut contents = contents;
    if !contents.ends_with('\n') {
        contents.push('\n');
    }

    let current = fs::read_to_string(path).ok();
    if current.as_deref() == Some(contents.as_str()) {
        return false;
    }

    if check {
        println!("needs update: {}", path.display());
        true
    } else {
        fs::write(path, contents)
            .unwrap_or_else(|err| panic!("failed to write {}: {err}", path.display()));
        println!("updated: {}", path.display());
        true
    }
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn main() {
    let check = env::args().skip(1).any(|arg| arg == "--check");
    let root = manifest_dir();
    let upstream_dir = root.join("data/upstream");
    let gen_dir = root.join("src/minify/gen");

    let html_data: HtmlData = read_json(&upstream_dir.join("html-data_2023013104.0.0.json"));
    let entities: BTreeMap<String, HtmlEntitySpec> = read_json(&upstream_dir.join("entities.json"));

    let mut changed = false;
    changed |= write_generated(
        &root.join("src/decode/html_entity/tables.rs"),
        gen_html_entity_tables_rs(&entities),
        check,
    );
    changed |= write_generated(&gen_dir.join("attrs.rs"), gen_attrs_rs(&html_data), check);
    changed |= write_generated(&gen_dir.join("codepoints.rs"), gen_codepoints_rs(), check);

    if check && changed {
        std::process::exit(1);
    }
}
