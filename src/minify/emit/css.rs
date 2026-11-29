use crate::minify::Minifier;
use crate::minify::error::{MinifyReport, MinifyWarning};
use crate::whitespace::trimmed;
use rs_stylis::{ParserOptions as CssParserOptions, StyleSheet};
use std::str::from_utf8;

pub fn minify_css(minifier: &Minifier, report: &mut MinifyReport, out: &mut Vec<u8>, code: &[u8]) {
    let cfg = &minifier.cfg;
    if cfg.minify_css {
        let Ok(source) = from_utf8(code) else {
            report.push_warning(MinifyWarning::InlineCssInvalidUtf8);
            out.extend_from_slice(trimmed(code));
            return;
        };

        let result = match StyleSheet::parse(source, CssParserOptions::default()) {
            Ok(mut sty) => match sty.minify(minifier.css_minify_options()) {
                Ok(()) => match sty.to_css(minifier.css_printer_options()) {
                    Ok(out) => Some(out.code),
                    Err(err) => {
                        report.push_warning(MinifyWarning::InlineCssPrint {
                            message: err.to_string(),
                        });
                        None
                    }
                },
                Err(err) => {
                    report.push_warning(MinifyWarning::InlineCssMinify {
                        message: err.to_string(),
                    });
                    None
                }
            },
            Err(err) => {
                report.push_warning(MinifyWarning::InlineCssParse {
                    message: err.to_string(),
                });
                None
            }
        };

        if let Some(min) = result
            && (minifier.css_targets.browsers.is_some() || min.len() < code.len())
            && !min
                .as_bytes()
                .windows(7)
                .any(|s| s.eq_ignore_ascii_case(b"</style"))
        {
            out.extend_from_slice(min.as_bytes());
            return;
        };
    }
    out.extend_from_slice(trimmed(code));
}
