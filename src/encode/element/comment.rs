use alloc::{borrow::Cow, string::String, vec::Vec};
#[cfg(feature = "std")]
use std::io::{self, Write};

#[inline]
fn needs_comment_escape(text_bytes: &[u8]) -> bool {
    text_bytes.iter().enumerate().any(|(index, byte)| {
        matches!(byte, b'&')
            || (*byte == b'>' && (index == 0 || matches!(text_bytes[index - 1], b'!' | b'-')))
    })
}

/// Encode text used inside an HTML comment.
///
/// The following bytes are escaped:
///
/// * `&` => `&amp;`
/// * `>` => `&gt;` only when it appears at the start of the comment data or
///   immediately after `!` or `-`
#[inline]
pub fn encode_comment<S: ?Sized + AsRef<str>>(text: &S) -> Cow<'_, str> {
    let text = text.as_ref();
    let text_bytes = text.as_bytes();
    if !needs_comment_escape(text_bytes) {
        return Cow::from(text);
    }

    let mut output = String::with_capacity(text.len() + 8);
    encode_comment_to_string(text, &mut output);
    Cow::Owned(output)
}

/// Write text used inside an HTML comment to a mutable `String` reference and
/// return the encoded string slice.
///
/// # Panics
///
/// Panics only if the crate's own encoder produces invalid UTF-8, which would
/// indicate an internal bug.
#[inline]
pub fn encode_comment_to_string<S: AsRef<str>>(text: S, output: &mut String) -> &str {
    let mut buffer = Vec::new();
    let encoded = encode_comment_to_vec(text, &mut buffer);
    let start = output.len();
    output.push_str(core::str::from_utf8(encoded).expect("html only produces valid UTF-8"));
    &output[start..]
}

/// Write text used inside an HTML comment to a mutable `Vec<u8>` reference and
/// return the encoded data slice.
#[inline]
pub fn encode_comment_to_vec<S: AsRef<str>>(text: S, output: &mut Vec<u8>) -> &[u8] {
    let text = text.as_ref();
    let text_bytes = text.as_bytes();

    let current_length = output.len();
    output.reserve(text_bytes.len());

    let mut start = 0usize;
    for (index, byte) in text_bytes.iter().copied().enumerate() {
        let escaped = match byte {
            b'&' => Some(b"&amp;".as_slice()),
            b'>' if index == 0 || matches!(text_bytes[index - 1], b'!' | b'-') => {
                Some(b"&gt;".as_slice())
            }
            _ => None,
        };

        if let Some(escaped) = escaped {
            output.extend_from_slice(&text_bytes[start..index]);
            output.extend_from_slice(escaped);
            start = index + 1;
        }
    }

    output.extend_from_slice(&text_bytes[start..]);
    &output[current_length..]
}

#[cfg(feature = "std")]
/// Write text used inside an HTML comment to a writer.
///
/// # Errors
///
/// Returns any error produced by `output` while writing the encoded comment text.
#[inline]
pub fn encode_comment_to_writer<S: AsRef<str>, W: Write>(
    text: S,
    output: &mut W,
) -> Result<(), io::Error> {
    let text = text.as_ref();
    let text_bytes = text.as_bytes();

    let mut start = 0usize;
    for (index, byte) in text_bytes.iter().copied().enumerate() {
        let escaped = match byte {
            b'&' => Some(b"&amp;".as_slice()),
            b'>' if index == 0 || matches!(text_bytes[index - 1], b'!' | b'-') => {
                Some(b"&gt;".as_slice())
            }
            _ => None,
        };

        if let Some(escaped) = escaped {
            output.write_all(&text_bytes[start..index])?;
            output.write_all(escaped)?;
            start = index + 1;
        }
    }

    output.write_all(&text_bytes[start..])
}
