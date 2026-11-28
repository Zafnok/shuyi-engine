//! The profiles screen and the pointer (ticket 2409): the painter's hit
//! areas, hover and a click on the rows, and a box open over them that
//! takes the pointer alone.

use super::*;
use crate::frame::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::toy::{Toy, ToyCtx, ctx};

type ProfilesScreen = super::ProfilesScreen<Toy>;
type FrameInput = crate::screen::FrameInput<crate::toy::Action>;

const PC: ConsoleSpec = ConsoleSpec::text(100, 32);

/// The toy's context with `Player 1` (in use) and seven more: the most.
fn full() -> ToyCtx {
    let mut c = ctx();
    for name in ["Mei", "Odo", "Ana", "Bo", "Cy", "Di", "Ed"] {
        c.add_profile(name).unwrap_or_else(|e| panic!("{e}"));
    }
    c
}

/// `s` painted on [`PC`].
fn painted(s: &ProfilesScreen, c: &ToyCtx) -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf
}

/// The hit at the centre of the cell `(x, y)`.
fn hit_at(buf: &GlyphBuffer, x: i32, y: i32) -> Option<Hit> {
    let (cw, ch) = PC.cell_px();
    buf.hit_at(x * cw + cw / 2, y * ch + ch / 2)
}

/// A frame of the pointer at the centre of the cell `(x, y)` of `buf`:
/// moved there, or (`click`) clicked there.
fn pointer_at(buf: &GlyphBuffer, (x, y): (i32, i32), click: bool) -> FrameInput {
    let (cw, ch) = PC.cell_px();
    let mut p = PointerInput::at(x * cw + cw / 2, y * ch + ch / 2);
    p.over = hit_at(buf, x, y);
    if click {
        p.released = true;
        p.clicked = p.over;
    } else {
        p.moved = true;
    }
    FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(p))
}

#[test]
fn each_row_and_each_item_of_the_open_menu_is_a_hit_area() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    // The panel from column 30, 40 wide: the rows from row 7, the row
    // that adds one after a blank row.
    let buf = painted(&s, &c);
    let row = |buf: &GlyphBuffer, x, y| hit_at(buf, x, y).map(|h| (h.widget, h.item()));
    assert_eq!(row(&buf, 31, 7), Some((ROWS_WIDGET, Some(0))));
    assert_eq!(row(&buf, 68, 8), Some((ROWS_WIDGET, Some(1))));
    assert_eq!(row(&buf, 50, 15), None, "the blank row");
    assert_eq!(row(&buf, 50, 16), Some((ROWS_WIDGET, Some(8))), "Add");
    assert_eq!(row(&buf, 30, 7), None, "the border");
    // Mei's actions: Switch, Rename and Delete, in a box from row 12.
    s.update(&mut c, &pointer_at(&buf, (50, 8), true));
    let buf = painted(&s, &c);
    assert_eq!(row(&buf, 50, 13), Some((ACTIONS_WIDGET, None)), "the box");
    assert_eq!(row(&buf, 50, 14), Some((ACTIONS_WIDGET, Some(0))));
    assert_eq!(row(&buf, 50, 16), Some((ACTIONS_WIDGET, Some(2))));
}

#[test]
fn hover_focuses_a_row_and_a_click_confirms_it() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    let buf = painted(&s, &c);
    c.audio.take();
    s.update(&mut c, &pointer_at(&buf, (40, 9), false));
    assert_eq!(s.focused(&c), RowKind::Profile(id_of(&c, "Odo")));
    s.update(&mut c, &pointer_at(&buf, (40, 9), false));
    let sounds: Vec<_> = c
        .audio
        .take()
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect();
    assert_eq!(sounds, ["ui_move"], "once");
    // The keys move it on, and the still pointer leaves it there.
    let down = FrameInput::new(vec![crate::toy::Action::CursorDown], 0.0, vec![]);
    s.update(&mut c, &down);
    let moved = pointer_at(&buf, (40, 9), false).pointer().copied();
    let still = moved.map(|p| PointerInput { moved: false, ..p });
    s.update(
        &mut c,
        &FrameInput::new(vec![], 0.0, vec![]).with_pointer(still),
    );
    assert_eq!(s.focused(&c), RowKind::Profile(id_of(&c, "Ana")));
    // A click on Add, with the most profiles: refused, as Confirm is.
    s.update(&mut c, &pointer_at(&buf, (40, 16), true));
    assert_eq!(s.message(), Some(TOO_MANY_MESSAGE));
}

#[test]
fn with_a_box_open_a_click_outside_it_or_on_a_row_under_it_does_nothing() {
    let mut c = full();
    let mut s = ProfilesScreen::new(&c);
    let buf = painted(&s, &c);
    s.update(&mut c, &pointer_at(&buf, (50, 8), true));
    let open = s.view(&c);
    assert!(open.actions.is_some());
    let buf = painted(&s, &c);
    // Outside every box, then Di's row (row 13) under the box, then the
    // row that adds one, under it too.
    for at in [(1, 1), (32, 13), (50, 13), (32, 16)] {
        s.update(&mut c, &pointer_at(&buf, at, false));
        s.update(&mut c, &pointer_at(&buf, at, true));
        assert_eq!(s.view(&c), open, "{at:?}");
    }
    // A click on Delete opens the question; one on Yes deletes Mei.
    s.update(&mut c, &pointer_at(&buf, (50, 16), true));
    let buf = painted(&s, &c);
    let yes = (0..100)
        .find(|&x| {
            hit_at(&buf, x, 16).is_some_and(|h| h.widget == DELETE_WIDGET && h.item() == Some(0))
        })
        .unwrap_or_else(|| panic!("no Yes"));
    s.update(&mut c, &pointer_at(&buf, (yes, 16), true));
    assert!(c.profiles().all().iter().all(|p| p.name != "Mei"));
}

fn id_of(c: &ToyCtx, name: &str) -> ProfileId {
    let profile = c.profiles().all().iter().find(|p| p.name == name);
    profile.map_or_else(|| panic!("no {name}"), |p| p.id)
}
