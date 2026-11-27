//! Encoders for parser-sensitive element bodies.
//!
//! These functions handle HTML contexts where ordinary entity escaping is not
//! enough, such as comments and raw-text elements.

mod comment;
#[macro_use]
mod encode_impl;

mod script;
mod style;

pub use comment::*;
pub use script::*;
pub use style::*;
