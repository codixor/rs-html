//! Entity-based encoders for normal HTML text and attribute values.
//!
//! These APIs escape parser-significant characters such as `&`, `<`, `>`, and
//! quotes while preserving a borrowed fast path when no escaping is needed.

mod unquoted_attribute;

use alloc::{borrow::Cow, string::String, vec::Vec};
#[cfg(feature = "std")]
use std::io::{self, Write};

pub use unquoted_attribute::*;

use crate::functions::{find_any2, find_any3, find_any4, find_any5, find_any6};

#[inline]
fn find_text_minimal_escape(bytes: &[u8]) -> Option<usize> {
    find_any2(bytes, b'&', b'<')
}

#[inline]
fn find_text_escape(bytes: &[u8]) -> Option<usize> {
    find_any3(bytes, b'&', b'<', b'>')
}

#[inline]
fn find_double_quote_escape(bytes: &[u8]) -> Option<usize> {
    find_any4(bytes, b'&', b'<', b'>', b'"')
}

#[inline]
fn find_single_quote_escape(bytes: &[u8]) -> Option<usize> {
    find_any4(bytes, b'&', b'<', b'>', b'\'')
}

#[inline]
fn find_quote_escape(bytes: &[u8]) -> Option<usize> {
    find_any5(bytes, b'&', b'<', b'>', b'"', b'\'')
}

#[inline]
fn find_safe_escape(bytes: &[u8]) -> Option<usize> {
    find_any6(bytes, b'&', b'<', b'>', b'"', b'\'', b'/')
}

macro_rules! escape_impl {
    (@inner [$dollar:tt] $name:ident; $($l:expr => $r:expr),+ $(,)*) => {
        macro_rules! $name {
            ($dollar e:expr) => {
                match $dollar e {
                    $($l => break $r,)+
                    _ => (),
                }
            };
            (vec $dollar e:expr, $dollar v:ident, $dollar b:ident, $dollar start:ident, $dollar end:ident) => {
                match $dollar e {
                    $($l => {
                        $dollar v.extend_from_slice(&$dollar b[$dollar start..$dollar end]);
                        $dollar start = $dollar end + 1;
                        $dollar v.extend_from_slice($r);
                    })+
                    _ => (),
                }
            };
            (writer $dollar e:expr, $dollar w:ident, $dollar b:ident, $dollar start:ident, $dollar end:ident) => {
                match $dollar e {
                    $($l => {
                        $dollar w.write_all(&$dollar b[$dollar start..$dollar end])?;
                        $dollar start = $dollar end + 1;
                        $dollar w.write_all($r)?;
                    })+
                    _ => (),
                }
            };
        }
    };
    ($name:ident; $($l:expr => $r:expr),+ $(,)*) => {
        escape_impl! {
            @inner [$]
            $name;
            $($l => $r.as_ref(),)*
        }
    };
}

escape_impl! {
    escape_text_minimal;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
}

escape_impl! {
    escape_text;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
    b'>' => b"&gt;",
}

escape_impl! {
    escape_double_quote;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
    b'>' => b"&gt;",
    b'"' => b"&quot;",
}

escape_impl! {
    escape_single_quote;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
    b'>' => b"&gt;",
    b'\'' => b"&#x27;",
}

escape_impl! {
    escape_quote;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
    b'>' => b"&gt;",
    b'"' => b"&quot;",
    b'\'' => b"&#x27;",
}

escape_impl! {
    escape_safe;
    b'&' => b"&amp;",
    b'<' => b"&lt;",
    b'>' => b"&gt;",
    b'"' => b"&quot;",
    b'\'' => b"&#x27;",
    b'/' => b"&#x2F;",
}

macro_rules! encode_impl {
    ($(#[$attr: meta])* $finder:ident; $escape_macro:ident; $(#[$encode_attr: meta])* $encode_name: ident; $(#[$encode_to_string_attr: meta])* $encode_to_string_name: ident; $(#[$encode_to_vec_attr: meta])* $encode_to_vec_name: ident; $(#[$encode_to_writer_attr: meta])* $encode_to_writer_name: ident $(;)*) => {
        $(#[$encode_attr])*
        ///
        $(#[$attr])*
        #[inline]
        pub fn $encode_name<S: ?Sized + AsRef<str>>(text: &S) -> Cow<'_, str> {
            let text = text.as_ref();
            let text_bytes = text.as_bytes();
            let text_length = text_bytes.len();

            let Some(p) = $finder(text_bytes) else {
                return Cow::from(text);
            };
            let e = text_bytes[p];
            let first = loop {
                $escape_macro!(e);
                unreachable!("escape finder returned a byte without a matching escape");
            };

            let mut v = Vec::with_capacity(text_length + 5);

            v.extend_from_slice(&text_bytes[..p]);
            v.extend_from_slice(first);

            $encode_to_vec_name(&text[(p + 1)..], &mut v);

            Cow::from(crate::functions::string_from_utf8(v))
        }

        $(#[$encode_to_string_attr])*
        ///
        $(#[$attr])*
        #[inline]
        pub fn $encode_to_string_name<S: AsRef<str>>(text: S, output: &mut String) -> &str {
            let start = output.len();
            let encoded = $encode_name(text.as_ref());
            output.push_str(encoded.as_ref());
            &output[start..]
        }

        $(#[$encode_to_vec_attr])*
        ///
        $(#[$attr])*
        #[inline]
        pub fn $encode_to_vec_name<S: AsRef<str>>(text: S, output: &mut Vec<u8>) -> &[u8] {
            let text = text.as_ref();
            let text_bytes = text.as_bytes();
            let text_length = text_bytes.len();

            output.reserve(text_length);

            let current_length = output.len();

            let mut start = 0usize;
            while start < text_length {
                let Some(offset) = $finder(&text_bytes[start..]) else {
                    break;
                };
                let end = start + offset;
                let e = text_bytes[end];

                $escape_macro!(vec e, output, text_bytes, start, end);
            }

            output.extend_from_slice(&text_bytes[start..]);

            &output[current_length..]
        }

        #[cfg(feature = "std")]
        $(#[$encode_to_writer_attr])*
        ///
        $(#[$attr])*
        ///
        /// # Errors
        ///
        /// Returns any error produced by `output` while writing the encoded text.
        #[inline]
        pub fn $encode_to_writer_name<S: AsRef<str>, W: Write>(text: S, output: &mut W) -> Result<(), io::Error> {
            let text = text.as_ref();
            let text_bytes = text.as_bytes();

            let mut start = 0usize;
            while start < text_bytes.len() {
                let Some(offset) = $finder(&text_bytes[start..]) else {
                    break;
                };
                let end = start + offset;
                let e = text_bytes[end];

                $escape_macro!(writer e, output, text_bytes, start, end);
            }

            output.write_all(&text_bytes[start..])
        }
    };
}

encode_impl! {
    /// The following characters are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    find_text_minimal_escape;
    escape_text_minimal;
    /// Encode HTML text using the minimal text-node escape set.
    ///
    /// This variant escapes only `&` and `<`, which is sufficient for contexts
    /// where `>` does not need to be normalized.
    encode_text_minimal;
    /// Append minimally escaped HTML text to a `String` and return the appended slice.
    encode_text_minimal_to_string;
    /// Append minimally escaped HTML text to a byte buffer and return the appended slice.
    encode_text_minimal_to_vec;
    /// Stream minimally escaped HTML text into a writer.
    encode_text_minimal_to_writer;
}

encode_impl! {
    /// The following characters are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    /// * `>` => `&gt;`
    find_text_escape;
    escape_text;
    /// Encode text for ordinary HTML text-node output.
    ///
    /// This is the general-purpose text encoder. It escapes `&`, `<`, and `>`
    /// and returns a borrowed string when no escaping is required.
    encode_text;
    /// Append encoded HTML text to a `String` and return the appended slice.
    encode_text_to_string;
    /// Append encoded HTML text to a byte buffer and return the appended slice.
    encode_text_to_vec;
    /// Stream encoded HTML text into a writer.
    encode_text_to_writer;
}

encode_impl! {
    /// The following characters are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    /// * `>` => `&gt;`
    /// * `"` => `&quot;`
    find_double_quote_escape;
    escape_double_quote;
    /// Encode a value for use inside a double-quoted HTML attribute.
    encode_double_quoted_attribute;
    /// Append a double-quoted attribute value to a `String` and return the appended slice.
    encode_double_quoted_attribute_to_string;
    /// Append a double-quoted attribute value to a byte buffer and return the appended slice.
    encode_double_quoted_attribute_to_vec;
    /// Stream a double-quoted attribute value into a writer.
    encode_double_quoted_attribute_to_writer;
}

encode_impl! {
    /// The following characters are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    /// * `>` => `&gt;`
    /// * `'` => `&#x27;`
    find_single_quote_escape;
    escape_single_quote;
    /// Encode a value for use inside a single-quoted HTML attribute.
    encode_single_quoted_attribute;
    /// Append a single-quoted attribute value to a `String` and return the appended slice.
    encode_single_quoted_attribute_to_string;
    /// Append a single-quoted attribute value to a byte buffer and return the appended slice.
    encode_single_quoted_attribute_to_vec;
    /// Stream a single-quoted attribute value into a writer.
    encode_single_quoted_attribute_to_writer;
}

encode_impl! {
    /// The following characters (HTML reserved characters)  are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    /// * `>` => `&gt;`
    /// * `"` => `&quot;`
    /// * `'` => `&#x27;`
    find_quote_escape;
    escape_quote;
    /// Encode a value for use inside a quoted HTML attribute.
    ///
    /// This covers both single-quoted and double-quoted attribute contexts.
    encode_quoted_attribute;
    /// Append a quoted attribute value to a `String` and return the appended slice.
    encode_quoted_attribute_to_string;
    /// Append a quoted attribute value to a byte buffer and return the appended slice.
    encode_quoted_attribute_to_vec;
    /// Stream a quoted attribute value into a writer.
    encode_quoted_attribute_to_writer;
}

encode_impl! {
    /// The following characters are escaped:
    ///
    /// * `&` => `&amp;`
    /// * `<` => `&lt;`
    /// * `>` => `&gt;`
    /// * `"` => `&quot;`
    /// * `'` => `&#x27;`
    /// * `/` => `&#x2F;`
    find_safe_escape;
    escape_safe;
    /// Encode text conservatively for mixed HTML contexts.
    ///
    /// This variant also escapes `/`, making it a reasonable fallback when the
    /// exact surrounding context is unknown. Comments and unquoted attributes
    /// still have dedicated encoders.
    encode_safe;
    /// Append conservatively encoded text to a `String` and return the appended slice.
    encode_safe_to_string;
    /// Append conservatively encoded text to a byte buffer and return the appended slice.
    encode_safe_to_vec;
    /// Stream conservatively encoded text into a writer.
    encode_safe_to_writer;
}
