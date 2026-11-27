//! Internal helper routines shared by the encode and decode pipelines.
//!
//! This module centralizes the byte-oriented building blocks that sit behind
//! the public `encode_*` and `decode_*` APIs exposed by the crate. Keeping
//! them in one place lets the crate apply the same fast-path strategy across
//! multiple entry points without duplicating low-level logic.
//!
//! # Design notes
//!
//! - The helpers operate on bytes first and only rebuild `String` values once
//!   the output is known to be valid UTF-8.
//! - Optional `perf-*` features swap in faster implementations for the same
//!   observable behavior; callers should not need feature-specific branches.
//! - Writer and `Vec<u8>` helpers mirror one another so the public APIs stay
//!   behaviorally aligned across allocation strategies.

use alloc::{string::String, vec::Vec};
#[cfg(feature = "perf-compact-str")]
use compact_str::CompactString;
#[cfg(all(feature = "perf-smallvec", feature = "std"))]
use smallvec::SmallVec;
#[cfg(feature = "std")]
use std::io::{self, Write};
#[cfg(feature = "perf-zerocopy")]
use zerocopy::IntoBytes;

#[cfg(feature = "perf-memchr")]
#[inline]
fn earliest(lhs: Option<usize>, rhs: Option<usize>) -> Option<usize> {
    match (lhs, rhs) {
        (Some(lhs), Some(rhs)) => Some(lhs.min(rhs)),
        (Some(index), None) | (None, Some(index)) => Some(index),
        (None, None) => None,
    }
}

/// Finds the first occurrence of a single target byte.
///
/// With `perf-memchr` enabled this dispatches to `memchr`; otherwise it falls
/// back to a simple linear scan.
#[inline]
pub(crate) fn find_byte(bytes: &[u8], needle: u8) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        memchr::memchr(needle, bytes)
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes.iter().position(|&byte| byte == needle)
    }
}

/// Finds the first occurrence of either of two target bytes.
#[inline]
pub(crate) fn find_any2(bytes: &[u8], first: u8, second: u8) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        memchr::memchr2(first, second, bytes)
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes
            .iter()
            .position(|&byte| byte == first || byte == second)
    }
}

/// Finds the first occurrence of any of three target bytes.
#[inline]
pub(crate) fn find_any3(bytes: &[u8], first: u8, second: u8, third: u8) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        memchr::memchr3(first, second, third, bytes)
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes
            .iter()
            .position(|&byte| byte == first || byte == second || byte == third)
    }
}

/// Finds the first occurrence of any of four target bytes.
///
/// When `perf-memchr` is enabled this composes smaller `memchr` calls and keeps
/// the earliest hit.
#[inline]
pub(crate) fn find_any4(
    bytes: &[u8],
    first: u8,
    second: u8,
    third: u8,
    fourth: u8,
) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        earliest(
            memchr::memchr3(first, second, third, bytes),
            memchr::memchr(fourth, bytes),
        )
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes
            .iter()
            .position(|&byte| byte == first || byte == second || byte == third || byte == fourth)
    }
}

/// Finds the first occurrence of any of five target bytes.
#[inline]
pub(crate) fn find_any5(
    bytes: &[u8],
    first: u8,
    second: u8,
    third: u8,
    fourth: u8,
    fifth: u8,
) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        earliest(
            memchr::memchr3(first, second, third, bytes),
            memchr::memchr2(fourth, fifth, bytes),
        )
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes.iter().position(|&byte| {
            byte == first || byte == second || byte == third || byte == fourth || byte == fifth
        })
    }
}

/// Finds the first occurrence of any of six target bytes.
#[inline]
pub(crate) fn find_any6(
    bytes: &[u8],
    first: u8,
    second: u8,
    third: u8,
    fourth: u8,
    fifth: u8,
    sixth: u8,
) -> Option<usize> {
    #[cfg(feature = "perf-memchr")]
    {
        earliest(
            memchr::memchr3(first, second, third, bytes),
            memchr::memchr3(fourth, fifth, sixth, bytes),
        )
    }

    #[cfg(not(feature = "perf-memchr"))]
    {
        bytes.iter().position(|&byte| {
            byte == first
                || byte == second
                || byte == third
                || byte == fourth
                || byte == fifth
                || byte == sixth
        })
    }
}

/// Rebuilds a `String` from bytes produced by the crate's own encoders.
///
/// All callers rely on the invariant that the provided bytes already form valid
/// UTF-8. The only fallible step here is therefore treated as an internal
/// correctness assertion.
#[inline]
pub(crate) fn string_from_utf8(bytes: Vec<u8>) -> String {
    #[cfg(feature = "perf-compact-str")]
    {
        CompactString::from_utf8(bytes)
            .expect("html only produces valid UTF-8")
            .into_string()
    }

    #[cfg(not(feature = "perf-compact-str"))]
    {
        String::from_utf8(bytes).expect("html only produces valid UTF-8")
    }
}

/// Encodes a single byte as an uppercase hexadecimal HTML numeric entity.
///
/// The returned array is always the six-byte form `&#xNN;`.
#[inline]
fn hex_escape_array(e: u8) -> [u8; 6] {
    let he = e >> 4;
    let le = e & 0xF;
    [
        b'&',
        b'#',
        b'x',
        if he >= 10 { b'A' - 10 + he } else { b'0' + he },
        if le >= 10 { b'A' - 10 + le } else { b'0' + le },
        b';',
    ]
}

#[cfg(all(feature = "perf-smallvec", feature = "std"))]
#[inline]
fn short_entity_bytes(entity: &[u8]) -> SmallVec<[u8; 8]> {
    let mut bytes = SmallVec::<[u8; 8]>::new();
    bytes.extend_from_slice(entity);
    bytes
}

/// Appends a hexadecimal numeric entity for a single byte into a `Vec<u8>`.
#[inline]
pub(crate) fn write_hex_to_vec(e: u8, output: &mut Vec<u8>) {
    let encoded = hex_escape_array(e);

    #[cfg(feature = "perf-zerocopy")]
    {
        output.extend_from_slice(encoded.as_bytes());
    }

    #[cfg(not(feature = "perf-zerocopy"))]
    {
        output.extend_from_slice(&encoded);
    }
}

#[cfg(all(feature = "std", not(feature = "perf-smallvec")))]
#[inline]
/// Writes a hexadecimal numeric entity for a single byte into an arbitrary writer.
pub(crate) fn write_hex_to_writer<W: Write>(e: u8, output: &mut W) -> Result<(), io::Error> {
    let encoded = hex_escape_array(e);
    output.write_all(&encoded)
}

/// Appends the canonical HTML entity for a byte, falling back to hex escaping.
///
/// The named entity forms are used for the four ASCII bytes that have stable,
/// compact spellings in HTML text and attribute contexts.
#[inline]
pub(crate) fn write_html_entity_to_vec(e: u8, output: &mut Vec<u8>) {
    match e {
        b'&' => output.extend_from_slice(b"&amp;"),
        b'<' => output.extend_from_slice(b"&lt;"),
        b'>' => output.extend_from_slice(b"&gt;"),
        b'"' => output.extend_from_slice(b"&quot;"),
        _ => write_hex_to_vec(e, output),
    }
}

/// Writes the canonical HTML entity for a byte, falling back to hex escaping.
#[cfg(feature = "std")]
#[inline]
pub(crate) fn write_html_entity_to_writer<W: Write>(
    e: u8,
    output: &mut W,
) -> Result<(), io::Error> {
    #[cfg(feature = "perf-smallvec")]
    {
        let encoded = match e {
            b'&' => short_entity_bytes(b"&amp;"),
            b'<' => short_entity_bytes(b"&lt;"),
            b'>' => short_entity_bytes(b"&gt;"),
            b'"' => short_entity_bytes(b"&quot;"),
            _ => short_entity_bytes(&hex_escape_array(e)),
        };

        output.write_all(encoded.as_slice())
    }

    #[cfg(not(feature = "perf-smallvec"))]
    {
        match e {
            b'&' => output.write_all(b"&amp;"),
            b'<' => output.write_all(b"&lt;"),
            b'>' => output.write_all(b"&gt;"),
            b'"' => output.write_all(b"&quot;"),
            _ => write_hex_to_writer(e, output),
        }
    }
}

/// Appends a Unicode scalar value to a byte buffer as UTF-8.
#[inline]
pub(crate) fn write_char_to_vec(c: char, output: &mut Vec<u8>) {
    let mut buffer = [0u8; 4];
    output.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
}

/// Writes a Unicode scalar value to an arbitrary writer as UTF-8.
#[cfg(feature = "std")]
#[inline]
pub(crate) fn write_char_to_writer<W: Write>(c: char, output: &mut W) -> Result<(), io::Error> {
    let mut buffer = [0u8; 4];
    let length = c.encode_utf8(&mut buffer).len();

    output.write_all(&buffer[..length])
}
