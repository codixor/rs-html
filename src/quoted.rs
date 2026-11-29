//! Raw string values embedded in quoted JavaScript or CSS strings.

use alloc::{borrow::Cow, string::String};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Language {
    JavaScript,
    Css,
}

// CSS consumes one whitespace character after a hex escape. Supplying it here
// preserves both a following hex digit and any whitespace in the raw value.
const SCRIPT_ESCAPES: &[(&str, &str)] = &[
    ("\\", r"\\"),
    ("<", r"\x3c"),
    ("\n", r"\n"),
    ("\r", r"\r"),
    ("\0", r"\u0000"),
    ("\u{2028}", r"\u2028"),
    ("\u{2029}", r"\u2029"),
];
const STYLE_ESCAPES: &[(&str, &str)] = &[
    ("\\", r"\\"),
    ("<", r"\3c "),
    ("\n", r"\a "),
    ("\r", r"\d "),
    ("\x0c", r"\c "),
];

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Quotes {
    Single,
    Double,
    Both,
}

#[derive(Clone, Copy)]
pub(crate) struct QuotedText {
    pub(crate) language: Language,
    pub(crate) quotes: Quotes,
}

type Replacement = (usize, usize, &'static str);

impl QuotedText {
    fn escapes(self) -> &'static [(&'static str, &'static str)] {
        match self.language {
            Language::JavaScript => SCRIPT_ESCAPES,
            Language::Css => STYLE_ESCAPES,
        }
    }

    pub(crate) fn encode(self, text: &str) -> impl Iterator<Item = Replacement> {
        text.char_indices().filter_map(move |(offset, ch)| {
            let raw = &text[offset..offset + ch.len_utf8()];
            let replacement = match ch {
                '\'' if self.quotes != Quotes::Double => r"\'",
                '"' if self.quotes != Quotes::Single => r#"\""#,
                '\0' if self.language == Language::Css => "\u{fffd}",
                '\\' | '<' | '\n' | '\r' | '\0' | '\x0c' | '\u{2028}' | '\u{2029}' => {
                    self.escapes().iter().find(|(key, _)| *key == raw)?.1
                }
                _ => return None,
            };
            Some((offset, offset + ch.len_utf8(), replacement))
        })
    }

    fn legacy_end_tag(self, suffix: &[u8]) -> bool {
        let name: &[u8] = match self.language {
            Language::JavaScript => b"script",
            Language::Css => b"style",
        };
        suffix
            .get(..name.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(name))
            && matches!(suffix.get(name.len()), Some(b'>' | b'/' | 9..=13 | 28..=32))
    }

    pub(crate) fn decode(self, text: &str) -> impl Iterator<Item = Replacement> {
        let mut consumed = 0;
        text.match_indices('\\').filter_map(move |(offset, _)| {
            if offset < consumed {
                return None;
            }
            let suffix = &text[offset..];
            let (raw, encoded) = match suffix.as_bytes().get(1) {
                Some(b'\'') if self.quotes != Quotes::Double => ("'", r"\'"),
                Some(b'"') if self.quotes != Quotes::Single => ("\"", r#"\""#),
                // Also accept the raw-text delimiters produced in earlier versions.
                Some(b'/')
                    if text[..offset].ends_with('<')
                        && self.legacy_end_tag(&suffix.as_bytes()[2..]) =>
                {
                    ("/", r"\/")
                }
                Some(b'!') if text[..offset].ends_with('<') && suffix.starts_with(r"\!--") => {
                    ("!", r"\!")
                }
                _ => *self
                    .escapes()
                    .iter()
                    .find(|(_, encoded)| suffix.starts_with(encoded))?,
            };
            consumed = offset + encoded.len();
            Some((offset, consumed, raw))
        })
    }
}

// A trailing empty replacement flushes the final unmodified span.
pub(crate) fn chunks(
    text: &str,
    replacements: impl Iterator<Item = Replacement>,
) -> impl Iterator<Item = &str> {
    let mut start = 0;
    replacements
        .chain(core::iter::once((text.len(), text.len(), "")))
        .flat_map(move |(offset, end, replacement)| {
            let unchanged = &text[start..offset];
            start = end;
            [unchanged, replacement]
        })
        .filter(|part| !part.is_empty())
}

pub(crate) fn collect(text: &str, replacements: impl Iterator<Item = Replacement>) -> Cow<'_, str> {
    let mut replacements = replacements.peekable();
    if replacements.peek().is_none() {
        return Cow::Borrowed(text);
    }
    let mut output = String::with_capacity(text.len());
    output.extend(chunks(text, replacements));
    Cow::Owned(output)
}

macro_rules! quoted_helpers {
    ($doc:literal, $operation:ident, $language:ident, $quotes:ident,
        $name:ident, $string:ident, $vec:ident, $writer:ident) => {
        #[doc = $doc]
        pub fn $name<S: ?Sized + AsRef<str>>(text: &S) -> Cow<'_, str> {
            use crate::quoted::{Language, QuotedText, Quotes};
            let text = text.as_ref();
            let codec = QuotedText {
                language: Language::$language,
                quotes: Quotes::$quotes,
            };
            let replacements = codec.$operation(text);
            crate::quoted::collect(text, replacements)
        }

        #[doc = $doc]
        /// Appends to the buffer and returns the appended slice.
        pub fn $string<S: AsRef<str>>(text: S, output: &mut String) -> &str {
            use crate::quoted::{Language, QuotedText, Quotes};
            let start = output.len();
            let text = text.as_ref();
            let codec = QuotedText {
                language: Language::$language,
                quotes: Quotes::$quotes,
            };
            let replacements = codec.$operation(text);
            output.extend(crate::quoted::chunks(text, replacements));
            &output[start..]
        }

        #[doc = $doc]
        /// Appends UTF-8 to the buffer and returns the appended bytes.
        pub fn $vec<S: AsRef<str>>(text: S, output: &mut Vec<u8>) -> &[u8] {
            use crate::quoted::{Language, QuotedText, Quotes};
            let start = output.len();
            let text = text.as_ref();
            let codec = QuotedText {
                language: Language::$language,
                quotes: Quotes::$quotes,
            };
            let replacements = codec.$operation(text);
            for part in crate::quoted::chunks(text, replacements) {
                output.extend_from_slice(part.as_bytes());
            }
            &output[start..]
        }

        #[cfg(feature = "std")]
        #[doc = $doc]
        /// Writes the result to a writer.
        ///
        /// # Errors
        ///
        /// Returns any error from the writer.
        pub fn $writer<S: AsRef<str>, W: Write>(text: S, output: &mut W) -> Result<(), io::Error> {
            use crate::quoted::{Language, QuotedText, Quotes};
            let text = text.as_ref();
            let codec = QuotedText {
                language: Language::$language,
                quotes: Quotes::$quotes,
            };
            let replacements = codec.$operation(text);
            crate::quoted::chunks(text, replacements)
                .try_for_each(|part| output.write_all(part.as_bytes()))
        }
    };
}

pub(crate) use quoted_helpers;
