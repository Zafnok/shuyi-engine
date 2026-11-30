//! A proportional font (ADR-0176): glyphs of their own widths, each a
//! rectangle on one of the font's pages, placed from a pen that moves by
//! each glyph's advance and the kerning between two glyphs. Text runs
//! (ticket 2334) draw it anywhere in console pixels; the cell grid draws
//! [`FontAtlasDef`](super::FontAtlasDef) instead.
//!
//! Its files: the engine's RON form ([`ProportionalFontRon`]) and
//! `BMFont`'s text form ([`BmFont`](super::bmfont::BmFont)). Each names its
//! pages by file name, found beside the font file and checked
//! ([`ProportionalFont::page_problems`]).
//!
//! Layout reads a font only through [`ProportionalFont::glyph`],
//! [`ProportionalFont::get`] and [`ProportionalFont::kerning`], by
//! [`GlyphRef`]: a shaper replaces that one step later (ADR-0176 §7).
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{AtlasRect, describe};
use crate::error::ContentError;
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::image::png_size;
use crate::ron::parse_ron;

impl AssetKind for ProportionalFont {
    const NAME: &str = "proportional font";
}

/// A proportional font: its line's metrics, its pages and its glyphs, and
/// the kerning between pairs of them. Integers only.
///
/// Data read from a file (ADR-0039 kind 5): build one in code with
/// [`ProportionalFont::new`] and assign the rest. A field added later is
/// `#[serde(default)]`, so every file still loads.
///
/// ```
/// use shuyi_assets::font::{AtlasRect, Glyph, ProportionalFont};
///
/// let mut font = ProportionalFont::new(8);
/// font.baseline = 7;
/// font.pages = vec!["title_0.png".into()];
/// let rect = AtlasRect { x: 0, y: 0, w: 5, h: 7 };
/// font.glyphs.insert('A', Glyph::new(0, rect, 6));
/// font.glyphs.insert('V', Glyph::new(0, AtlasRect { x: 6, ..rect }, 6));
/// font.kerning.insert(('A', 'V'), -1);
/// assert!(font.problems("AV").is_empty());
///
/// let (a, v) = (font.glyph('A').unwrap(), font.glyph('V').unwrap());
/// assert_eq!(font.get(a).map(|g| g.advance), Some(6));
/// assert_eq!(font.kerning(a, v), -1);
/// assert_eq!(font.kerning(v, a), 0);
/// assert_eq!(font.glyph('Z'), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProportionalFont {
    /// One line's top to the next line's top, in pixels.
    pub line_height: u16,
    /// A line's top to its baseline, in pixels: at most
    /// [`line_height`](Self::line_height).
    pub baseline: u16,
    /// The pages' file names, as written, each beside the font file
    /// (`title_0.png`). A glyph names its page by its place here.
    #[serde(default)]
    pub pages: Vec<String>,
    /// Every glyph, by the character it draws.
    #[serde(default)]
    pub glyphs: BTreeMap<char, Glyph>,
    /// Pixels added to the first glyph's advance when the second follows
    /// it; a pair not here adds none.
    #[serde(default)]
    pub kerning: BTreeMap<(char, char), i16>,
}

/// One glyph of a [`ProportionalFont`].
///
/// Data read from a file (ADR-0039 kind 5): build one with [`Glyph::new`]
/// and assign the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Glyph {
    /// Its page: a place in [`ProportionalFont::pages`].
    pub page: u16,
    /// Its pixels on the page.
    pub rect: AtlasRect,
    /// From the pen and the line's top to the rectangle's top-left corner,
    /// in pixels: `(x, y)`.
    #[serde(default)]
    pub offset: (i16, i16),
    /// How far the pen moves after it, in pixels, before kerning.
    pub advance: u16,
}

impl Glyph {
    /// The glyph at `rect` on page `page`, drawn at the pen and the line's
    /// top (no offset), the pen moving `advance` pixels after it.
    pub const fn new(page: u16, rect: AtlasRect, advance: u16) -> Self {
        Self {
            page,
            rect,
            offset: (0, 0),
            advance,
        }
    }
}

/// A glyph of a font, as layout names it: opaque, so a shaped font's glyph
/// that draws no single character (a ligature) can be one later
/// (ADR-0176 §7). Today it holds the character the glyph draws. Found with
/// [`ProportionalFont::glyph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphRef(char);

impl ProportionalFont {
    /// A font of lines `line_height` pixels apart, its baseline at the
    /// line's bottom, with no pages, glyphs or kerning: assign them, and
    /// [`baseline`](Self::baseline) for a font whose letters go below it.
    pub const fn new(line_height: u16) -> Self {
        Self {
            line_height,
            baseline: line_height,
            pages: Vec::new(),
            glyphs: BTreeMap::new(),
            kerning: BTreeMap::new(),
        }
    }

    /// The glyph that draws `c`, if the font has one: the font's
    /// character map, the one way from text to glyphs.
    pub fn glyph(&self, c: char) -> Option<GlyphRef> {
        self.glyphs.contains_key(&c).then_some(GlyphRef(c))
    }

    /// The glyph `glyph` names, if it is this font's.
    pub fn get(&self, glyph: GlyphRef) -> Option<&Glyph> {
        self.glyphs.get(&glyph.0)
    }

    /// The pixels added to `first`'s advance when `second` follows it: 0
    /// for a pair the font doesn't kern.
    pub fn kerning(&self, first: GlyphRef, second: GlyphRef) -> i16 {
        self.kerning.get(&(first.0, second.0)).copied().unwrap_or(0)
    }

    /// Problems with the font on its own, in plain words: a line height of
    /// 0, a baseline below the line, a glyph on a page the font lacks, a
    /// glyph of `required` it lacks, a kerning pair naming a glyph it
    /// lacks.
    pub fn problems(&self, required: &str) -> Vec<String> {
        let mut out = Vec::new();
        if self.line_height == 0 {
            out.push("line_height must be greater than 0".to_owned());
        }
        if self.baseline > self.line_height {
            out.push(format!(
                "baseline {} is below the line, which is {} pixels high",
                self.baseline, self.line_height
            ));
        }
        let pages = self.pages.len();
        for (&c, glyph) in &self.glyphs {
            if usize::from(glyph.page) >= pages {
                out.push(format!(
                    "{} is on page {}, but the font has {pages} page(s)",
                    describe(c),
                    glyph.page
                ));
            }
        }
        let mut missing: Vec<char> = required
            .chars()
            .filter(|c| !self.glyphs.contains_key(c))
            .collect();
        missing.sort_unstable();
        missing.dedup();
        if !missing.is_empty() {
            let named: Vec<String> = missing.into_iter().map(describe).collect();
            out.push(format!("missing required glyphs: {}", named.join(", ")));
        }
        for &(first, second) in self.kerning.keys() {
            for c in [first, second] {
                if !self.glyphs.contains_key(&c) {
                    out.push(format!(
                        "kerning {} then {} names {}, which the font lacks",
                        describe(first),
                        describe(second),
                        describe(c)
                    ));
                }
            }
        }
        out
    }

    /// Each glyph of page `page` whose rectangle reaches past a page of
    /// `width × height` pixels, with what is wrong.
    fn outside(&self, page: u16, width: u32, height: u32) -> impl Iterator<Item = (char, String)> {
        self.glyphs
            .iter()
            .filter(move |(_, glyph)| glyph.page == page)
            .filter(move |(_, glyph)| {
                let r = glyph.rect;
                u64::from(r.x) + u64::from(r.w) > u64::from(width)
                    || u64::from(r.y) + u64::from(r.h) > u64::from(height)
            })
            .map(move |(&c, glyph)| {
                let r = glyph.rect;
                let message = format!(
                    "glyph {}: its rect at ({}, {}), {}×{}, reaches past page {page}, which is \
                     {width}×{height} pixels",
                    describe(c),
                    r.x,
                    r.y,
                    r.w,
                    r.h
                );
                (c, message)
            })
    }

    /// Problems fitting the glyphs of page `page` onto a picture of
    /// `width × height` pixels: a glyph's rectangle outside it.
    pub fn page_problems(&self, page: u16, width: u32, height: u32) -> Vec<String> {
        self.outside(page, width, height)
            .map(|(_, message)| message)
            .collect()
    }

    /// The font, checked with the pages beside `file`: its
    /// [`problems`](Self::problems) against `required`, each page's PNG
    /// read through `cx` (a page missing or not a PNG names the page's
    /// path), and each glyph inside its page. A glyph's error is placed at
    /// its line of `file` when `line_of` knows it.
    pub(crate) fn checked(
        self,
        file: &AssetPath,
        cx: &DecodeCx<'_>,
        required: &str,
        line_of: impl Fn(char) -> Option<u32>,
    ) -> Result<Self, Vec<ContentError>> {
        let mut errors: Vec<ContentError> = self
            .problems(required)
            .into_iter()
            .map(|m| ContentError::new(file.shown(), m))
            .collect();
        for (page, name) in self.pages.iter().enumerate() {
            let path = file.sibling(name);
            let shown = cx.shown(&path);
            let size = cx.bytes(&path).map(|bytes| png_size(&bytes));
            match size {
                None => errors.push(ContentError::not_found(shown)),
                Some(None) => errors.push(ContentError::new(shown, "not a valid PNG file")),
                Some(Some((width, height))) => {
                    // A page past `u16::MAX` holds no glyph: `problems` said so.
                    let Ok(page) = u16::try_from(page) else {
                        continue;
                    };
                    for (c, message) in self.outside(page, width, height) {
                        let error = ContentError::new(file.shown(), format!("{message} ({name})"));
                        errors.push(match line_of(c) {
                            Some(line) => error.at(line, None),
                            None => error,
                        });
                    }
                }
            }
        }
        if errors.is_empty() {
            Ok(self)
        } else {
            Err(errors)
        }
    }
}

/// A proportional font in the engine's RON form (`proportional-font`,
/// `.ron`), checked with its pages beside it and the glyphs the game
/// requires.
///
/// ```ron
/// (
///     line_height: 8,
///     baseline: 7,
///     pages: ["title_0.png"],
///     glyphs: {
///         'A': (page: 0, rect: (x: 0, y: 0, w: 5, h: 7), advance: 6),
///         'V': (page: 0, rect: (x: 6, y: 0, w: 5, h: 7), advance: 6),
///     },
///     kerning: {('A', 'V'): -1},
/// )
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProportionalFontRon {
    required: String,
}

impl ProportionalFontRon {
    /// The form of a font that must hold every glyph of `required`.
    pub fn requiring(required: impl Into<String>) -> Self {
        Self {
            required: required.into(),
        }
    }
}

impl TextFormat for ProportionalFontRon {
    type Asset = ProportionalFont;

    fn id(&self) -> &'static str {
        "proportional-font"
    }

    fn read(
        &self,
        file: &AssetPath,
        source: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<ProportionalFont, Vec<ContentError>> {
        let font: ProportionalFont = parse_ron(file.shown(), source).map_err(|e| vec![e])?;
        font.checked(file, cx, &self.required, |_| None)
    }
}

#[cfg(test)]
mod tests;
