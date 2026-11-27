use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn gen_unicode_case_tables_rs(input: &str) -> String {
    let mut entries = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let mut parts = line.split_whitespace();
        let from = parts
            .next()
            .unwrap_or_else(|| panic!("missing source codepoint in {line:?}"));
        let to = parts
            .next()
            .unwrap_or_else(|| panic!("missing folded mapping in {line:?}"));

        entries.push((from.to_string(), to.to_string()));
    }

    let mut code = String::from(
        "/// The table of full Unicode case-folding mappings ordered by source scalar value.\n\
///\n\
/// Source: `data/upstream/unicode_case_foldings.txt`\n\
pub static UNICODE_CASE_FOLDINGS: [(char, &str); ",
    );
    code.push_str(&entries.len().to_string());
    code.push_str("] = [\n");

    for (from, to) in entries {
        code.push_str("    ('");
        code.push_str(&from);
        code.push_str("', \"");
        code.push_str(&to);
        code.push_str("\"),\n");
    }

    code.push_str("];\n");
    code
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
    let source = root.join("data/upstream/unicode_case_foldings.txt");
    let target = root.join("src/decode/unicode_case/tables.rs");
    let input = fs::read_to_string(&source)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", source.display()));

    let changed = write_generated(&target, gen_unicode_case_tables_rs(&input), check);
    if check && changed {
        std::process::exit(1);
    }
}
