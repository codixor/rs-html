//! Full Unicode case folding data and lookup helpers.
//!
//! The checked-in table is generated from `data/upstream/unicode_case_foldings.txt`
//! so downstream crates can reuse the owned Unicode folding surface without
//! build-time code generation.

mod tables;

pub use tables::*;

/// Looks up the full Unicode case-folding mapping for a scalar value.
#[must_use]
pub fn lookup_unicode_case_folding(ch: char) -> Option<&'static str> {
    UNICODE_CASE_FOLDINGS
        .binary_search_by_key(&ch, |(from, _)| *from)
        .ok()
        .map(|index| UNICODE_CASE_FOLDINGS[index].1)
}
