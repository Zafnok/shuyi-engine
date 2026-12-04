//! Draw order inside a layer (ticket 3282, ADR-0196): sort keys, the foot,
//! the order items are kept in, and the hit on top.

use proptest::prelude::*;
use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::gizmo::GizmoRole;
use crate::frame::raster::{Image, Painter};

const FG: Rgb = Rgb::new(200, 200, 200);
const BG: Rgb = Rgb::new(0, 0, 0);
const BLANK: Cell = Cell::new(' ', FG, BG);
const SRC: PxRect = Rect::new(0, 0, 16, 16);

fn buf(w: u16, h: u16) -> GlyphBuffer {
    GlyphBuffer::new(w, h, BLANK)
}

fn image() -> ImageId {
    let table = ImageTable::new([("a.png", ImageInfo::new(16, 16))].into());
    table.id("a.png").unwrap()
}

/// An overlay of colour `n` at `x`, drawn at `sort` in `layer`.
fn rect(n: u8, layer: Layer, sort: SortKey) -> Overlay {
    Overlay::new(Rect::new(i32::from(n), 0, 4, 4), Rgb::new(n, 0, 0), layer).with_sort(sort)
}

/// The red of each overlay's colour, in the order kept, for `layer`.
fn order(b: &GlyphBuffer, layer: Layer) -> Vec<u8> {
    let red = |item: &Item| match item {
        Item::Rect(o) if o.layer == layer => Some(o.color.r),
        _ => None,
    };
    b.items().iter().filter_map(red).collect()
}

#[test]
fn a_key_orders_by_z_then_y_then_order() {
    let k = |z, y, order| SortKey { z, y, order };
    let sorted = [
        k(-1, 500, 9),
        k(0, -3, 0),
        k(0, 0, -1),
        SortKey::DEFAULT,
        k(0, 0, 1),
        k(0, 1, -5),
        k(0, 40, 0),
        k(1, -100, -100),
    ];
    for pair in sorted.windows(2) {
        assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
    }
    assert_eq!(SortKey::DEFAULT, SortKey::default());
    assert!(SortKey::DEFAULT.is_default());
    assert!(!k(0, 0, 1).is_default() && !k(0, 1, 0).is_default() && !k(1, 0, 0).is_default());
    assert_eq!(SortKey::band(2).with_y(7).with_order(3), k(2, 7, 3));
}

#[test]
fn the_foot_is_the_bottom_row_of_the_base_else_of_dest() {
    let dest = Rect::new(16, 8, 16, 24);
    let mut sprite = Sprite::new(image(), SRC, dest, Layer::Under);
    assert_eq!(sprite.foot(), 31);
    sprite.base = Some(Rect::new(16, 16, 16, 12));
    assert_eq!(sprite.foot(), 27);
    let keyed = sprite
        .with_sort(SortKey::band(3).with_order(2))
        .sorted_by_foot();
    assert_eq!(
        keyed.sort,
        SortKey {
            z: 3,
            y: 27,
            order: 2
        }
    );
    // Far off the buffer it saturates rather than wrap.
    let far = Sprite::new(image(), SRC, Rect::new(0, i32::MAX - 2, 4, 8), Layer::Under);
    assert_eq!(far.foot(), i32::MAX - 1);
}

#[test]
fn new_items_keep_the_default_key() {
    let sprite = Sprite::new(image(), SRC, SRC, Layer::Over);
    let overlay = Overlay::new(SRC, FG, Layer::Over);
    assert_eq!(
        (sprite.sort, overlay.sort),
        (SortKey::DEFAULT, SortKey::DEFAULT)
    );
    assert_eq!(Item::Sprite(sprite).sort(), Some(SortKey::DEFAULT));
    let gizmo = GizmoItem::new("t", GizmoRole::Note, GizmoShape::Rect { rect: SRC }, FG);
    assert_eq!(Item::Gizmo(gizmo).sort(), None);
}

#[test]
fn items_of_equal_keys_keep_the_order_they_were_added_in() {
    let mut b = buf(10, 4);
    for n in [5, 3, 9, 1] {
        b.add_overlay(rect(n, Layer::Under, SortKey::DEFAULT));
    }
    assert_eq!(order(&b, Layer::Under), [5, 3, 9, 1]);
    let mut b = buf(10, 4);
    let key = SortKey::band(1).with_y(4);
    for n in [5, 3, 9, 1] {
        b.add_overlay(rect(n, Layer::Under, key));
    }
    assert_eq!(order(&b, Layer::Under), [5, 3, 9, 1]);
}

#[test]
fn a_layer_is_sorted_by_key_and_the_other_is_left_alone() {
    let mut b = buf(10, 4);
    let at = |y| SortKey::DEFAULT.with_y(y);
    b.add_overlay(rect(1, Layer::Under, at(30)));
    b.add_overlay(rect(2, Layer::Over, at(50)));
    b.add_overlay(rect(3, Layer::Under, at(10)));
    b.add_overlay(rect(4, Layer::Over, at(0)));
    b.add_overlay(rect(5, Layer::Under, at(20)));
    b.add_overlay(rect(6, Layer::Under, SortKey::band(-1).with_y(99)));
    assert_eq!(order(&b, Layer::Under), [6, 3, 5, 1]);
    assert_eq!(order(&b, Layer::Over), [4, 2]);
}

#[test]
fn gizmos_stay_over_every_item_of_over() {
    let mut b = buf(10, 4);
    let gizmo = GizmoItem::new("t", GizmoRole::Note, GizmoShape::Rect { rect: SRC }, FG);
    b.add_overlay(rect(1, Layer::Over, SortKey::DEFAULT));
    b.add_gizmo(gizmo);
    b.add_overlay(rect(2, Layer::Over, SortKey::band(9)));
    b.add_overlay(rect(3, Layer::Over, SortKey::DEFAULT));
    b.add_overlay(rect(4, Layer::Under, SortKey::band(9)));
    let over: Vec<_> = b
        .items()
        .iter()
        .filter(|i| i.layer() == Layer::Over)
        .collect();
    assert!(matches!(over.last(), Some(Item::Gizmo(_))), "{over:?}");
    assert_eq!(order(&b, Layer::Over), [1, 3, 2]);
    assert_eq!(order(&b, Layer::Under), [4]);
}

#[test]
fn blit_sorts_the_items_it_brings_among_those_there() {
    let mut b = buf(10, 4);
    let at = |y| SortKey::DEFAULT.with_y(y);
    b.add_overlay(rect(1, Layer::Under, at(10)));
    b.add_overlay(rect(2, Layer::Under, at(30)));
    let mut other = buf(2, 1);
    other.add_overlay(rect(3, Layer::Under, at(20)));
    other.add_overlay(rect(4, Layer::Under, at(5)));
    // Blitted where it cuts neither of `b`'s overlays.
    b.blit(&other, 6, 2);
    assert_eq!(order(&b, Layer::Under), [4, 1, 3, 2]);
}

#[test]
fn cutting_keeps_the_parts_in_their_items_place() {
    let mut b = buf(10, 4);
    let wide = Overlay::new(Rect::new(0, 0, 80, 16), Rgb::new(7, 0, 0), Layer::Under);
    b.add_overlay(wide.with_sort(SortKey::DEFAULT.with_y(50)));
    b.add_overlay(rect(1, Layer::Under, SortKey::DEFAULT.with_y(10)));
    b.add_overlay(rect(9, Layer::Under, SortKey::DEFAULT.with_y(90)));
    // A cell in the middle of the wide one: it splits in two, both kept
    // between the other two.
    b.fill_rect(Rect::new(4, 0, 1, 1), BLANK);
    assert_eq!(order(&b, Layer::Under), [1, 7, 7, 9]);
}

#[test]
fn the_hit_of_the_item_drawn_on_top_is_hit() {
    // A then B, overlapping; B's foot is higher on screen, so A is drawn
    // over B and A's hit wins where they overlap.
    let a = Sprite::new(image(), SRC, Rect::new(0, 8, 16, 16), Layer::Under).sorted_by_foot();
    let b = Sprite::new(image(), SRC, Rect::new(8, 0, 16, 16), Layer::Under).sorted_by_foot();
    let mut frame = buf(10, 4);
    let unit = WidgetKey(1);
    for (sprite, item) in [(a, 0), (b, 1)] {
        frame.add_sprite(sprite);
        frame.add_hit(Hit::new(sprite.dest, unit, item).drawn_as(sprite.layer, sprite.sort));
    }
    let drawn: Vec<_> = frame.sprites().iter().map(|s| s.dest).collect();
    assert_eq!(drawn, [b.dest, a.dest]);
    assert_eq!(frame.hit_at(10, 10).and_then(|h| h.item()), Some(0));
    // Where only one is, that one.
    assert_eq!(frame.hit_at(20, 2).and_then(|h| h.item()), Some(1));
    assert_eq!(frame.hit_at(2, 20).and_then(|h| h.item()), Some(0));
}

#[test]
fn of_hits_with_equal_keys_the_one_recorded_last_is_hit() {
    // As items with equal keys: the one added last is drawn on top.
    let mut frame = buf(10, 4);
    let area = Rect::new(0, 0, 16, 16);
    let key = SortKey::band(1).with_y(15);
    for n in 0..3 {
        frame.add_hit(Hit::new(area, WidgetKey(1), n).drawn_as(Layer::Under, key));
    }
    let items: Vec<_> = frame.hits().iter().map(|h| h.item).collect();
    assert_eq!(items, [0, 1, 2]);
    assert_eq!(frame.hit_at(4, 4).map(|h| h.item), Some(2));
}

#[test]
fn a_hit_of_no_item_stays_over_what_was_recorded_before_it() {
    let mut frame = buf(10, 4);
    let over_all = Rect::new(0, 0, 80, 64);
    let high = Hit::new(over_all, WidgetKey(1), 1).drawn_as(Layer::Over, SortKey::band(5));
    frame.add_hit(high);
    // A menu painted after the map: on top, whatever the map's keys.
    frame.hit(over_all, WidgetKey(2), 0);
    let low = Hit::new(over_all, WidgetKey(1), 2).drawn_as(Layer::Under, SortKey::band(9));
    frame.add_hit(low);
    let later_over = Hit::new(over_all, WidgetKey(1), 3).drawn_as(Layer::Over, SortKey::band(-9));
    frame.add_hit(later_over);
    // `low` and `later_over` were recorded after the menu: `Over` is drawn
    // after `Under` whatever the key, so `later_over` is on top.
    let items: Vec<_> = frame.hits().iter().map(|h| (h.widget.0, h.item)).collect();
    assert_eq!(items, [(1, 1), (2, 0), (1, 2), (1, 3)]);
    assert_eq!(frame.hit_at(1, 1).map(|h| h.item), Some(3));
}

/// One item of [`items_are_kept_as_a_stable_sort_of_what_was_added`]: its
/// layer, whether it is a gizmo, and its key.
fn item() -> impl Strategy<Value = (bool, bool, (i32, i32, i32))> {
    (
        any::<bool>(),
        prop::bool::weighted(0.15),
        (-2i32..3, -3i32..4, -2i32..3),
    )
}

proptest! {
    #[test]
    fn items_are_kept_as_a_stable_sort_of_what_was_added(
        adds in prop::collection::vec(item(), 0..40),
    ) {
        let mut b = buf(64, 4);
        // Each item's `x` is its place in `adds`, so it can be found again.
        let mut expected: [Vec<(bool, SortKey, i32)>; 2] = [vec![], vec![]];
        for (i, &(over, gizmo, (z, y, order))) in adds.iter().enumerate() {
            let x = i32::try_from(i).unwrap();
            let sort = SortKey { z, y, order };
            let layer = if over || gizmo { Layer::Over } else { Layer::Under };
            if gizmo {
                let shape = GizmoShape::Rect { rect: Rect::new(x, 0, 1, 1) };
                b.add_gizmo(GizmoItem::new("t", GizmoRole::Note, shape, FG));
            } else {
                b.add_overlay(Overlay::new(Rect::new(x, 0, 1, 1), FG, layer).with_sort(sort));
            }
            // A gizmo has no key: it ranks over every keyed item.
            let rank = if gizmo { SortKey::DEFAULT } else { sort };
            expected[usize::from(layer == Layer::Over)].push((gizmo, rank, x));
        }
        // What a stable sort of each layer by (gizmo, key) gives.
        for list in &mut expected {
            list.sort_by_key(|&(gizmo, sort, _)| (gizmo, sort));
        }
        prop_assert_eq!(b.items().len(), adds.len());
        for (layer, list) in [Layer::Under, Layer::Over].into_iter().zip(&expected) {
            let kept: Vec<i32> = b.items().iter()
                .filter(|item| item.layer() == layer)
                .map(|item| item.visible().x)
                .collect();
            let sorted: Vec<i32> = list.iter().map(|&(_, _, x)| x).collect();
            prop_assert_eq!(kept, sorted);
        }
    }

    #[test]
    fn the_raster_draws_items_added_in_any_order_as_if_added_sorted(
        keys in prop::collection::vec(0i32..6, 1..12),
    ) {
        // Overlapping squares, each its own colour, added in the order
        // given with keys, then added sorted by key with no keys: the
        // pictures are the same.
        let square = |i: usize| {
            let n = u8::try_from(i).unwrap();
            let x = i32::from(n) * 3;
            Overlay::new(Rect::new(x, x % 7, 8, 8), Rgb::new(40 + n * 17, n * 23, 200 - n * 9), Layer::Under)
        };
        let mut keyed = buf(6, 3);
        for (i, &y) in keys.iter().enumerate() {
            keyed.add_overlay(square(i).with_sort(SortKey::DEFAULT.with_y(y)));
        }
        let mut indices: Vec<usize> = (0..keys.len()).collect();
        indices.sort_by_key(|&i| keys[i]);
        let mut plain = buf(6, 3);
        for i in indices {
            plain.add_overlay(square(i));
        }
        let painter = Painter::new(
            crate::frame::raster::card::build().atlas,
            Image::filled(1, 1, [0, 0, 0, 0]),
            alloc::collections::BTreeMap::new(),
            BG,
        );
        prop_assert_eq!(painter.render(&keyed, 1), painter.render(&plain, 1));
    }
}
