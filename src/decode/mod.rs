//! Public HTML decoding entry points.
//!
//! This module exposes both entity decoders and raw-text element decoders. The
//! same functions are re-exported from the crate root for direct `rs_html::...`
//! use.

mod element;
pub(crate) mod html_entity;
mod unicode_case;

pub use element::*;
pub use html_entity::*;
pub use unicode_case::*;
