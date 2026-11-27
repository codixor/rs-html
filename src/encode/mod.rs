//! Public HTML encoding entry points.
//!
//! This module groups the crate's context-aware encoders for:
//!
//! - ordinary text and attribute escaping
//! - raw-text element bodies such as `<script>` and `<style>`
//! - HTML comments

mod element;
mod html_entity;

pub use element::*;
pub use html_entity::*;
