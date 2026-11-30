//! A proportional font's tests: its checks, one case each, and how layout
//! reads it (`glyph`, `get`, `kerning`), on the tiny fixture.
use super::*;
use crate::format::builtin_tests::{TINY_RON, bundle, tiny_font_files};

/// The tiny fixture, read alone.
fn tiny() -> ProportionalFont {
    parse_ron("tiny.ron", TINY_RON).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn layout_reads_the_font_by_glyph() {
    let font = tiny();
    let (a, v) = (font.glyph('A').unwrap(), font.glyph('V').unwrap());
    assert_eq!(font.kerning(a, v), -1);
    // No pair the other way, and none with a glyph the font lacks.
    assert_eq!(font.kerning(v, a), 0);
    assert_eq!(font.glyph('B'), None);
    let zhe = font.get(font.glyph('Ж').unwrap()).unwrap();
    assert_eq!((zhe.page, zhe.offset, zhe.advance), (1, (0, 1), 8));
    assert_eq!(
        zhe.rect,
        AtlasRect {
            x: 0,
            y: 0,
            w: 7,
            h: 7
        }
    );
    // A font without the glyph gives none for it.
    assert_eq!(ProportionalFont::new(8).get(a), None);
}

#[test]
fn a_new_font_has_its_baseline_at_the_bottom_and_nothing_else() {
    let font = ProportionalFont::new(12);
    assert_eq!((font.line_height, font.baseline), (12, 12));
    assert!(font.pages.is_empty() && font.glyphs.is_empty() && font.kerning.is_empty());
    assert_eq!(font.problems(""), Vec::<String>::new());
}

#[test]
fn each_problem_of_a_font_on_its_own_is_named() {
    assert_eq!(tiny().problems("AV Ж"), Vec::<String>::new());
    let mut zero = tiny();
    zero.line_height = 0;
    zero.baseline = 0;
    assert_eq!(zero.problems(""), ["line_height must be greater than 0"]);
    let mut low = tiny();
    low.baseline = 9;
    assert_eq!(
        low.problems(""),
        ["baseline 9 is below the line, which is 8 pixels high"]
    );
    let mut one_page = tiny();
    one_page.pages.pop();
    assert_eq!(
        one_page.problems(""),
        ["'Ж' (U+0416) is on page 1, but the font has 1 page(s)"]
    );
    assert_eq!(
        tiny().problems("BAB?"),
        ["missing required glyphs: '?' (U+003F), 'B' (U+0042)"]
    );
    let mut kerned = tiny();
    kerned.kerning.insert(('V', 'W'), 1);
    assert_eq!(
        kerned.problems(""),
        ["kerning 'V' (U+0056) then 'W' (U+0057) names 'W' (U+0057), which the font lacks"]
    );
}

#[test]
fn a_glyph_outside_its_page_is_named() {
    let font = tiny();
    assert_eq!(font.page_problems(0, 16, 8), Vec::<String>::new());
    assert_eq!(font.page_problems(1, 7, 7), Vec::<String>::new());
    assert_eq!(
        font.page_problems(1, 7, 6),
        ["glyph 'Ж' (U+0416): its rect at (0, 0), 7×7, reaches past page 1, which is 7×6 pixels"]
    );
    // A rectangle at the far end of the numbers doesn't wrap around.
    let mut far = ProportionalFont::new(8);
    let rect = AtlasRect {
        x: u32::MAX,
        y: 0,
        w: 2,
        h: 1,
    };
    far.glyphs.insert('x', Glyph::new(0, rect, 1));
    assert_eq!(far.page_problems(0, 16, 8).len(), 1);
}

#[test]
fn pages_are_found_beside_the_font_file() {
    // The same font one folder down finds its pages there.
    let files: Vec<(&'static str, Vec<u8>)> = tiny_font_files()
        .into_iter()
        .map(|(path, bytes)| (&*Box::leak(format!("ui/{path}").into_boxed_str()), bytes))
        .collect();
    let files = bundle(files);
    let format = ProportionalFontRon::default();
    let file = AssetPath::in_bundle(files, "ui/fonts/tiny.ron");
    let read = format.read(&file, TINY_RON, &DecodeCx::in_bundle(files));
    assert_eq!(read, Ok(tiny()));
    // At the root, none of them is there.
    let errors = format
        .read(
            &AssetPath::new("tiny.ron"),
            TINY_RON,
            &DecodeCx::in_bundle(files),
        )
        .unwrap_err();
    let shown: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/tiny_0.png: file not found in asset bundle",
            "base/tiny_1.png: file not found in asset bundle"
        ]
    );
    // A file that isn't a PNG is said so.
    let broken = bundle(vec![
        ("tiny_0.png", b"not a picture".to_vec()),
        ("tiny_1.png", crate::image::png_header(8, 8)),
    ]);
    let file = AssetPath::in_bundle(broken, "tiny.ron");
    let errors = format
        .read(&file, TINY_RON, &DecodeCx::in_bundle(broken))
        .unwrap_err();
    assert_eq!(
        errors[0].to_string(),
        "base/tiny_0.png: not a valid PNG file"
    );
}
