//! Builder-first HTML head metadata rendering.
//!
//! This module focuses on stable `<head>` output for SEO, crawler, and social
//! metadata. It intentionally stays narrower than a general DOM builder.

use alloc::format;
use alloc::string::String;
#[cfg(not(feature = "perf-itoa"))]
use alloc::string::ToString;
#[cfg(not(feature = "perf-smallvec"))]
use alloc::vec::Vec;
use core::fmt;

use crate::{encode_double_quoted_attribute, encode_text};

#[cfg(feature = "perf-compact-str")]
use compact_str::CompactString;
#[cfg(feature = "perf-itoa")]
use itoa::Buffer as ItoaBuffer;
#[cfg(feature = "perf-smallvec")]
use smallvec::SmallVec;

#[cfg(feature = "perf-compact-str")]
type HeadString = CompactString;
#[cfg(not(feature = "perf-compact-str"))]
type HeadString = String;

#[cfg(feature = "perf-smallvec")]
type HeadVec<T, const N: usize> = SmallVec<[T; N]>;
#[cfg(not(feature = "perf-smallvec"))]
type HeadVec<T, const N: usize> = Vec<T>;

#[inline]
fn into_head_string(value: impl Into<String>) -> HeadString {
    let value = value.into();
    #[cfg(feature = "perf-compact-str")]
    {
        value.into()
    }
    #[cfg(not(feature = "perf-compact-str"))]
    {
        value
    }
}

#[inline]
fn as_head_str(value: &HeadString) -> &str {
    value.as_str()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ltr,
    Rtl,
    Auto,
}

impl Direction {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
            Self::Auto => "auto",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSchemeHint {
    Normal,
    Light,
    Dark,
    LightDark,
    OnlyLight,
}

impl ColorSchemeHint {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::LightDark => "light dark",
            Self::OnlyLight => "only light",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeadDocumentMeta {
    lang: Option<HeadString>,
    dir: Option<Direction>,
    prefix: Option<HeadString>,
}

impl HeadDocumentMeta {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.lang = Some(into_head_string(lang));
        self
    }

    #[must_use]
    pub fn dir(mut self, dir: Direction) -> Self {
        self.dir = Some(dir);
        self
    }

    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(into_head_string(prefix));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadValidationError {
    RelativeCanonicalUrl {
        url: HeadString,
    },
    RelativeAlternateUrl {
        hreflang: HeadString,
        href: HeadString,
    },
    OpenGraphImageAltWithoutImage,
    OpenGraphLocaleAlternateWithoutLocale,
    TwitterPlayerWithoutPlayerCard,
    TwitterAppWithoutAppCard,
    /// A meta or link tag was given an invalid custom attribute name.
    InvalidAttributeName,
}

impl fmt::Display for HeadValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAttributeName => InvalidAttributeName.fmt(f),
            Self::RelativeCanonicalUrl { url } => write!(
                f,
                "canonical URL must be absolute (http/https), got `{}`",
                as_head_str(url)
            ),
            Self::RelativeAlternateUrl { hreflang, href } => write!(
                f,
                "alternate URL for hreflang `{}` must be absolute (http/https), got `{}`",
                as_head_str(hreflang),
                as_head_str(href)
            ),
            Self::OpenGraphImageAltWithoutImage => {
                f.write_str("Open Graph image alt text requires an Open Graph image URL")
            }
            Self::OpenGraphLocaleAlternateWithoutLocale => {
                f.write_str("Open Graph locale alternates require a primary Open Graph locale")
            }
            Self::TwitterPlayerWithoutPlayerCard => {
                f.write_str("twitter player metadata requires twitter:card=player")
            }
            Self::TwitterAppWithoutAppCard => {
                f.write_str("twitter app metadata requires twitter:card=app")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeadLocalization {
    lang: Option<HeadString>,
    title: Option<HeadString>,
    description: Option<HeadString>,
    open_graph_locale: Option<HeadString>,
    image_alt: Option<HeadString>,
    alternates: HeadVec<(HeadString, HeadString), 8>,
}

impl HeadLocalization {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn lang(mut self, value: impl Into<String>) -> Self {
        self.lang = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn open_graph_locale(mut self, value: impl Into<String>) -> Self {
        self.open_graph_locale = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn image_alt(mut self, value: impl Into<String>) -> Self {
        self.image_alt = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn alternate_locale(
        mut self,
        hreflang: impl Into<String>,
        href: impl Into<String>,
    ) -> Self {
        self.alternates
            .push((into_head_string(hreflang), into_head_string(href)));
        self
    }

    #[must_use]
    pub fn x_default(self, href: impl Into<String>) -> Self {
        self.alternate_locale("x-default", href)
    }
}

/// A custom HTML attribute name is empty or contains a disallowed character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidAttributeName;

impl fmt::Display for InvalidAttributeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid HTML attribute name")
    }
}

impl core::error::Error for InvalidAttributeName {}

fn set_attribute(
    attrs: &mut HeadVec<(HeadString, HeadString), 4>,
    name: impl Into<String>,
    value: impl Into<String>,
) -> Result<(), InvalidAttributeName> {
    let name = into_head_string(name);
    if name.is_empty()
        || name.chars().any(|ch| {
            ch.is_whitespace()
                || ch.is_control()
                || matches!(ch, '"' | '\'' | '<' | '>' | '/' | '=')
                // Unicode noncharacters are FDD0..=FDEF and the last two code points of each plane.
                || matches!(ch, '\u{fdd0}'..='\u{fdef}')
                || (u32::from(ch) & 0xffff) >= 0xfffe
        })
    {
        return Err(InvalidAttributeName);
    }
    let value = into_head_string(value);
    if let Some((_, current)) = attrs
        .iter_mut()
        .find(|(key, _)| key.eq_ignore_ascii_case(&name))
    {
        *current = value;
    } else {
        attrs.push((name, value));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MetaTag {
    attrs: HeadVec<(HeadString, HeadString), 4>,
    has_invalid_attribute_name: bool,
}

impl MetaTag {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn charset_utf8() -> Self {
        Self::new().attr("charset", "utf-8")
    }

    #[must_use]
    pub fn name_content(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new().attr("name", name).attr("content", content)
    }

    #[must_use]
    pub fn property_content(property: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new()
            .attr("property", property)
            .attr("content", content)
    }

    /// Sets or replaces an attribute in place. Rendering omits invalid names and
    /// [`Head::validate`] reports them. Use [`Self::try_attr`] for an immediate error.
    #[must_use]
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.has_invalid_attribute_name |= set_attribute(&mut self.attrs, name, value).is_err();
        self
    }

    /// Sets or replaces an attribute, matching its name ASCII case-insensitively.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeName`] for an empty name or one containing an HTML delimiter,
    /// whitespace, a control character or a Unicode noncharacter.
    pub fn try_attr(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, InvalidAttributeName> {
        set_attribute(&mut self.attrs, name, value)?;
        Ok(self)
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        out.write_str("<meta")?;
        for (name, value) in &self.attrs {
            write_attr(out, as_head_str(name), as_head_str(value))?;
        }
        out.write_char('>')
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinkTag {
    attrs: HeadVec<(HeadString, HeadString), 4>,
    has_invalid_attribute_name: bool,
}

impl LinkTag {
    #[must_use]
    pub fn new(rel: impl Into<String>, href: impl Into<String>) -> Self {
        Self::default().rel(rel).href(href)
    }

    #[must_use]
    pub fn rel(self, rel: impl Into<String>) -> Self {
        self.attr("rel", rel)
    }

    #[must_use]
    pub fn href(self, href: impl Into<String>) -> Self {
        self.attr("href", href)
    }

    #[must_use]
    pub fn hreflang(self, hreflang: impl Into<String>) -> Self {
        self.attr("hreflang", hreflang)
    }

    /// Sets or replaces an attribute in place. Rendering omits invalid names and
    /// [`Head::validate`] reports them. Use [`Self::try_attr`] for an immediate error.
    #[must_use]
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.has_invalid_attribute_name |= set_attribute(&mut self.attrs, name, value).is_err();
        self
    }

    /// Sets or replaces an attribute, matching its name ASCII case-insensitively.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeName`] for an empty name or one containing an HTML delimiter,
    /// whitespace, a control character or a Unicode noncharacter.
    pub fn try_attr(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, InvalidAttributeName> {
        set_attribute(&mut self.attrs, name, value)?;
        Ok(self)
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        out.write_str("<link")?;
        for (name, value) in &self.attrs {
            write_attr(out, as_head_str(name), as_head_str(value))?;
        }
        out.write_char('>')
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxImagePreview {
    None,
    Standard,
    Large,
}

impl MaxImagePreview {
    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Standard => "standard",
            Self::Large => "large",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RobotsDirectives {
    index: Option<bool>,
    follow: Option<bool>,
    nosnippet: bool,
    index_if_embedded: bool,
    noimageindex: bool,
    max_snippet: Option<i32>,
    max_image_preview: Option<MaxImagePreview>,
    max_video_preview: Option<i32>,
    unavailable_after: Option<HeadString>,
}

impl RobotsDirectives {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn index(mut self) -> Self {
        self.index = Some(true);
        self
    }

    #[must_use]
    pub fn noindex(mut self) -> Self {
        self.index = Some(false);
        self
    }

    #[must_use]
    pub fn follow(mut self) -> Self {
        self.follow = Some(true);
        self
    }

    #[must_use]
    pub fn nofollow(mut self) -> Self {
        self.follow = Some(false);
        self
    }

    #[must_use]
    pub fn nosnippet(mut self) -> Self {
        self.nosnippet = true;
        self
    }

    #[must_use]
    pub fn indexifembedded(mut self) -> Self {
        self.index_if_embedded = true;
        self
    }

    #[must_use]
    pub fn noimageindex(mut self) -> Self {
        self.noimageindex = true;
        self
    }

    #[must_use]
    pub fn max_snippet(mut self, value: i32) -> Self {
        self.max_snippet = Some(value);
        self
    }

    #[must_use]
    pub fn max_image_preview(mut self, value: MaxImagePreview) -> Self {
        self.max_image_preview = Some(value);
        self
    }

    #[must_use]
    pub fn max_image_preview_large(mut self) -> Self {
        self.max_image_preview = Some(MaxImagePreview::Large);
        self
    }

    #[must_use]
    pub fn max_video_preview(mut self, value: i32) -> Self {
        self.max_video_preview = Some(value);
        self
    }

    #[must_use]
    pub fn unavailable_after(mut self, value: impl Into<String>) -> Self {
        self.unavailable_after = Some(into_head_string(value));
        self
    }

    fn to_content(&self) -> Option<String> {
        let mut out = String::with_capacity(96);
        let mut is_first = true;

        if let Some(index) = self.index {
            push_robots_token(
                &mut out,
                &mut is_first,
                if index { "index" } else { "noindex" },
            );
        }
        if let Some(follow) = self.follow {
            push_robots_token(
                &mut out,
                &mut is_first,
                if follow { "follow" } else { "nofollow" },
            );
        }
        if self.nosnippet {
            push_robots_token(&mut out, &mut is_first, "nosnippet");
        }
        if self.index_if_embedded {
            push_robots_token(&mut out, &mut is_first, "indexifembedded");
        }
        if self.noimageindex {
            push_robots_token(&mut out, &mut is_first, "noimageindex");
        }
        if let Some(value) = self.max_snippet {
            push_robots_prefix(&mut out, &mut is_first, "max-snippet:");
            push_i32_string(&mut out, value);
        }
        if let Some(value) = self.max_image_preview {
            push_robots_prefix(&mut out, &mut is_first, "max-image-preview:");
            out.push_str(value.as_str());
        }
        if let Some(value) = self.max_video_preview {
            push_robots_prefix(&mut out, &mut is_first, "max-video-preview:");
            push_i32_string(&mut out, value);
        }
        if let Some(value) = &self.unavailable_after {
            push_robots_prefix(&mut out, &mut is_first, "unavailable_after:");
            out.push_str(as_head_str(value));
        }

        (!out.is_empty()).then_some(out)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenGraphMedia {
    url: Option<HeadString>,
    secure_url: Option<HeadString>,
    mime_type: Option<HeadString>,
    width: Option<u32>,
    height: Option<u32>,
    alt: Option<HeadString>,
}

impl OpenGraphMedia {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn secure_url(mut self, value: impl Into<String>) -> Self {
        self.secure_url = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn width(mut self, value: u32) -> Self {
        self.width = Some(value);
        self
    }

    #[must_use]
    pub fn height(mut self, value: u32) -> Self {
        self.height = Some(value);
        self
    }

    #[must_use]
    pub fn alt(mut self, value: impl Into<String>) -> Self {
        self.alt = Some(into_head_string(value));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W, prefix: &str) -> fmt::Result {
        if let Some(url) = &self.url {
            MetaTag::property_content(prefix, as_head_str(url)).write_to(out)?;
        }
        if let Some(secure_url) = &self.secure_url {
            MetaTag::property_content(format!("{prefix}:secure_url"), as_head_str(secure_url))
                .write_to(out)?;
        }
        if let Some(mime_type) = &self.mime_type {
            MetaTag::property_content(format!("{prefix}:type"), as_head_str(mime_type))
                .write_to(out)?;
        }
        if let Some(width) = self.width {
            write_meta_property_u32_suffix(out, prefix, ":width", width)?;
        }
        if let Some(height) = self.height {
            write_meta_property_u32_suffix(out, prefix, ":height", height)?;
        }
        if let Some(alt) = &self.alt {
            MetaTag::property_content(format!("{prefix}:alt"), as_head_str(alt)).write_to(out)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenGraphArticle {
    published_time: Option<HeadString>,
    modified_time: Option<HeadString>,
    expiration_time: Option<HeadString>,
    authors: HeadVec<HeadString, 2>,
    section: Option<HeadString>,
    tags: HeadVec<HeadString, 4>,
}

impl OpenGraphArticle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn published_time(mut self, value: impl Into<String>) -> Self {
        self.published_time = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn modified_time(mut self, value: impl Into<String>) -> Self {
        self.modified_time = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn expiration_time(mut self, value: impl Into<String>) -> Self {
        self.expiration_time = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn author(mut self, value: impl Into<String>) -> Self {
        self.authors.push(into_head_string(value));
        self
    }

    #[must_use]
    pub fn section(mut self, value: impl Into<String>) -> Self {
        self.section = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tags.push(into_head_string(value));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        for (property, value) in [
            ("article:published_time", self.published_time.as_deref()),
            ("article:modified_time", self.modified_time.as_deref()),
            ("article:expiration_time", self.expiration_time.as_deref()),
            ("article:section", self.section.as_deref()),
        ] {
            if let Some(value) = value {
                MetaTag::property_content(property, value).write_to(out)?;
            }
        }

        for author in &self.authors {
            MetaTag::property_content("article:author", as_head_str(author)).write_to(out)?;
        }
        for tag in &self.tags {
            MetaTag::property_content("article:tag", as_head_str(tag)).write_to(out)?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenGraph {
    title: Option<HeadString>,
    type_: Option<HeadString>,
    url: Option<HeadString>,
    image: Option<OpenGraphMedia>,
    video: Option<OpenGraphMedia>,
    audio: Option<OpenGraphMedia>,
    description: Option<HeadString>,
    locale: Option<HeadString>,
    locale_alternates: HeadVec<HeadString, 2>,
    site_name: Option<HeadString>,
    article: Option<OpenGraphArticle>,
}

impl OpenGraph {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn type_(mut self, value: impl Into<String>) -> Self {
        self.type_ = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(self.image.unwrap_or_default().url(value));
        self
    }

    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn alternate_locale(mut self, value: impl Into<String>) -> Self {
        self.locale_alternates.push(into_head_string(value));
        self
    }

    #[must_use]
    pub fn site_name(mut self, value: impl Into<String>) -> Self {
        self.site_name = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn image_alt(mut self, value: impl Into<String>) -> Self {
        self.image = Some(self.image.unwrap_or_default().alt(value));
        self
    }

    #[must_use]
    pub fn image_data<F>(mut self, build: F) -> Self
    where
        F: FnOnce(OpenGraphMedia) -> OpenGraphMedia,
    {
        self.image = Some(build(self.image.unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn video(mut self, value: impl Into<String>) -> Self {
        self.video = Some(self.video.unwrap_or_default().url(value));
        self
    }

    #[must_use]
    pub fn video_data<F>(mut self, build: F) -> Self
    where
        F: FnOnce(OpenGraphMedia) -> OpenGraphMedia,
    {
        self.video = Some(build(self.video.unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn audio(mut self, value: impl Into<String>) -> Self {
        self.audio = Some(self.audio.unwrap_or_default().url(value));
        self
    }

    #[must_use]
    pub fn audio_data<F>(mut self, build: F) -> Self
    where
        F: FnOnce(OpenGraphMedia) -> OpenGraphMedia,
    {
        self.audio = Some(build(self.audio.unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn article<F>(mut self, build: F) -> Self
    where
        F: FnOnce(OpenGraphArticle) -> OpenGraphArticle,
    {
        self.article = Some(build(self.article.unwrap_or_default()));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        for (property, value) in [
            ("og:title", self.title.as_deref()),
            ("og:type", self.type_.as_deref()),
            ("og:url", self.url.as_deref()),
        ] {
            if let Some(value) = value {
                MetaTag::property_content(property, value).write_to(out)?;
            }
        }

        if let Some(image) = &self.image {
            image.write_to(out, "og:image")?;
        }

        for (property, value) in [
            ("og:description", self.description.as_deref()),
            ("og:locale", self.locale.as_deref()),
            ("og:site_name", self.site_name.as_deref()),
        ] {
            if let Some(value) = value {
                MetaTag::property_content(property, value).write_to(out)?;
            }
        }
        if let Some(video) = &self.video {
            video.write_to(out, "og:video")?;
        }
        if let Some(audio) = &self.audio {
            audio.write_to(out, "og:audio")?;
        }
        if let Some(article) = &self.article {
            article.write_to(out)?;
        }

        for locale in &self.locale_alternates {
            MetaTag::property_content("og:locale:alternate", as_head_str(locale)).write_to(out)?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwitterCardKind {
    Summary,
    SummaryLargeImage,
    App,
    Player,
}

impl TwitterCardKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::SummaryLargeImage => "summary_large_image",
            Self::App => "app",
            Self::Player => "player",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TwitterPlayer {
    player_url: Option<HeadString>,
    width: Option<u32>,
    height: Option<u32>,
    stream: Option<HeadString>,
}

impl TwitterPlayer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.player_url = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn width(mut self, value: u32) -> Self {
        self.width = Some(value);
        self
    }

    #[must_use]
    pub fn height(mut self, value: u32) -> Self {
        self.height = Some(value);
        self
    }

    #[must_use]
    pub fn stream(mut self, value: impl Into<String>) -> Self {
        self.stream = Some(into_head_string(value));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        if let Some(url) = &self.player_url {
            MetaTag::name_content("twitter:player", as_head_str(url)).write_to(out)?;
        }
        if let Some(width) = self.width {
            write_meta_name_u32(out, "twitter:player:width", width)?;
        }
        if let Some(height) = self.height {
            write_meta_name_u32(out, "twitter:player:height", height)?;
        }
        if let Some(stream) = &self.stream {
            MetaTag::name_content("twitter:player:stream", as_head_str(stream)).write_to(out)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TwitterApp {
    iphone_name: Option<HeadString>,
    iphone_id: Option<HeadString>,
    iphone_url: Option<HeadString>,
    ipad_name: Option<HeadString>,
    ipad_id: Option<HeadString>,
    ipad_url: Option<HeadString>,
    googleplay_name: Option<HeadString>,
    googleplay_id: Option<HeadString>,
    googleplay_url: Option<HeadString>,
}

impl TwitterApp {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn iphone(
        mut self,
        name: impl Into<String>,
        id: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        self.iphone_name = Some(into_head_string(name));
        self.iphone_id = Some(into_head_string(id));
        self.iphone_url = Some(into_head_string(url));
        self
    }

    #[must_use]
    pub fn ipad(
        mut self,
        name: impl Into<String>,
        id: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        self.ipad_name = Some(into_head_string(name));
        self.ipad_id = Some(into_head_string(id));
        self.ipad_url = Some(into_head_string(url));
        self
    }

    #[must_use]
    pub fn googleplay(
        mut self,
        name: impl Into<String>,
        id: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        self.googleplay_name = Some(into_head_string(name));
        self.googleplay_id = Some(into_head_string(id));
        self.googleplay_url = Some(into_head_string(url));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        for (name, value) in [
            ("twitter:app:name:iphone", self.iphone_name.as_deref()),
            ("twitter:app:id:iphone", self.iphone_id.as_deref()),
            ("twitter:app:url:iphone", self.iphone_url.as_deref()),
            ("twitter:app:name:ipad", self.ipad_name.as_deref()),
            ("twitter:app:id:ipad", self.ipad_id.as_deref()),
            ("twitter:app:url:ipad", self.ipad_url.as_deref()),
            (
                "twitter:app:name:googleplay",
                self.googleplay_name.as_deref(),
            ),
            ("twitter:app:id:googleplay", self.googleplay_id.as_deref()),
            ("twitter:app:url:googleplay", self.googleplay_url.as_deref()),
        ] {
            if let Some(value) = value {
                MetaTag::name_content(name, value).write_to(out)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TwitterCard {
    card: Option<TwitterCardKind>,
    site: Option<HeadString>,
    site_id: Option<HeadString>,
    creator: Option<HeadString>,
    creator_id: Option<HeadString>,
    title: Option<HeadString>,
    description: Option<HeadString>,
    image: Option<HeadString>,
    image_alt: Option<HeadString>,
    player: Option<TwitterPlayer>,
    app: Option<TwitterApp>,
}

impl TwitterCard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn summary(mut self) -> Self {
        self.card = Some(TwitterCardKind::Summary);
        self
    }

    #[must_use]
    pub fn summary_large_image(mut self) -> Self {
        self.card = Some(TwitterCardKind::SummaryLargeImage);
        self
    }

    #[must_use]
    pub fn app(mut self) -> Self {
        self.card = Some(TwitterCardKind::App);
        self
    }

    #[must_use]
    pub fn player(mut self) -> Self {
        self.card = Some(TwitterCardKind::Player);
        self
    }

    #[must_use]
    pub fn site(mut self, value: impl Into<String>) -> Self {
        self.site = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn site_id(mut self, value: impl Into<String>) -> Self {
        self.site_id = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn creator(mut self, value: impl Into<String>) -> Self {
        self.creator = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn creator_id(mut self, value: impl Into<String>) -> Self {
        self.creator_id = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn image_alt(mut self, value: impl Into<String>) -> Self {
        self.image_alt = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn player_data<F>(mut self, build: F) -> Self
    where
        F: FnOnce(TwitterPlayer) -> TwitterPlayer,
    {
        self.player = Some(build(self.player.unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn app_data<F>(mut self, build: F) -> Self
    where
        F: FnOnce(TwitterApp) -> TwitterApp,
    {
        self.app = Some(build(self.app.unwrap_or_default()));
        self
    }

    fn write_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        if let Some(card) = self.card {
            MetaTag::name_content("twitter:card", card.as_str()).write_to(out)?;
        }

        for (name, value) in [
            ("twitter:site", self.site.as_deref()),
            ("twitter:site:id", self.site_id.as_deref()),
            ("twitter:creator", self.creator.as_deref()),
            ("twitter:creator:id", self.creator_id.as_deref()),
            ("twitter:title", self.title.as_deref()),
            ("twitter:description", self.description.as_deref()),
            ("twitter:image", self.image.as_deref()),
            ("twitter:image:alt", self.image_alt.as_deref()),
        ] {
            if let Some(value) = value {
                MetaTag::name_content(name, value).write_to(out)?;
            }
        }

        if let Some(player) = &self.player {
            player.write_to(out)?;
        }
        if let Some(app) = &self.app {
            app.write_to(out)?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Head {
    document: HeadDocumentMeta,
    charset_utf8: bool,
    title: Option<HeadString>,
    description: Option<HeadString>,
    viewport: Option<HeadString>,
    canonical: Option<HeadString>,
    alternates: HeadVec<(HeadString, HeadString), 8>,
    robots: Option<RobotsDirectives>,
    googlebot: Option<RobotsDirectives>,
    googlebot_news: Option<RobotsDirectives>,
    notranslate: bool,
    open_graph: Option<OpenGraph>,
    twitter_card: Option<TwitterCard>,
    theme_color: Option<HeadString>,
    color_scheme: Option<ColorSchemeHint>,
    google_site_verification: HeadVec<HeadString, 2>,
    meta_tags: HeadVec<MetaTag, 4>,
    link_tags: HeadVec<LinkTag, 4>,
    json_ld_scripts: HeadVec<HeadString, 2>,
}

impl Head {
    /// Creates a new builder for HTML head metadata.
    #[must_use]
    pub fn builder() -> HeadBuilder {
        HeadBuilder::new()
    }

    /// Renders the metadata as a full `<head>...</head>` string.
    ///
    /// # Panics
    ///
    /// Panics only if writing into the internal `String` fails, which should
    /// be impossible for `String`.
    #[must_use]
    pub fn to_head_string(&self) -> String {
        let mut out = String::new();
        self.write_head_to(&mut out)
            .expect("writing to String cannot fail");
        out
    }

    /// Renders the metadata as a minimal `<html ...><head>...</head></html>`
    /// document shell.
    ///
    /// # Panics
    ///
    /// Panics only if writing into the internal `String` fails, which should
    /// be impossible for `String`.
    #[must_use]
    pub fn to_document_string(&self) -> String {
        let mut out = String::new();
        self.write_document_to(&mut out)
            .expect("writing to String cannot fail");
        out
    }

    /// Writes the metadata as a full `<head>...</head>` block.
    ///
    /// # Errors
    ///
    /// Returns any formatting error produced by `out`.
    pub fn write_head_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        out.write_str("<head>")?;
        self.write_inner_to(out)?;
        out.write_str("</head>")
    }

    /// Writes the metadata as a minimal `<html ...><head>...</head></html>`
    /// document shell.
    ///
    /// # Errors
    ///
    /// Returns any formatting error produced by `out`.
    pub fn write_document_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        self.write_html_opening_tag_to(out)?;
        self.write_head_to(out)?;
        out.write_str("</html>")
    }

    /// Validates explicit head combinations that are easy to get wrong when
    /// tags are assembled programmatically.
    ///
    /// This stays intentionally narrow. It validates:
    /// - canonical and alternate URLs are absolute `http`/`https` URLs
    /// - Open Graph structured image alt text is not emitted without an image
    /// - Open Graph locale alternates do not exist without a primary locale
    /// - Twitter player/app metadata matches the selected card kind
    /// - custom meta and link attribute names are valid
    ///
    /// # Errors
    ///
    /// Returns the first validation error encountered.
    pub fn validate(&self) -> Result<(), HeadValidationError> {
        if let Some(canonical) = &self.canonical
            && !is_absolute_url(as_head_str(canonical))
        {
            return Err(HeadValidationError::RelativeCanonicalUrl {
                url: canonical.clone(),
            });
        }

        for (hreflang, href) in &self.alternates {
            if !is_absolute_url(as_head_str(href)) {
                return Err(HeadValidationError::RelativeAlternateUrl {
                    hreflang: hreflang.clone(),
                    href: href.clone(),
                });
            }
        }

        if let Some(open_graph) = &self.open_graph {
            if let Some(image) = &open_graph.image
                && image.alt.is_some()
                && image.url.is_none()
            {
                return Err(HeadValidationError::OpenGraphImageAltWithoutImage);
            }

            if !open_graph.locale_alternates.is_empty() && open_graph.locale.is_none() {
                return Err(HeadValidationError::OpenGraphLocaleAlternateWithoutLocale);
            }
        }

        if let Some(card) = &self.twitter_card {
            if card.player.is_some() && card.card != Some(TwitterCardKind::Player) {
                return Err(HeadValidationError::TwitterPlayerWithoutPlayerCard);
            }
            if card.app.is_some() && card.card != Some(TwitterCardKind::App) {
                return Err(HeadValidationError::TwitterAppWithoutAppCard);
            }
        }

        if self
            .meta_tags
            .iter()
            .any(|tag| tag.has_invalid_attribute_name)
            || self
                .link_tags
                .iter()
                .any(|tag| tag.has_invalid_attribute_name)
        {
            return Err(HeadValidationError::InvalidAttributeName);
        }

        Ok(())
    }

    fn write_html_opening_tag_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        out.write_str("<html")?;
        if let Some(lang) = &self.document.lang {
            write_attr(out, "lang", lang)?;
        }
        if let Some(dir) = self.document.dir {
            write_attr(out, "dir", dir.as_str())?;
        }
        if let Some(prefix) = &self.document.prefix {
            write_attr(out, "prefix", prefix)?;
        }
        out.write_char('>')
    }

    fn write_inner_to<W: fmt::Write>(&self, out: &mut W) -> fmt::Result {
        if self.charset_utf8 {
            MetaTag::charset_utf8().write_to(out)?;
        }

        if let Some(title) = &self.title {
            out.write_str("<title>")?;
            write_text(out, title)?;
            out.write_str("</title>")?;
        }

        if let Some(description) = &self.description {
            MetaTag::name_content("description", as_head_str(description)).write_to(out)?;
        }

        if let Some(viewport) = &self.viewport {
            MetaTag::name_content("viewport", as_head_str(viewport)).write_to(out)?;
        }

        if let Some(robots) = &self.robots
            && let Some(content) = robots.to_content()
        {
            MetaTag::name_content("robots", content).write_to(out)?;
        }

        if let Some(googlebot) = &self.googlebot
            && let Some(content) = googlebot.to_content()
        {
            MetaTag::name_content("googlebot", content).write_to(out)?;
        }

        if let Some(googlebot_news) = &self.googlebot_news
            && let Some(content) = googlebot_news.to_content()
        {
            MetaTag::name_content("googlebot-news", content).write_to(out)?;
        }

        if self.notranslate {
            MetaTag::name_content("google", "notranslate").write_to(out)?;
        }

        if let Some(canonical) = &self.canonical {
            LinkTag::new("canonical", as_head_str(canonical)).write_to(out)?;
        }

        for (hreflang, href) in &self.alternates {
            LinkTag::new("alternate", as_head_str(href))
                .hreflang(as_head_str(hreflang))
                .write_to(out)?;
        }

        if let Some(open_graph) = &self.open_graph {
            open_graph.write_to(out)?;
        }

        if let Some(twitter_card) = &self.twitter_card {
            twitter_card.write_to(out)?;
        }

        if let Some(theme_color) = &self.theme_color {
            MetaTag::name_content("theme-color", as_head_str(theme_color)).write_to(out)?;
        }

        if let Some(color_scheme) = self.color_scheme {
            MetaTag::name_content("color-scheme", color_scheme.as_str()).write_to(out)?;
        }

        for token in &self.google_site_verification {
            MetaTag::name_content("google-site-verification", as_head_str(token)).write_to(out)?;
        }

        for meta in &self.meta_tags {
            meta.write_to(out)?;
        }

        for link in &self.link_tags {
            link.write_to(out)?;
        }

        for json in &self.json_ld_scripts {
            out.write_str(r#"<script type="application/ld+json">"#)?;
            // A JSON Unicode escape preserves the string value in an HTML raw-text element.
            for (index, segment) in as_head_str(json).split('<').enumerate() {
                if index != 0 {
                    out.write_str(r"\u003c")?;
                }
                out.write_str(segment)?;
            }
            out.write_str("</script>")?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadBuilder {
    head: Head,
}

impl Default for HeadBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            head: Head {
                charset_utf8: true,
                ..Head::default()
            },
        }
    }

    /// Start a builder pre-populated with `head`'s current state.
    ///
    /// Symmetric to [`Self::new`] but skips the default reset — every
    /// field on `head` is preserved verbatim until a setter overwrites
    /// it. This is the seed for *overlay* flows where one builder
    /// layer (e.g. an SEO route's metadata) modifies a previously-built
    /// `Head` without rebuilding it from scratch.
    ///
    /// Use [`Self::new`] when you want the canonical defaults
    /// (`charset_utf8 = true`, everything else empty);
    /// use `from_head` when you want to mutate an already-installed
    /// `Head` field-by-field while every untouched field survives.
    #[must_use]
    pub fn from_head(head: Head) -> Self {
        Self { head }
    }

    #[must_use]
    pub fn lang(mut self, lang: impl Into<String>) -> Self {
        self.head.document.lang = Some(into_head_string(lang));
        self
    }

    #[must_use]
    pub fn dir(mut self, dir: Direction) -> Self {
        self.head.document.dir = Some(dir);
        self
    }

    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.head.document.prefix = Some(into_head_string(prefix));
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.head.title = Some(into_head_string(title));
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.head.description = Some(into_head_string(description));
        self
    }

    #[must_use]
    pub fn viewport(mut self, viewport: impl Into<String>) -> Self {
        self.head.viewport = Some(into_head_string(viewport));
        self
    }

    #[must_use]
    pub fn canonical(mut self, canonical: impl Into<String>) -> Self {
        self.head.canonical = Some(into_head_string(canonical));
        self
    }

    #[must_use]
    pub fn alternate_locale(
        mut self,
        hreflang: impl Into<String>,
        href: impl Into<String>,
    ) -> Self {
        self.head
            .alternates
            .push((into_head_string(hreflang), into_head_string(href)));
        self
    }

    #[must_use]
    pub fn alternate_x_default(self, href: impl Into<String>) -> Self {
        self.alternate_locale("x-default", href)
    }

    #[must_use]
    pub fn robots<F>(mut self, build: F) -> Self
    where
        F: FnOnce(RobotsDirectives) -> RobotsDirectives,
    {
        self.head.robots = Some(build(self.head.robots.take().unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn googlebot<F>(mut self, build: F) -> Self
    where
        F: FnOnce(RobotsDirectives) -> RobotsDirectives,
    {
        self.head.googlebot = Some(build(self.head.googlebot.take().unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn googlebot_news<F>(mut self, build: F) -> Self
    where
        F: FnOnce(RobotsDirectives) -> RobotsDirectives,
    {
        self.head.googlebot_news = Some(build(self.head.googlebot_news.take().unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn notranslate(mut self) -> Self {
        self.head.notranslate = true;
        self
    }

    #[must_use]
    pub fn open_graph<F>(mut self, build: F) -> Self
    where
        F: FnOnce(OpenGraph) -> OpenGraph,
    {
        self.head.open_graph = Some(build(self.head.open_graph.take().unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn twitter_card<F>(mut self, build: F) -> Self
    where
        F: FnOnce(TwitterCard) -> TwitterCard,
    {
        self.head.twitter_card = Some(build(self.head.twitter_card.take().unwrap_or_default()));
        self
    }

    #[must_use]
    pub fn localized<F>(mut self, build: F) -> Self
    where
        F: FnOnce(HeadLocalization) -> HeadLocalization,
    {
        let localized = build(HeadLocalization::new());

        if let Some(lang) = localized.lang {
            self.head.document.lang = Some(lang);
        }
        if let Some(title) = localized.title {
            self.head.title = Some(title);
        }
        if let Some(description) = localized.description {
            self.head.description = Some(description);
        }
        self.head.alternates.extend(localized.alternates);

        if self.head.open_graph.is_some()
            || localized.open_graph_locale.is_some()
            || localized.image_alt.is_some()
        {
            let mut open_graph = self.head.open_graph.take().unwrap_or_default();
            if let Some(locale) = localized.open_graph_locale {
                open_graph.locale = Some(locale);
            }
            if let Some(image_alt) = localized.image_alt {
                open_graph.image = Some(open_graph.image.unwrap_or_default().alt(image_alt));
            }
            self.head.open_graph = Some(open_graph);
        }

        self
    }

    #[must_use]
    pub fn twitter_card_summary_large_image(self) -> Self {
        self.twitter_card(TwitterCard::summary_large_image)
    }

    #[must_use]
    pub fn theme_color(mut self, value: impl Into<String>) -> Self {
        self.head.theme_color = Some(into_head_string(value));
        self
    }

    #[must_use]
    pub fn color_scheme(mut self, value: ColorSchemeHint) -> Self {
        self.head.color_scheme = Some(value);
        self
    }

    #[must_use]
    pub fn google_site_verification(mut self, token: impl Into<String>) -> Self {
        self.head
            .google_site_verification
            .push(into_head_string(token));
        self
    }

    #[must_use]
    pub fn verification(self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.meta(MetaTag::name_content(name, content))
    }

    #[must_use]
    pub fn manifest(self, href: impl Into<String>) -> Self {
        self.link(LinkTag::new("manifest", href))
    }

    #[must_use]
    pub fn icon(self, href: impl Into<String>) -> Self {
        self.link(LinkTag::new("icon", href))
    }

    #[must_use]
    pub fn apple_touch_icon(self, href: impl Into<String>) -> Self {
        self.link(LinkTag::new("apple-touch-icon", href))
    }

    #[must_use]
    pub fn json_ld_raw(mut self, json: impl Into<String>) -> Self {
        self.head.json_ld_scripts.push(into_head_string(json));
        self
    }

    #[cfg(feature = "head-json-ld")]
    /// Adds a typed JSON-LD document from `rs-json` 0.6 with its `ld` feature enabled.
    ///
    /// # Errors
    ///
    /// Returns any serialization error produced while rendering the
    /// `JsonLdDocument` into compact JSON.
    pub fn json_ld_document(
        mut self,
        document: &rs_json::JsonLdDocument,
    ) -> Result<Self, rs_json::JsonSerdeError> {
        self.head
            .json_ld_scripts
            .push(into_head_string(document.to_json_string()?));
        Ok(self)
    }

    #[must_use]
    pub fn meta(mut self, meta: MetaTag) -> Self {
        self.head.meta_tags.push(meta);
        self
    }

    #[must_use]
    pub fn meta_name(self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.meta(MetaTag::name_content(name, content))
    }

    #[must_use]
    pub fn link(mut self, link: LinkTag) -> Self {
        self.head.link_tags.push(link);
        self
    }

    #[must_use]
    pub fn build(self) -> Head {
        self.head
    }

    /// Builds the head and checks custom attribute names and SEO/social metadata
    /// with [`Head::validate`].
    ///
    /// # Errors
    ///
    /// Returns the first validation error encountered.
    pub fn build_validated(self) -> Result<Head, HeadValidationError> {
        let head = self.build();
        head.validate()?;
        Ok(head)
    }
}

fn write_attr<W: fmt::Write>(out: &mut W, name: &str, value: &str) -> fmt::Result {
    write_attr_open(out, name)?;
    out.write_str(encode_double_quoted_attribute(value).as_ref())?;
    out.write_char('"')
}

fn write_text<W: fmt::Write>(out: &mut W, value: &str) -> fmt::Result {
    out.write_str(encode_text(value).as_ref())
}

fn is_absolute_url(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || value
            .bytes()
            .any(|b| b.is_ascii_control() || matches!(b, b' ' | b'\\'))
    {
        return false;
    }
    // An extra slash would let the URL parser recover a host from the path.
    !rest.starts_with(['/', '?', '#']) && url::Url::parse(value).is_ok_and(|url| url.has_host())
}

fn push_robots_separator(out: &mut String, is_first: &mut bool) {
    if *is_first {
        *is_first = false;
    } else {
        out.push_str(", ");
    }
}

fn push_robots_token(out: &mut String, is_first: &mut bool, token: &str) {
    push_robots_separator(out, is_first);
    out.push_str(token);
}

fn push_robots_prefix(out: &mut String, is_first: &mut bool, prefix: &str) {
    push_robots_separator(out, is_first);
    out.push_str(prefix);
}

fn push_i32_string(out: &mut String, value: i32) {
    #[cfg(feature = "perf-itoa")]
    {
        let mut buffer = ItoaBuffer::new();
        out.push_str(buffer.format(value));
    }
    #[cfg(not(feature = "perf-itoa"))]
    {
        out.push_str(&value.to_string());
    }
}

fn write_u32_numeric<W: fmt::Write>(out: &mut W, value: u32) -> fmt::Result {
    #[cfg(feature = "perf-itoa")]
    {
        let mut buffer = ItoaBuffer::new();
        out.write_str(buffer.format(value))
    }
    #[cfg(not(feature = "perf-itoa"))]
    {
        write!(out, "{value}")
    }
}

fn write_attr_open<W: fmt::Write>(out: &mut W, name: &str) -> fmt::Result {
    out.write_char(' ')?;
    out.write_str(name)?;
    out.write_char('=')?;
    out.write_char('"')
}

fn write_meta_property_u32_suffix<W: fmt::Write>(
    out: &mut W,
    prefix: &str,
    suffix: &str,
    value: u32,
) -> fmt::Result {
    out.write_str("<meta")?;
    write_attr_open(out, "property")?;
    out.write_str(prefix)?;
    out.write_str(suffix)?;
    out.write_char('"')?;
    write_attr_open(out, "content")?;
    write_u32_numeric(out, value)?;
    out.write_char('"')?;
    out.write_char('>')
}

fn write_meta_name_u32<W: fmt::Write>(out: &mut W, name: &str, value: u32) -> fmt::Result {
    out.write_str("<meta")?;
    write_attr_open(out, "name")?;
    out.write_str(name)?;
    out.write_char('"')?;
    write_attr_open(out, "content")?;
    write_u32_numeric(out, value)?;
    out.write_char('"')?;
    out.write_char('>')
}
