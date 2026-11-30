//! The nine-slice rule (ticket 3249), read from the sprites it makes.

use proptest::prelude::*;
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};

use super::*;

/// A 12×9 picture at (4, 2) of a bigger image, cut 3, 2, 4, 1.
fn slice() -> NineSlice {
    let table = ImageTable::new([("frame.png", ImageInfo::new(32, 32))].into());
    let picture = Picture {
        image: table.id("frame.png").unwrap(),
        rect: ImageRect {
            x: 4,
            y: 2,
            w: 12,
            h: 9,
        },
    };
    let borders = Borders {
        left: 3,
        top: 2,
        right: 4,
        bottom: 1,
    };
    NineSlice::new(picture, borders)
}

const ALL: PxRect = Rect::new(-1000, -1000, 4000, 4000);

fn parts(slice: &NineSlice, dest: PxRect) -> Vec<Sprite> {
    nine_slice_sprites(slice, dest, ALL, Layer::Under)
}

/// `(src, dest, clip)` of each sprite.
fn shape(sprites: &[Sprite]) -> Vec<(PxRect, PxRect, PxRect)> {
    sprites.iter().map(|s| (s.src, s.dest, s.clip)).collect()
}

#[test]
fn a_wide_slice_has_four_corners_four_edges_and_a_middle() {
    let r = Rect::new;
    let got = shape(&parts(&slice(), r(10, 20, 30, 12)));
    assert_eq!(
        got,
        [
            // Row by row: the top-left corner, the top edge, the top-right
            // corner, from the picture's corners (it starts at 4, 2)...
            (r(4, 2, 3, 2), r(10, 20, 3, 2), r(10, 20, 3, 2)),
            (r(7, 2, 5, 2), r(13, 20, 23, 2), r(13, 20, 23, 2)),
            (r(12, 2, 4, 2), r(36, 20, 4, 2), r(36, 20, 4, 2)),
            // ...the left edge, the middle, the right edge...
            (r(4, 4, 3, 6), r(10, 22, 3, 9), r(10, 22, 3, 9)),
            (r(7, 4, 5, 6), r(13, 22, 23, 9), r(13, 22, 23, 9)),
            (r(12, 4, 4, 6), r(36, 22, 4, 9), r(36, 22, 4, 9)),
            // ...and the bottom row, all stretched.
            (r(4, 10, 3, 1), r(10, 31, 3, 1), r(10, 31, 3, 1)),
            (r(7, 10, 5, 1), r(13, 31, 23, 1), r(13, 31, 23, 1)),
            (r(12, 10, 4, 1), r(36, 31, 4, 1), r(36, 31, 4, 1)),
        ]
    );
}

#[test]
fn zoom_scales_every_part() {
    let got = parts(&slice().with_zoom(2), Rect::new(0, 0, 60, 30));
    assert_eq!(got[0].dest, Rect::new(0, 0, 6, 4));
    assert_eq!(got[8].dest, Rect::new(52, 28, 8, 2));
    assert_eq!(got[4].dest, Rect::new(6, 4, 46, 24));
}

#[test]
fn a_narrow_slice_cuts_its_corners_on_their_inner_side() {
    // 5 wide: corners of 3 and 4 don't fit; the left keeps
    // min(3, max(5 - 4, 3)) = 3, the right 2. 2 tall: the top keeps
    // min(2, max(2 - 1, 1)) = 1, the bottom 1.
    let got = parts(&slice(), Rect::new(0, 0, 5, 2));
    assert_eq!(got.len(), 4, "corners only: {got:?}");
    let r = Rect::new;
    assert_eq!((got[0].dest, got[0].clip), (r(0, 0, 3, 2), r(0, 0, 3, 1)));
    assert_eq!((got[1].dest, got[1].clip), (r(1, 0, 4, 2), r(3, 0, 2, 1)));
    assert_eq!((got[2].dest, got[2].clip), (r(0, 1, 3, 1), r(0, 1, 3, 1)));
    assert_eq!((got[3].dest, got[3].clip), (r(1, 1, 4, 1), r(3, 1, 2, 1)));
}

#[test]
fn tiled_edges_repeat_from_the_corner_and_cut_the_last() {
    let got = parts(
        &slice()
            .with_edges(EdgeFill::Tile)
            .with_center(CenterFill::Empty),
        Rect::new(0, 0, 19, 10),
    );
    let r = Rect::new;
    // The top edge runs 3..15: tiles of 5 at 3 and 8, the third cut to 2.
    let top: Vec<_> = got.iter().filter(|s| s.src == r(7, 2, 5, 2)).collect();
    let top: Vec<_> = top.iter().map(|s| (s.dest, s.clip)).collect();
    assert_eq!(
        top,
        [
            (r(3, 0, 5, 2), r(3, 0, 5, 2)),
            (r(8, 0, 5, 2), r(8, 0, 5, 2)),
            (r(13, 0, 5, 2), r(13, 0, 2, 2)),
        ]
    );
    // The left edge runs 2..9: tiles of 6, the second cut to 1.
    let left: Vec<_> = got.iter().filter(|s| s.src == r(4, 4, 3, 6)).collect();
    assert_eq!(left.len(), 2);
    assert_eq!(left[1].clip, r(0, 8, 3, 1));
    // No middle.
    assert!(got.iter().all(|s| s.src != r(7, 4, 5, 6)));
}

#[test]
fn tiles_are_their_part_times_the_zoom_and_keep_to_their_grid() {
    let tiled = slice()
        .with_zoom(2)
        .with_edges(EdgeFill::Tile)
        .with_center(CenterFill::Tile);
    // Seen from (100, 100) on: the tiles before it are skipped, the rest
    // laid from the middle's corner (6, 4) in steps of 10 by 12.
    let within = Rect::new(100, 100, 30, 30);
    let got = nine_slice_sprites(&tiled, Rect::new(0, 0, 400, 400), within, Layer::Under);
    let middle: Vec<_> = got
        .iter()
        .filter(|s| s.src == Rect::new(7, 4, 5, 6))
        .collect();
    assert_ne!(middle.len(), 0);
    for s in &middle {
        assert_eq!((s.dest.w, s.dest.h), (10, 12));
        assert_eq!(((s.dest.x - 6) % 10, (s.dest.y - 4) % 12), (0, 0), "{s:?}");
    }
    let first = middle.iter().map(|s| (s.dest.y, s.dest.x)).min().unwrap();
    assert_eq!(first, (100, 96));
    assert!(middle.iter().any(|s| s.clip.contains(100, 100)));
}

#[test]
fn a_tiled_middle_makes_only_the_tiles_within_shows() {
    let tiled = slice().with_center(CenterFill::Tile);
    let within = Rect::new(100, 100, 7, 5);
    let got = nine_slice_sprites(
        &tiled,
        Rect::new(0, 0, 100_000, 100_000),
        within,
        Layer::Over,
    );
    assert_ne!(got.len(), 0);
    assert!(got.len() <= 6, "{} sprites", got.len());
    for s in &got {
        assert!(within.intersect(&s.clip) == Some(s.clip), "{s:?}");
        assert_eq!(s.layer, Layer::Over);
    }
}

#[test]
fn nothing_for_an_empty_dest_or_within() {
    assert_eq!(parts(&slice(), Rect::new(0, 0, 0, 10)).len(), 0);
    let none = nine_slice_sprites(
        &slice(),
        Rect::new(0, 0, 10, 10),
        Rect::new(0, 0, 0, 0),
        Layer::Under,
    );
    assert_eq!(none.len(), 0);
    // Wholly outside `within`: nothing either.
    let far = nine_slice_sprites(
        &slice(),
        Rect::new(0, 0, 10, 10),
        Rect::new(50, 50, 9, 9),
        Layer::Under,
    );
    assert_eq!(far.len(), 0);
}

#[test]
fn borders_that_meet_leave_out_the_empty_parts() {
    // Borders of 6 + 6 across a 12-wide picture: no middle column.
    let wide = NineSlice::new(
        slice().picture,
        Borders {
            left: 6,
            top: 2,
            right: 6,
            bottom: 1,
        },
    );
    let got = parts(&wide, Rect::new(0, 0, 40, 40));
    // Four corners and the left and right edges; no top, bottom or middle.
    assert_eq!(got.len(), 6, "{got:?}");
}

#[test]
fn the_buffer_adds_them_cut_to_itself() {
    let mut buf = GlyphBuffer::new(
        4,
        2,
        crate::frame::Cell::new(
            ' ',
            crate::frame::Rgb::new(0, 0, 0),
            crate::frame::Rgb::new(0, 0, 0),
        ),
    );
    buf.nine_slice(&slice(), Rect::new(-5, -5, 100, 100), Layer::Under);
    let bounds = buf.pixel_bounds();
    let sprites = buf.sprites();
    assert_ne!(sprites.len(), 0);
    assert!(
        sprites
            .iter()
            .all(|s| bounds.intersect(&s.clip) == Some(s.clip))
    );
}

proptest! {
    /// However big the rectangle, the clips cover it exactly once with a
    /// stretched middle: no gap and no overlap.
    #[test]
    fn the_parts_tile_the_rectangle(w in 1i32..80, h in 1i32..60, zoom in 0u8..4, tile in any::<bool>()) {
        let mut s = slice().with_zoom(zoom);
        if tile {
            s = s.with_edges(EdgeFill::Tile).with_center(CenterFill::Tile);
        }
        let dest = Rect::new(3, -2, w, h);
        let got = parts(&s, dest);
        let area: i64 = got.iter().map(|s| i64::from(s.clip.w) * i64::from(s.clip.h)).sum();
        prop_assert_eq!(area, i64::from(w) * i64::from(h));
        for (i, a) in got.iter().enumerate() {
            prop_assert!(dest.intersect(&a.clip) == Some(a.clip));
            prop_assert!(a.dest.intersect(&a.clip) == Some(a.clip));
            for b in &got[i + 1..] {
                prop_assert!(a.clip.intersect(&b.clip).is_none(), "{:?} and {:?}", a, b);
            }
        }
    }
}

/// A 100×100 picture with 34-pixel borders, at 1.5x (ticket 3280).
fn wide_borders() -> NineSlice {
    let table = ImageTable::new([("big.png", ImageInfo::new(100, 100))].into());
    let picture = Picture {
        image: table.id("big.png").unwrap(),
        rect: ImageRect {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
        },
    };
    NineSlice::new(picture, Borders::uniform(34)).with_half_step(true)
}

/// Every sprite of `parts` at window `scale`, in screen pixels.
fn on_screen(parts: &[Sprite], scale: u32) -> Vec<Sprite> {
    parts.iter().flat_map(|p| p.on_screen(scale)).collect()
}

/// Whether `got`'s clips cover `whole` exactly once.
fn tiles(got: &[Sprite], whole: PxRect) -> Result<(), String> {
    let area: i64 = got
        .iter()
        .map(|s| i64::from(s.clip.w) * i64::from(s.clip.h))
        .sum();
    if area != i64::from(whole.w) * i64::from(whole.h) {
        return Err(format!("{area} pixels over {whole:?}: {got:?}"));
    }
    for (i, a) in got.iter().enumerate() {
        if whole.intersect(&a.clip) != Some(a.clip) || a.dest.intersect(&a.clip) != Some(a.clip) {
            return Err(format!("{a:?} past {whole:?} or its dest"));
        }
        if let Some(b) = got[i + 1..]
            .iter()
            .find(|b| a.clip.intersect(&b.clip).is_some())
        {
            return Err(format!("{a:?} and {b:?} overlap"));
        }
    }
    Ok(())
}

#[test]
fn a_half_step_slice_is_one_sprite_a_part_each_with_its_band() {
    let dest = Rect::new(10, 20, 200, 160);
    let got = parts(&wide_borders(), dest);
    assert_eq!(got.len(), 9);
    for s in &got {
        let band = s.band.unwrap();
        assert_eq!((band.frame, band.zoom), (dest, 1));
        assert_eq!(band.borders, Borders::uniform(34));
    }
    // The top-left corner covers up to 1.5 times its picture (51 console
    // pixels); the top edge lies between the corners at their smallest.
    assert_eq!(got[0].clip, Rect::new(10, 20, 51, 51));
    assert_eq!(got[1].clip, Rect::new(10 + 34, 20, 200 - 68, 51));
    // At scale 1, each picture pixel is one console pixel: as a zoom of 1.
    let whole = on_screen(&got, 1);
    let plain = parts(&wide_borders().with_half_step(false), dest);
    assert_eq!(shape(&whole), shape(&plain));
}

#[test]
fn a_one_and_a_half_frames_border_is_whole_screen_pixels_at_every_scale() {
    let dest = Rect::new(0, 0, 200, 160);
    let got = parts(&wide_borders(), dest);
    for (scale, border) in [(1, 34), (2, 102), (3, 136), (4, 204)] {
        let screen = on_screen(&got, scale);
        let corner = screen[0];
        assert_eq!(
            corner.clip,
            Rect::new(0, 0, border, border),
            "scale {scale}"
        );
        assert_eq!(corner.dest, corner.clip);
        // The far corner meets the frame's far edge exactly.
        let far = screen.last().unwrap();
        let s = i32::try_from(scale).unwrap();
        assert_eq!(far.clip.x + far.clip.w, 200 * s);
        assert_eq!(far.clip.y + far.clip.h, 160 * s);
        tiles(&screen, Rect::new(0, 0, 200 * s, 160 * s)).unwrap();
    }
}

#[test]
fn a_one_cell_panel_cuts_its_half_step_corners_on_their_inner_side() {
    // One 8 × 16 cell, far narrower than two 34-pixel corners.
    let dest = Rect::new(8, 16, 8, 16);
    let got = parts(&wide_borders(), dest);
    for scale in 1..=4_u32 {
        let s = i32::try_from(scale).unwrap();
        let n = i32::try_from(half_step_zoom(1, scale)).unwrap();
        let screen = on_screen(&got, scale);
        // Four corners, nothing between them.
        assert_eq!(screen.len(), 4, "scale {scale}: {screen:?}");
        tiles(&screen, Rect::new(8 * s, 16 * s, 8 * s, 16 * s)).unwrap();
        // Each whole-size, anchored at its own outer corner.
        let (left, right) = (8 * s, 16 * s);
        let (top, bottom) = (16 * s, 32 * s);
        assert_eq!(screen[0].dest, Rect::new(left, top, 34 * n, 34 * n));
        assert_eq!(screen[0].clip, Rect::new(left, top, 4 * s, 8 * s));
        assert_eq!(screen[3].dest.x + screen[3].dest.w, right);
        assert_eq!(screen[3].dest.y + screen[3].dest.h, bottom);
        assert_eq!(
            screen[3].clip,
            Rect::new(left + 4 * s, top + 8 * s, 4 * s, 8 * s)
        );
    }
}

#[test]
fn a_half_step_sprite_cut_by_a_hole_draws_only_what_its_clip_keeps() {
    let dest = Rect::new(0, 0, 200, 160);
    let mut top = parts(&wide_borders(), dest)[1];
    // Something over the top edge's left half.
    top.clip = Rect::new(100, 0, 66, 51);
    for scale in 1..=4_u32 {
        let s = i32::try_from(scale).unwrap();
        for part in top.on_screen(scale) {
            assert!(part.band.is_none());
            assert!(part.clip.x >= 100 * s, "scale {scale}: {part:?}");
        }
    }
}

proptest! {
    /// However big the rectangle and the window's scale, a half-step
    /// slice's parts cover it exactly once with a stretched middle: no
    /// gap and no overlap, the frame meeting its outer edge.
    #[test]
    fn the_half_step_parts_tile_the_rectangle_at_every_scale(
        w in 1i32..240,
        h in 1i32..200,
        scale in 1u32..6,
        tile in any::<bool>(),
    ) {
        let mut sl = wide_borders();
        if tile {
            sl = sl.with_edges(EdgeFill::Tile).with_center(CenterFill::Tile);
        }
        let dest = Rect::new(3, -2, w, h);
        let screen = on_screen(&parts(&sl, dest), scale);
        let s = i32::try_from(scale).unwrap();
        let whole = Rect::new(3 * s, -2 * s, w * s, h * s);
        prop_assert_eq!(tiles(&screen, whole), Ok(()));
    }
}

#[test]
fn a_half_step_at_zoom_2_covers_up_to_two_and_a_half_times_its_borders() {
    let dest = Rect::new(0, 0, 400, 400);
    let got = parts(&wide_borders().with_zoom(2), dest);
    // 34 picture pixels at 2.5x: 85 console pixels at most.
    assert_eq!(got[0].clip, Rect::new(0, 0, 85, 85));
    assert_eq!(got[0].band.unwrap().zoom, 2);
    // 5 screen pixels a picture pixel at scale 2: 170.
    assert_eq!(got[0].on_screen(2)[0].clip, Rect::new(0, 0, 170, 170));
}

#[test]
fn a_half_step_slices_tiled_edges_are_tiles_of_its_screen_zoom() {
    let dest = Rect::new(0, 0, 400, 300);
    let got = parts(&wide_borders().with_edges(EdgeFill::Tile), dest);
    let tiled: Vec<bool> = got.iter().map(|s| s.band.unwrap().tiled).collect();
    // The edges tile; the corners and the stretched middle don't.
    assert_eq!(
        tiled,
        [false, true, false, true, false, true, false, true, false]
    );
    // The top edge at scale 2: tiles 32 picture pixels wide, 34 tall, at 3
    // screen pixels a picture pixel, from the corner's inner side.
    let top = got[1].on_screen(2);
    assert!(top.len() > 1);
    assert_eq!(top[0].dest, Rect::new(102, 0, 96, 102));
    assert_eq!(top[1].dest, Rect::new(198, 0, 96, 102));
}

#[test]
fn a_blit_moves_a_half_step_slices_frame_with_its_sprites() {
    let blank = crate::frame::Cell::new(
        ' ',
        crate::frame::Rgb::new(0, 0, 0),
        crate::frame::Rgb::new(0, 0, 0),
    );
    let mut small = GlyphBuffer::new(4, 2, blank);
    small.nine_slice(&wide_borders(), small.pixel_bounds(), Layer::Under);
    let mut big = GlyphBuffer::new(10, 6, blank);
    big.blit(&small, 2, 1);
    let sprites = big.sprites();
    assert_ne!(sprites.len(), 0);
    for s in sprites {
        // Two cells right and one down: 16 and 16 console pixels.
        assert_eq!(s.band.unwrap().frame, Rect::new(16, 16, 32, 32));
    }
}

#[test]
fn a_half_step_corner_of_an_odd_border_covers_its_half_pixel() {
    // A 3-pixel left border at 1.5x is 4.5 console pixels at scale 2: the
    // sprite covers 5, and the screen draws all 9 of its screen pixels.
    let got = parts(&slice().with_half_step(true), Rect::new(0, 0, 60, 40));
    assert_eq!(got[0].clip.w, 5);
    assert_eq!(got[0].on_screen(2)[0].clip.w, 9);
}

#[test]
fn a_half_step_slice_with_an_empty_or_tiled_middle_keeps_its_corners() {
    let dest = Rect::new(0, 0, 400, 300);
    let empty = parts(&wide_borders().with_center(CenterFill::Empty), dest);
    // Four corners and four edges, no middle.
    assert_eq!(empty.len(), 8);
    let tiled = parts(&wide_borders().with_center(CenterFill::Tile), dest);
    let flags: Vec<bool> = tiled.iter().map(|s| s.band.unwrap().tiled).collect();
    assert_eq!(
        flags,
        [false, false, false, false, true, false, false, false, false]
    );
}

#[test]
fn a_half_step_sprites_clip_is_cut_to_within_and_on_screen_drops_its_base() {
    let dest = Rect::new(0, 0, 200, 160);
    let within = Rect::new(0, 0, 20, 20);
    let got = nine_slice_sprites(&wide_borders(), dest, within, Layer::Under);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].clip, within);
    let based = Sprite {
        base: Some(Rect::new(0, 0, 8, 8)),
        ..got[0]
    };
    for part in based.on_screen(2) {
        assert_eq!(part.base, None);
        assert_eq!(part.clip, Rect::new(0, 0, 40, 40));
    }
}
