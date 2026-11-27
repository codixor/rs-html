//! HTML entity decoders for text and attribute values.
//!
//! These functions decode both named entities such as `&amp;` and numeric
//! references such as `&#169;` or `&#xA9;`.

mod tables;

use alloc::{borrow::Cow, string::String, vec::Vec};
use core::char;
#[cfg(feature = "std")]
use std::io::{self, Write};

pub use tables::*;

#[cfg(feature = "std")]
use crate::functions::write_char_to_writer;
use crate::functions::{find_byte, write_char_to_vec};

const WINDOWS_1252_REPLACEMENTS: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

#[derive(Clone, Copy)]
pub(crate) enum ParsedHtmlEntity {
    Str(&'static str),
    Char(char),
}

impl ParsedHtmlEntity {
    fn push_to_string(self, output: &mut String) {
        match self {
            Self::Str(value) => output.push_str(value),
            Self::Char(value) => output.push(value),
        }
    }

    pub(crate) fn push_to_vec(self, output: &mut Vec<u8>) {
        match self {
            Self::Str(value) => output.extend_from_slice(value.as_bytes()),
            Self::Char(value) => write_char_to_vec(value, output),
        }
    }

    #[cfg(feature = "std")]
    fn push_to_writer<W: Write>(self, output: &mut W) -> Result<(), io::Error> {
        match self {
            Self::Str(value) => output.write_all(value.as_bytes()),
            Self::Char(value) => write_char_to_writer(value, output),
        }
    }
}

fn lookup_named_entity(name: &[u8]) -> Option<&'static str> {
    lookup_named_entity_exact(name)
}

/// Looks up a named HTML entity by its raw key without the leading `&`.
///
/// The raw name may be either the exact WHATWG semicolon form like `amp;` or
/// a legacy no-semicolon alias like `amp`.
#[must_use]
pub fn lookup_named_entity_exact(name: &[u8]) -> Option<&'static str> {
    if name.is_empty() || name.len() > MAX_NAMED_ENTITY_NAME_LEN {
        return None;
    }

    let bucket = usize::from(name[0]) * EXACT_NAMED_ENTITY_BUCKET_STRIDE + name.len();
    let (start, end) = EXACT_NAMED_ENTITY_BUCKETS[bucket];
    let entities = &EXACT_NAMED_ENTITIES[usize::from(start)..usize::from(end)];

    if entities.len() <= 8 {
        return entities
            .iter()
            .find_map(|(candidate, value)| (*candidate == name).then_some(*value));
    }

    entities
        .binary_search_by(|(candidate, _)| (*candidate).cmp(name))
        .ok()
        .map(|index| entities[index].1)
}

fn is_entity_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

fn parse_numeric_reference(bytes: &[u8]) -> Option<(usize, ParsedHtmlEntity)> {
    if bytes.len() <= 2 || bytes[0] != b'&' || bytes[1] != b'#' {
        return None;
    }

    let mut index = 2usize;
    let mut hex = false;
    if matches!(bytes.get(index), Some(b'x' | b'X')) {
        hex = true;
        index += 1;
    }

    let digit_start = index;
    let mut value = 0u32;
    while let Some(&byte) = bytes.get(index) {
        let digit = if hex {
            match byte {
                b'0'..=b'9' => Some(u32::from(byte - b'0')),
                b'a'..=b'f' => Some(u32::from(byte - b'a' + 10)),
                b'A'..=b'F' => Some(u32::from(byte - b'A' + 10)),
                _ => None,
            }
        } else {
            match byte {
                b'0'..=b'9' => Some(u32::from(byte - b'0')),
                _ => None,
            }
        };

        let Some(digit) = digit else {
            break;
        };
        value = value
            .saturating_mul(if hex { 16 } else { 10 })
            .saturating_add(digit);
        index += 1;
    }

    if index == digit_start {
        return None;
    }

    if matches!(bytes.get(index), Some(b';')) {
        index += 1;
    }

    Some((
        index,
        ParsedHtmlEntity::Char(normalize_numeric_reference(value)),
    ))
}

fn normalize_numeric_reference(value: u32) -> char {
    if (0x80..=0x9F).contains(&value) {
        return WINDOWS_1252_REPLACEMENTS[(value - 0x80) as usize];
    }
    if value == 0 || (0xD800..=0xDFFF).contains(&value) || value > 0x0010_FFFF {
        return '\u{FFFD}';
    }
    char::from_u32(value).unwrap_or('\u{FFFD}')
}

fn parse_named_reference(bytes: &[u8], attribute: bool) -> Option<(usize, ParsedHtmlEntity)> {
    if bytes.len() <= 1 || bytes[0] != b'&' {
        return None;
    }

    let mut index = 1usize;
    while let Some(&byte) = bytes.get(index) {
        if !is_entity_name_byte(byte) {
            break;
        }
        index += 1;
    }

    if index == 1 {
        return None;
    }

    let name = &bytes[1..index];
    let has_semicolon = matches!(bytes.get(index), Some(b';'));
    let exact_end = if has_semicolon { index + 1 } else { index };
    let exact_name = &bytes[1..exact_end];

    if !has_semicolon && attribute && matches!(bytes.get(index), Some(b'=')) {
        return None;
    }

    if let Some(value) = lookup_named_entity(exact_name) {
        return Some((exact_end, ParsedHtmlEntity::Str(value)));
    }

    if !attribute && !has_semicolon {
        for prefix_len in (2..name.len()).rev() {
            if let Some(value) = lookup_named_entity(&name[..prefix_len]) {
                return Some((1 + prefix_len, ParsedHtmlEntity::Str(value)));
            }
        }
    }

    None
}

pub(crate) fn parse_html_entity(
    bytes: &[u8],
    attribute: bool,
) -> Option<(usize, ParsedHtmlEntity)> {
    if bytes.first().copied() != Some(b'&') {
        return None;
    }
    if bytes.get(1).copied() == Some(b'#') {
        parse_numeric_reference(bytes)
    } else {
        parse_named_reference(bytes, attribute)
    }
}

fn decode_html_entities_mode(text: &str, attribute: bool) -> Cow<'_, str> {
    let text_bytes = text.as_bytes();
    let mut output: Option<String> = None;
    let mut start = 0usize;
    let mut index = 0usize;

    while index < text_bytes.len() {
        let Some(offset) = find_byte(&text_bytes[index..], b'&') else {
            break;
        };
        index += offset;

        if let Some((consumed, decoded)) = parse_html_entity(&text_bytes[index..], attribute) {
            let output = output.get_or_insert_with(|| String::with_capacity(text.len()));
            output.push_str(&text[start..index]);
            decoded.push_to_string(output);
            index += consumed;
            start = index;
        } else {
            index += 1;
        }
    }

    if let Some(mut output) = output {
        output.push_str(&text[start..]);
        Cow::Owned(output)
    } else {
        Cow::Borrowed(text)
    }
}

/// Decode HTML entities in plain text.
///
/// This accepts both named and numeric references and returns a borrowed value
/// when the input does not contain anything that needs decoding.
pub fn decode_html_entities<S: ?Sized + AsRef<str>>(text: &S) -> Cow<'_, str> {
    decode_html_entities_mode(text.as_ref(), false)
}

/// Decode HTML entities inside an attribute value.
///
/// Attribute-mode decoding is stricter than plain-text decoding for legacy
/// missing-semicolon named references, matching browser behavior more closely.
pub fn decode_html_entities_in_attribute<S: ?Sized + AsRef<str>>(text: &S) -> Cow<'_, str> {
    decode_html_entities_mode(text.as_ref(), true)
}

/// Append decoded plain text to a `String` and return the appended slice.
pub fn decode_html_entities_to_string<S: AsRef<str>>(text: S, output: &mut String) -> &str {
    let start = output.len();
    let decoded = decode_html_entities(text.as_ref());
    output.push_str(decoded.as_ref());
    &output[start..]
}

/// Append a decoded attribute value to a `String` and return the appended slice.
pub fn decode_html_entities_in_attribute_to_string<S: AsRef<str>>(
    text: S,
    output: &mut String,
) -> &str {
    let start = output.len();
    let decoded = decode_html_entities_in_attribute(text.as_ref());
    output.push_str(decoded.as_ref());
    &output[start..]
}

/// Append decoded plain text to a byte buffer and return the appended slice.
pub fn decode_html_entities_to_vec<S: AsRef<str>>(text: S, output: &mut Vec<u8>) -> &[u8] {
    decode_html_entities_to_vec_mode(text.as_ref(), output, false)
}

/// Append a decoded attribute value to a byte buffer and return the appended slice.
pub fn decode_html_entities_in_attribute_to_vec<S: AsRef<str>>(
    text: S,
    output: &mut Vec<u8>,
) -> &[u8] {
    decode_html_entities_to_vec_mode(text.as_ref(), output, true)
}

fn decode_html_entities_to_vec_mode<'out>(
    text: &str,
    output: &'out mut Vec<u8>,
    attribute: bool,
) -> &'out [u8] {
    let text_bytes = text.as_bytes();
    let current_length = output.len();
    output.reserve(text_bytes.len());

    let mut start = 0usize;
    let mut index = 0usize;
    while index < text_bytes.len() {
        let Some(offset) = find_byte(&text_bytes[index..], b'&') else {
            break;
        };
        index += offset;

        if let Some((consumed, decoded)) = parse_html_entity(&text_bytes[index..], attribute) {
            output.extend_from_slice(&text_bytes[start..index]);
            decoded.push_to_vec(output);
            index += consumed;
            start = index;
        } else {
            index += 1;
        }
    }

    output.extend_from_slice(&text_bytes[start..]);

    &output[current_length..]
}

#[cfg(feature = "std")]
/// Stream decoded plain text into a writer.
///
/// # Errors
///
/// Returns any error produced by `output` while writing the decoded text.
pub fn decode_html_entities_to_writer<S: AsRef<str>, W: Write>(
    text: S,
    output: &mut W,
) -> Result<(), io::Error> {
    decode_html_entities_to_writer_mode(text.as_ref(), output, false)
}

#[cfg(feature = "std")]
/// Stream a decoded attribute value into a writer.
///
/// # Errors
///
/// Returns any error produced by `output` while writing the decoded attribute value.
pub fn decode_html_entities_in_attribute_to_writer<S: AsRef<str>, W: Write>(
    text: S,
    output: &mut W,
) -> Result<(), io::Error> {
    decode_html_entities_to_writer_mode(text.as_ref(), output, true)
}

#[cfg(feature = "std")]
fn decode_html_entities_to_writer_mode<W: Write>(
    text: &str,
    output: &mut W,
    attribute: bool,
) -> Result<(), io::Error> {
    let text_bytes = text.as_bytes();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < text_bytes.len() {
        let Some(offset) = find_byte(&text_bytes[index..], b'&') else {
            break;
        };
        index += offset;

        if let Some((consumed, decoded)) = parse_html_entity(&text_bytes[index..], attribute) {
            output.write_all(&text_bytes[start..index])?;
            decoded.push_to_writer(output)?;
            index += consumed;
            start = index;
        } else {
            index += 1;
        }
    }

    output.write_all(&text_bytes[start..])
}
