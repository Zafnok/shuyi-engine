//! The RON form's writer: one glyph a line, no offset or kerning written
//! when there is none, and read back equal; and `text-font` on the fixture
//! TTF (ticket 3804).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::font::ProportionalFont;
use shuyi_assets::format::Formats;
use shuyi_assets::ron::parse_ron;

use super::{NO_RECT, PAGE_WIDTH, RunOptions, font_ron, layout, run};
use crate::codec::decode_png;
use crate::font_atlas::outline::Raster;
use crate::font_atlas::outline::tests::{GLYPHS, fixture_ttf, trimmed};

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

/// A folder of its own for `name`, made empty, with the fixture TTF in it
/// as `fixture.ttf`.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-text-font-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fixture.ttf"), fixture_ttf()).unwrap();
    dir
}

/// `text-font fixture.ttf <dir>/out --px 8`, with `glyphs` and `smooth`.
fn options(dir: &Path, glyphs: &str, smooth: bool) -> RunOptions {
    RunOptions {
        command: "shuyi".to_owned(),
        font: dir.join("fixture.ttf"),
        out_dir: dir.join("out"),
        px: 8,
        smooth,
        glyphs: glyphs.to_owned(),
    }
}

/// Where the committed references are: this module's folder.
fn references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/text_font")
}

#[test]
fn text_font_on_the_fixture_writes_the_committed_references() {
    let dir = folder("references");
    let said = run(&options(&dir, "", false)).unwrap();
    let out = dir.join("out");
    assert_eq!(
        said,
        format!(
            "text-font: 6 glyphs, lines of 8 px, a page of 256×7 px → {}",
            out.display()
        )
    );
    for file in ["fixture.ron", "fixture_0.png"] {
        let made = fs::read(out.join(file)).unwrap();
        let committed = references().join(file);
        if std::env::var_os("SHUYI_BLESS").is_some() {
            fs::write(&committed, &made).unwrap();
        }
        assert!(
            fs::read(&committed).is_ok_and(|kept| kept == made),
            "{} isn't what text-font writes: rewrite it with `SHUYI_BLESS=1 cargo test -p \
             shuyi-cli --lib text_font`",
            committed.display()
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_ron_loads_as_a_proportional_font_beside_its_page() {
    let dir = folder("loads");
    run(&options(&dir, "Ж", false)).unwrap();
    let out = dir.join("out");
    let files: BTreeMap<String, Vec<u8>> = ["fixture.ron", "fixture_0.png"]
        .into_iter()
        .map(|file| (format!("fonts/{file}"), fs::read(out.join(file)).unwrap()))
        .collect();
    let bundle = Bundle::new(vec![Layer::owned("base".to_owned(), files).unwrap()]);
    let font = Formats::standard()
        .load::<ProportionalFont>(&bundle, "fonts/fixture")
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((font.line_height, font.baseline), (8, 7));
    assert_eq!(font.pages, ["fixture_0.png"]);
    assert_eq!(font.glyphs.keys().collect::<String>(), " ,?ABWЖ");
    let comma = font.glyphs[&','];
    assert_eq!((comma.offset, comma.advance), ((1, 5), 4));
    assert_eq!((comma.rect.w, comma.rect.h), (2, 3));
    assert_eq!(font.glyphs[&'Ж'].advance, 8);
    assert!(font.kerning.is_empty());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_glyph_on_the_page_is_the_squares_it_was_drawn_with() {
    let dir = folder("pixels");
    run(&options(&dir, "", false)).unwrap();
    let out = dir.join("out");
    let ron = fs::read_to_string(out.join("fixture.ron")).unwrap();
    let font: ProportionalFont = parse_ron("fixture.ron", &ron).unwrap();
    let (w, h, rgba) = decode_png(&fs::read(out.join("fixture_0.png")).unwrap()).unwrap();
    assert_eq!((w, h), (256, 7));
    let pixel = |x: u32, y: u32| {
        let at = usize::try_from((y * w + x) * 4).unwrap();
        [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
    };
    // White everywhere, opaque only where a square is.
    assert!(rgba.chunks(4).all(|p| p[..3] == [255, 255, 255]));
    assert!(rgba.chunks(4).all(|p| p[3] == 0 || p[3] == 255));
    for &(c, advance, rows) in GLYPHS.iter().filter(|g| g.0 != 'Ж') {
        let glyph = font.glyphs[&c];
        let (left, top, squares) = trimmed(rows);
        let offset = (i16::try_from(left).unwrap(), i16::try_from(top).unwrap());
        assert_eq!(glyph.offset, offset, "{c}");
        assert_eq!(glyph.advance, u16::try_from(advance).unwrap(), "{c}");
        let r = glyph.rect;
        let drawn: Vec<String> = (0..r.h)
            .map(|y| {
                (0..r.w)
                    .map(|x| {
                        if pixel(r.x + x, r.y + y)[3] == 255 {
                            '#'
                        } else {
                            '.'
                        }
                    })
                    .collect()
            })
            .collect();
        assert_eq!(drawn, squares, "{c}");
    }
    // In code-point order, one pixel apart, on the first row.
    let xs: Vec<u32> = ",?ABW".chars().map(|c| font.glyphs[&c].rect.x).collect();
    assert_eq!(xs, [0, 3, 9, 15, 21]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn smooth_keeps_the_coverage_and_says_so() {
    let dir = folder("smooth");
    let mut options = options(&dir, "", true);
    options.px = 4;
    run(&options).unwrap();
    let out = dir.join("out");
    let ron = fs::read_to_string(out.join("fixture.ron")).unwrap();
    assert!(ron.starts_with(
        "// Generated by `shuyi text-font --px 4 --smooth` from fixture.ttf. Do not edit.\n"
    ));
    let (_, _, rgba) = decode_png(&fs::read(out.join("fixture_0.png")).unwrap()).unwrap();
    assert!(rgba.chunks(4).any(|p| p[3] > 0 && p[3] < 255));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_font_lacking_a_character_of_glyphs_is_refused() {
    let dir = folder("lacks");
    let ttf = dir.join("fixture.ttf");
    assert_eq!(
        run(&options(&dir, "AЖzq", false)),
        Err(format!(
            "{}: the font lacks 2 character(s) of --glyphs: 'q' (U+0071), 'z' (U+007A)",
            ttf.display()
        ))
    );
    assert!(!dir.join("out").exists());
    let mut woff = options(&dir, "", false);
    woff.font = dir.join("fixture.woff");
    assert_eq!(
        run(&woff),
        Err(format!(
            "{}: text-font reads .ttf and .otf fonts, not this one",
            woff.font.display()
        ))
    );
    let mut missing = options(&dir, "", false);
    missing.font = dir.join("missing.otf");
    assert!(run(&missing).unwrap_err().starts_with("reading "));
    fs::write(dir.join("fake.ttf"), "not a font").unwrap();
    let mut fake = options(&dir, "", false);
    fake.font = dir.join("fake.ttf");
    assert!(
        run(&fake)
            .unwrap_err()
            .ends_with(": not a TrueType or OpenType font")
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// `n` glyphs from `'a'` on, each `w × h` pixels.
fn rasters(n: u32, w: u32, h: u32) -> BTreeMap<char, Raster> {
    (0..n)
        .map(|i| {
            let c = char::from_u32(u32::from('a') + i).unwrap();
            let len = usize::try_from(w * h).unwrap();
            (
                c,
                Raster {
                    w,
                    h,
                    advance: w,
                    alpha: vec![255; len],
                    ..Raster::default()
                },
            )
        })
        .collect()
}

#[test]
fn a_row_starts_when_the_next_glyph_doesnt_fit() {
    // 50 + 1 + 50 + … : five fit in 256 (254 wide), the sixth starts a row
    // one pixel below the tallest of the first.
    let mut glyphs = rasters(6, 50, 4);
    glyphs.get_mut(&'b').unwrap().h = 9;
    let (rects, w, h) = layout(&glyphs).unwrap();
    assert_eq!((w, h), (PAGE_WIDTH, 10 + 4));
    let at: Vec<(u32, u32)> = rects.values().map(|r| (r.x, r.y)).collect();
    assert_eq!(at, [(0, 0), (51, 0), (102, 0), (153, 0), (204, 0), (0, 10)]);
    // A glyph wider than 256 widens the page to itself.
    let (_, w, h) = layout(&rasters(2, 300, 4)).unwrap();
    assert_eq!((w, h), (300, 9));
    // No glyph with pixels: a page of one row.
    let (rects, w, h) = layout(&rasters(1, 0, 0)).unwrap();
    assert_eq!((w, h), (PAGE_WIDTH, 1));
    assert_eq!(rects[&'a'], NO_RECT);
}

#[test]
fn a_page_taller_than_max_side_is_refused() {
    // 41 rows of a 256-wide glyph 100 high: 41 × 101 − 1 = 4,140 pixels.
    let error = layout(&rasters(41, 256, 100)).unwrap_err();
    assert_eq!(
        error,
        "its glyphs need a page of 256×4140 pixels, and no side may be over 4096: draw it smaller \
         (--px) or keep fewer glyphs"
    );
    // 40 rows fit: 4,039.
    assert_eq!(layout(&rasters(40, 256, 100)).unwrap().2, 4039);
}
