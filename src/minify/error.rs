use crate::minify::js::TopLevelMode;
use thiserror::Error;

/// Collected non-fatal issues encountered while minifying HTML.
#[derive(Debug, Clone, Default)]
pub struct MinifyReport {
    warnings: Vec<MinifyWarning>,
}

impl MinifyReport {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn warnings(&self) -> &[MinifyWarning] {
        &self.warnings
    }

    #[must_use]
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    pub(crate) fn push_warning(&mut self, warning: MinifyWarning) {
        self.warnings.push(warning);
    }
}

/// Output from an infallible HTML minify run with collected warnings.
#[derive(Debug, Clone)]
pub struct MinifyOutput {
    code: Vec<u8>,
    report: MinifyReport,
}

impl MinifyOutput {
    pub(crate) fn new(code: Vec<u8>, report: MinifyReport) -> Self {
        Self { code, report }
    }

    #[must_use]
    pub fn code(&self) -> &[u8] {
        &self.code
    }

    #[must_use]
    pub fn report(&self) -> &MinifyReport {
        &self.report
    }

    #[must_use]
    pub fn warnings(&self) -> &[MinifyWarning] {
        self.report.warnings()
    }

    #[must_use]
    pub fn has_warnings(&self) -> bool {
        self.report.has_warnings()
    }

    #[must_use]
    pub fn into_code(self) -> Vec<u8> {
        self.code
    }

    #[must_use]
    pub fn into_parts(self) -> (Vec<u8>, MinifyReport) {
        (self.code, self.report)
    }

    /// # Errors
    ///
    /// Returns an error if the minified bytes are not valid UTF-8.
    pub fn into_string(self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.code)
    }
}

/// A non-fatal issue encountered while minifying embedded CSS or JavaScript.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MinifyWarning {
    #[error("HTML nesting exceeds 64 elements")]
    NestingLimit,
    #[error("could not minify CSS in <style>: input was not valid UTF-8")]
    InlineCssInvalidUtf8,
    #[error("could not minify CSS in <style>: parse failed: {message}")]
    InlineCssParse { message: String },
    #[error("could not minify CSS in <style>: transform failed: {message}")]
    InlineCssMinify { message: String },
    #[error("could not minify CSS in <style>: serialization failed: {message}")]
    InlineCssPrint { message: String },

    #[error("could not minify CSS in style attribute: input was not valid UTF-8")]
    StyleAttributeCssInvalidUtf8,
    #[error("could not minify CSS in style attribute: parse failed: {message}")]
    StyleAttributeCssParse { message: String },
    #[error("could not minify CSS in style attribute: serialization failed: {message}")]
    StyleAttributeCssPrint { message: String },

    #[error("could not minify inline JavaScript ({mode}): input was not valid UTF-8")]
    InlineJsInvalidUtf8 { mode: TopLevelMode },
    #[error("could not minify inline JavaScript ({mode}): {message}")]
    InlineJsMinify { mode: TopLevelMode, message: String },
}
