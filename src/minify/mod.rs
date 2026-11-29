#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::collapsible_if,
    clippy::doc_markdown,
    clippy::explicit_auto_deref,
    clippy::explicit_iter_loop,
    clippy::field_reassign_with_default,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::needless_lifetimes,
    clippy::needless_pass_by_value,
    clippy::needless_raw_string_hashes,
    clippy::non_std_lazy_statics,
    clippy::redundant_closure,
    clippy::redundant_else,
    clippy::struct_excessive_bools,
    clippy::struct_field_names,
    clippy::unnecessary_semicolon,
    clippy::wildcard_imports
)]

use crate::minify::ast::c14n::c14n_serialise_ast;
use crate::minify::content::minify_content;
use crate::minify::parse::content::parse_content;
use crate::minify::parse::{Code, ParseOpts};
use crate::spec::tag::EMPTY_SLICE;
use crate::spec::tag::ns::Namespace;
use std::io::Write;

pub(crate) mod ast;
#[path = "emit/attr.rs"]
pub(crate) mod attr;
#[path = "emit/bang.rs"]
pub(crate) mod bang;
pub(crate) mod cfg;
#[path = "emit/comment.rs"]
pub(crate) mod comment;
#[path = "emit/content.rs"]
pub(crate) mod content;
#[path = "emit/css.rs"]
pub(crate) mod css;
#[path = "emit/doctype.rs"]
pub(crate) mod doctype;
#[path = "emit/element.rs"]
pub(crate) mod element;
pub(crate) mod entity;
pub(crate) mod error;
pub(crate) mod r#gen;
#[path = "emit/instruction.rs"]
pub(crate) mod instruction;
#[path = "emit/js.rs"]
pub(crate) mod js;
pub(crate) mod parse;
#[path = "emit/rcdata.rs"]
pub(crate) mod rcdata;
pub(crate) mod tag;

pub use rs_stylis::Browsers as CssBrowsers;
use rs_stylis::{Features, Targets};

pub use cfg::Cfg;
pub use cfg::Cfg as Config;
pub use error::{MinifyOutput, MinifyReport, MinifyWarning};

/// Reusable HTML minifier configured for a set of CSS browser targets.
#[derive(Clone)]
pub struct Minifier {
    cfg: Cfg,
    css_targets: Targets,
}

impl Cfg {
    /// Configures the minimum browser versions for inline CSS. Each version is
    /// encoded as `(major << 16) | (minor << 8) | patch`. Enable `minify_css`
    /// to apply these targets to style blocks and style attributes. An empty
    /// set keeps the default min-/max- media query syntax.
    #[must_use]
    pub fn with_css_targets(self, browsers: CssBrowsers) -> Minifier {
        let css_targets = if browsers == CssBrowsers::default() {
            Targets {
                include: Features::MediaRangeSyntax | Features::MediaIntervalSyntax,
                ..Targets::default()
            }
        } else {
            browsers.into()
        };
        Minifier {
            cfg: self,
            css_targets,
        }
    }
}

/// Fluent builder for HTML minification.
#[derive(Clone, Default)]
pub struct Builder {
    cfg: Cfg,
}

impl Builder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn from_config(cfg: Cfg) -> Self {
        Self { cfg }
    }

    #[must_use]
    pub fn allow_noncompliant_unquoted_attribute_values(mut self, yes: bool) -> Self {
        self.cfg.allow_noncompliant_unquoted_attribute_values = yes;
        self
    }

    #[must_use]
    pub fn allow_optimal_entities(mut self, yes: bool) -> Self {
        self.cfg.allow_optimal_entities = yes;
        self
    }

    #[must_use]
    pub fn allow_removing_spaces_between_attributes(mut self, yes: bool) -> Self {
        self.cfg.allow_removing_spaces_between_attributes = yes;
        self
    }

    #[must_use]
    pub fn keep_closing_tags(mut self, yes: bool) -> Self {
        self.cfg.keep_closing_tags = yes;
        self
    }

    #[must_use]
    pub fn keep_comments(mut self, yes: bool) -> Self {
        self.cfg.keep_comments = yes;
        self
    }

    #[must_use]
    pub fn keep_html_and_head_opening_tags(mut self, yes: bool) -> Self {
        self.cfg.keep_html_and_head_opening_tags = yes;
        self
    }

    #[must_use]
    pub fn keep_input_type_text_attr(mut self, yes: bool) -> Self {
        self.cfg.keep_input_type_text_attr = yes;
        self
    }

    #[must_use]
    pub fn keep_ssi_comments(mut self, yes: bool) -> Self {
        self.cfg.keep_ssi_comments = yes;
        self
    }

    #[must_use]
    pub fn minify_css(mut self, yes: bool) -> Self {
        self.cfg.minify_css = yes;
        self
    }

    #[must_use]
    pub fn minify_doctype(mut self, yes: bool) -> Self {
        self.cfg.minify_doctype = yes;
        self
    }

    #[must_use]
    pub fn minify_js(mut self, yes: bool) -> Self {
        self.cfg.minify_js = yes;
        self
    }

    #[must_use]
    pub fn preserve_brace_template_syntax(mut self, yes: bool) -> Self {
        self.cfg.preserve_brace_template_syntax = yes;
        self
    }

    #[must_use]
    pub fn preserve_chevron_percent_template_syntax(mut self, yes: bool) -> Self {
        self.cfg.preserve_chevron_percent_template_syntax = yes;
        self
    }

    #[must_use]
    pub fn remove_bangs(mut self, yes: bool) -> Self {
        self.cfg.remove_bangs = yes;
        self
    }

    #[must_use]
    pub fn remove_processing_instructions(mut self, yes: bool) -> Self {
        self.cfg.remove_processing_instructions = yes;
        self
    }

    #[must_use]
    pub fn enable_possibly_noncompliant(mut self) -> Self {
        self.cfg.enable_possibly_noncompliant();
        self
    }

    #[must_use]
    pub fn build(self) -> Cfg {
        self.cfg
    }

    /// Builds a reusable minifier with the browser versions described by
    /// [`Cfg::with_css_targets`].
    #[must_use]
    pub fn build_with_css_targets(self, browsers: CssBrowsers) -> Minifier {
        self.cfg.with_css_targets(browsers)
    }

    #[must_use]
    pub fn config(&self) -> &Cfg {
        &self.cfg
    }

    #[must_use]
    pub fn minify(self, src: &[u8]) -> Vec<u8> {
        minify(src, &self.cfg)
    }

    #[must_use]
    pub fn minify_with_report(self, src: &[u8]) -> MinifyOutput {
        minify_with_report(src, &self.cfg)
    }

    #[must_use]
    pub fn minify_to_string(self, src: &str) -> String {
        String::from_utf8(self.minify(src.as_bytes()))
            .expect("html minifier only emits valid UTF-8")
    }
}

/// Minifies UTF-8 HTML code represented as bytes.
#[must_use]
pub fn minify(src: &[u8], cfg: &Cfg) -> Vec<u8> {
    minify_with_report(src, cfg).into_code()
}

/// Minifies UTF-8 HTML code represented as bytes and returns any collected
/// non-fatal warnings.
#[must_use]
pub fn minify_with_report(src: &[u8], cfg: &Cfg) -> MinifyOutput {
    cfg.clone()
        .with_css_targets(CssBrowsers::default())
        .minify_with_report(src)
}

impl Minifier {
    fn css_minify_options(&self) -> rs_stylis::MinifyOptions {
        rs_stylis::MinifyOptions {
            targets: self.css_targets,
            ..Default::default()
        }
    }

    fn css_printer_options(&self) -> rs_stylis::PrinterOptions<'static> {
        rs_stylis::PrinterOptions {
            targets: self.css_targets,
            minify: true,
            ..Default::default()
        }
    }

    /// Minifies HTML bytes with the configured options.
    #[must_use]
    pub fn minify(&self, src: &[u8]) -> Vec<u8> {
        self.minify_with_report(src).into_code()
    }

    /// Minifies HTML and returns its UTF-8 representation.
    #[must_use]
    pub fn minify_to_string(&self, src: &str) -> String {
        String::from_utf8(self.minify(src.as_bytes()))
            .expect("html minifier only emits valid UTF-8")
    }

    /// Minifies HTML bytes and collects non-fatal warnings.
    #[must_use]
    pub fn minify_with_report(&self, src: &[u8]) -> MinifyOutput {
        let cfg = &self.cfg;
        let mut code = Code::new_with_opts(
            src,
            ParseOpts {
                treat_brace_as_opaque: cfg.preserve_brace_template_syntax,
                treat_chevron_percent_as_opaque: cfg.preserve_chevron_percent_template_syntax,
            },
        );
        let parsed = parse_content(&mut code, Namespace::Html, EMPTY_SLICE, EMPTY_SLICE);
        let mut report = MinifyReport::default();
        if code.depth_exceeded {
            report.push_warning(MinifyWarning::NestingLimit);
            return MinifyOutput::new(src.to_vec(), report);
        }
        let mut out = Vec::with_capacity(src.len());
        minify_content(
            self,
            &mut report,
            &mut out,
            Namespace::Html,
            false,
            EMPTY_SLICE,
            parsed.children,
        );
        out.shrink_to_fit();
        MinifyOutput::new(out, report)
    }
}

/// Minifies UTF-8 HTML code and returns a `String`.
#[must_use]
pub fn minify_to_string(src: &str, cfg: &Cfg) -> String {
    String::from_utf8(minify(src.as_bytes(), cfg)).expect("html minifier only emits valid UTF-8")
}

/// Canonicalizes HTML without applying the minification heuristics.
///
/// # Errors
///
/// Returns any error produced by `out` while writing the canonicalized HTML.
pub fn canonicalize<T: Write>(out: &mut T, src: &[u8]) -> std::io::Result<()> {
    let mut code = Code::new(src);
    let parsed = parse_content(&mut code, Namespace::Html, EMPTY_SLICE, EMPTY_SLICE);
    if code.depth_exceeded {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "HTML nesting exceeds 64 elements",
        ));
    }
    for child in parsed.children {
        c14n_serialise_ast(out, &child)?;
    }
    Ok(())
}
