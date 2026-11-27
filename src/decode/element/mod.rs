//! Decoders for parser-sensitive element bodies.
//!
//! These helpers reverse the crate's `<script>` and `<style>` escaping rules
//! back into literal text.

#[macro_use]
mod decode_impl;

mod script;
mod style;

pub use script::*;
pub use style::*;
