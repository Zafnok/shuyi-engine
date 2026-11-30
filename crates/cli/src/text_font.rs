//! The writer of a proportional font's RON form
//! (`shuyi_assets::font::ProportionalFont`, ADR-0178): what `import
//! --print` prints a `BMFont` as, and what `text-font` will write a TTF or
//! OTF baked as (ticket 3804).

use std::collections::BTreeMap;

use serde::Serialize;
use shuyi_assets::font::{AtlasRect, Glyph, ProportionalFont};

/// What the RON form holds: a [`ProportionalFont`], without its kerning
/// when it has none.
#[derive(Serialize)]
struct FontBody<'a> {
    line_height: u16,
    baseline: u16,
    pages: &'a [String],
    glyphs: BTreeMap<char, GlyphBody>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    kerning: &'a BTreeMap<(char, char), i16>,
}

/// A [`Glyph`], without its offset when it is none.
#[derive(Serialize)]
struct GlyphBody {
    page: u16,
    rect: AtlasRect,
    #[serde(skip_serializing_if = "Offset::is_origin")]
    offset: Offset,
    advance: u16,
}

/// A glyph's offset, written as the pair it is.
#[derive(Serialize)]
#[serde(transparent)]
struct Offset((i16, i16));

impl Offset {
    /// Whether it moves the glyph nowhere.
    fn is_origin(&self) -> bool {
        self.0 == (0, 0)
    }
}

impl From<&Glyph> for GlyphBody {
    fn from(glyph: &Glyph) -> Self {
        Self {
            page: glyph.page,
            rect: glyph.rect,
            offset: Offset(glyph.offset),
            advance: glyph.advance,
        }
    }
}

/// `font` in the engine's RON form, one glyph a line, its lines ended by
/// LF on every system: what `ProportionalFontRon` reads back equal.
pub(crate) fn font_ron(font: &ProportionalFont) -> String {
    let body = FontBody {
        line_height: font.line_height,
        baseline: font.baseline,
        pages: &font.pages,
        glyphs: font.glyphs.iter().map(|(&c, g)| (c, g.into())).collect(),
        kerning: &font.kerning,
    };
    // A glyph and a kerning pair each on one line, the pages on one.
    let config = shuyi_assets::ron::pretty_config()
        .depth_limit(2)
        .compact_arrays(true);
    // Plain data of strings, numbers and maps: it always serializes.
    let text = shuyi_assets::ron::to_string_pretty(&body, config).unwrap_or_default();
    format!("{text}\n")
}

#[cfg(test)]
mod tests;
