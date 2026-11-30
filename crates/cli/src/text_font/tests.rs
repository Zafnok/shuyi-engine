//! The RON form's writer: one glyph a line, no offset or kerning written
//! when there is none, and read back equal.

use shuyi_assets::font::ProportionalFont;
use shuyi_assets::ron::parse_ron;

use super::font_ron;

/// A font in the RON form `font_ron` writes.
const WRITTEN: &str = "(
    line_height: 8,
    baseline: 7,
    pages: [\"a_0.png\", \"a_1.png\"],
    glyphs: {
        ' ': (page: 0, rect: (x: 0, y: 0, w: 0, h: 0), advance: 3),
        'A': (page: 0, rect: (x: 0, y: 0, w: 5, h: 7), advance: 6),
        'Ж': (page: 1, rect: (x: 0, y: 0, w: 7, h: 7), offset: (0, -1), advance: 8),
    },
    kerning: {
        ('A', ' '): -1,
    },
)
";

#[test]
fn a_font_is_written_one_glyph_a_line_and_reads_back_equal() {
    let font: ProportionalFont = parse_ron("a.ron", WRITTEN).unwrap();
    let text = font_ron(&font);
    assert_eq!(text, WRITTEN);
    assert!(!text.contains('\r'));
    assert_eq!(parse_ron::<ProportionalFont>("a.ron", &text), Ok(font));
}

#[test]
fn a_font_without_kerning_leaves_it_out() {
    let mut font = ProportionalFont::new(10);
    font.pages = vec!["b.png".to_owned()];
    let text = font_ron(&font);
    assert_eq!(
        text,
        "(\n    line_height: 10,\n    baseline: 10,\n    pages: [\"b.png\"],\n    glyphs: {},\n)\n"
    );
    assert_eq!(parse_ron::<ProportionalFont>("b.ron", &text), Ok(font));
}
