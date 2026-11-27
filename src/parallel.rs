//! Parallel batch APIs built on top of Rayon.
//!
//! These helpers are intentionally thin wrappers around the single-item public
//! APIs. The core encode/decode traversal stays single-threaded and
//! `no_std`-friendly, while callers that have many independent strings can opt
//! into parallel throughput with the `rayon` feature.

use alloc::{borrow::Cow, vec::Vec};

use rayon::prelude::*;

macro_rules! parallel_cow_api {
    ($(#[$meta:meta])* $name:ident => $func:path;) => {
        $(#[$meta])*
        #[must_use]
        pub fn $name<S>(texts: &[S]) -> Vec<Cow<'_, str>>
        where
            S: AsRef<str> + Sync,
        {
            texts.par_iter().map($func).collect()
        }
    };
}

parallel_cow_api! {
    /// Decode many HTML text fragments in parallel.
    decode_html_entities_many => crate::decode_html_entities;
}

parallel_cow_api! {
    /// Decode many HTML attribute values in parallel.
    decode_html_entities_in_attribute_many => crate::decode_html_entities_in_attribute;
}

parallel_cow_api! {
    /// Encode many HTML text fragments in parallel using the text-node rules.
    encode_text_many => crate::encode_text;
}

parallel_cow_api! {
    /// Encode many HTML text fragments in parallel using the minimal text-node rules.
    encode_text_minimal_many => crate::encode_text_minimal;
}

parallel_cow_api! {
    /// Encode many double-quoted HTML attribute values in parallel.
    encode_double_quoted_attribute_many => crate::encode_double_quoted_attribute;
}

parallel_cow_api! {
    /// Encode many single-quoted HTML attribute values in parallel.
    encode_single_quoted_attribute_many => crate::encode_single_quoted_attribute;
}

parallel_cow_api! {
    /// Encode many quoted HTML attribute values in parallel.
    encode_quoted_attribute_many => crate::encode_quoted_attribute;
}

parallel_cow_api! {
    /// Encode many unquoted HTML attribute values in parallel.
    encode_unquoted_attribute_many => crate::encode_unquoted_attribute;
}

parallel_cow_api! {
    /// Encode many strings in parallel using the crate's safe HTML context rules.
    encode_safe_many => crate::encode_safe;
}

parallel_cow_api! {
    /// Encode many HTML comment bodies in parallel.
    encode_comment_many => crate::encode_comment;
}
