use crate::cfg::Cfg;
use crate::minify::error::{MinifyReport, MinifyWarning};
use crate::whitespace::trimmed;
use rs_js::minify as minify_source;
use std::fmt;

/// Represents the mode in which JavaScript should be parsed and minified
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopLevelMode {
    /// Parse as a global script
    Global,
    /// Parse as an ES module
    Module,
}

impl fmt::Display for TopLevelMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => f.write_str("script"),
            Self::Module => f.write_str("module"),
        }
    }
}

pub fn minify_js(
    cfg: &Cfg,
    report: &mut MinifyReport,
    mode: TopLevelMode,
    out: &mut Vec<u8>,
    code: &[u8],
) {
    if cfg.minify_js {
        let Ok(source_text) = std::str::from_utf8(code) else {
            report.push_warning(MinifyWarning::InlineJsInvalidUtf8 { mode });
            out.extend_from_slice(trimmed(code));
            return;
        };

        let builder = match mode {
            TopLevelMode::Module => minify_source("inline.mjs", source_text).module(),
            TopLevelMode::Global => minify_source("inline.js", source_text).javascript(),
        };
        match builder.without_csp().code() {
            Ok(minified)
                if minified.len() < code.len()
                    && ![b"</script".as_slice(), b"<script", b"<!--"]
                        .iter()
                        .any(|marker| {
                            minified
                                .as_bytes()
                                .windows(marker.len())
                                .any(|part| part.eq_ignore_ascii_case(marker))
                        }) =>
            {
                out.extend_from_slice(minified.as_bytes());
                return;
            }
            Ok(_) => {}
            Err(err) => {
                report.push_warning(MinifyWarning::InlineJsMinify {
                    mode,
                    message: err.to_string(),
                });
            }
        }
    }
    // Fall back to trimmed original code
    out.extend_from_slice(trimmed(code));
}
