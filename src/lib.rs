#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod decode;
mod encode;
mod functions;
#[cfg(feature = "head")]
pub mod head;
#[cfg(feature = "minify")]
pub mod minify;
#[cfg(feature = "rayon")]
mod parallel;
#[cfg(feature = "minify")]
pub(crate) mod pattern;
mod quoted;
#[cfg(feature = "minify")]
pub(crate) mod spec;
#[cfg(feature = "minify")]
pub(crate) mod whitespace;

pub use decode::*;
pub use encode::*;
#[cfg(feature = "head")]
pub use head::{
    ColorSchemeHint, Direction as HeadDirection, Head, HeadBuilder, HeadDocumentMeta,
    HeadLocalization, HeadValidationError, InvalidAttributeName, LinkTag, MaxImagePreview, MetaTag,
    OpenGraph, OpenGraphArticle, OpenGraphMedia, RobotsDirectives, TwitterApp, TwitterCard,
    TwitterCardKind, TwitterPlayer,
};
#[cfg(feature = "minify")]
pub use minify::{
    Builder, Builder as MinifyBuilder, Cfg, Cfg as MinifyCfg, Config, Config as MinifyConfig,
    CssBrowsers, Minifier, MinifyOutput, MinifyReport, MinifyWarning, canonicalize, minify,
    minify_to_string, minify_with_report,
};
#[cfg(feature = "rayon")]
pub use parallel::*;

#[cfg(feature = "minify")]
pub(crate) use minify::{ast, entity, parse, tag};
#[cfg(feature = "minify")]
pub(crate) mod cfg {
    pub use crate::minify::cfg::*;
}

#[cfg(feature = "minify")]
/// British-English alias retained at the root for older callers.
///
/// # Errors
///
/// Returns any error produced by `out` while writing canonicalized HTML.
pub fn canonicalise<T: std::io::Write>(out: &mut T, src: &[u8]) -> std::io::Result<()> {
    crate::minify::canonicalize(out, src)
}
