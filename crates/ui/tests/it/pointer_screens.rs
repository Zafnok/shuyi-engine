//! The pointer on the engine's other screens in the toy, through the
//! Harness (ticket 2409): the options rows, the question asked on leaving
//! them and the layout picker, each clicked against the keys that do the
//! same.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::{Hit, WidgetKey, grid_item};
use shuyi_ui::screens::options::{OptionsScreen, VOLUME_STEP};
use shuyi_ui::settings::SETTINGS_KEY;
use shuyi_ui::storage::Storage;
use shuyi_ui::toy::{self, LEFT_HANDED, Toy};

/// The toy game at its lobby, the right-handed layout chosen.
fn lobby() -> Harness<Toy> {
    Harness::new(toy::lobby())
}

/// The centre pixel of the part in the frame of the hit area of
/// `widget`'s `item` in the frame shown, the last recorded (the one on
/// top): a box wider than the toy's small console runs off its sides.
fn centre_of(h: &Harness<Toy>, widget: WidgetKey, item: u32) -> (i32, i32) {
    let buffer = h.game().buffer();
    let hits = buffer.hits();
    let hit: &Hit = hits
        .iter()
        .rev()
        .find(|hit| hit.widget == widget && hit.item == item)
        .unwrap_or_else(|| panic!("no hit {widget:?} {item}: {hits:?}"));
    let frame = buffer.pixel_bounds();
    let (left, top) = (hit.rect.x.max(0), hit.rect.y.max(0));
    let right = (hit.rect.x + hit.rect.w).min(frame.w);
    let bottom = (hit.rect.y + hit.rect.h).min(frame.h);
    (left.midpoint(right), top.midpoint(bottom))
}

/// Clicks the centre of `widget`'s `item`.
fn click(h: &mut Harness<Toy>, widget: WidgetKey, item: u32) {
    let (x, y) = centre_of(h, widget, item);
    h.click(x, y);
}

/// Moves the pointer over the centre of `widget`'s `item`.
fn point(h: &mut Harness<Toy>, widget: WidgetKey, item: u32) {
    let (x, y) = centre_of(h, widget, item);
    h.point(x, y);
}

fn options(h: &Harness<Toy>) -> &OptionsScreen<Toy> {
    h.screen::<OptionsScreen<Toy>>()
        .unwrap_or_else(|| panic!("no options: {:?}", h.screens()))
}

/// The place of the row `key` among the options shown.
fn row_of(h: &Harness<Toy>, key: &str) -> usize {
    let view = options(h).view(h.ctx());
    view.rows
        .iter()
        .position(|r| r.key == key)
        .unwrap_or_else(|| panic!("no row {key}"))
}

/// The item of `part` of the options row `key`: the row, its `◄` or its
/// `►`.
fn option(h: &Harness<Toy>, key: &str, part: usize) -> u32 {
    grid_item(row_of(h, key), part)
}

/// Clicks `part` of the options row `key`.
fn click_option(h: &mut Harness<Toy>, key: &str, part: usize) {
    let item = option(h, key, part);
    click(h, WidgetKey::default(), item);
}

/// Moves the pointer over `part` of the options row `key`.
fn point_option(h: &mut Harness<Toy>, key: &str, part: usize) {
    let item = option(h, key, part);
    point(h, WidgetKey::default(), item);
}

/// The lobby's Options row clicked: the options screen.
fn options_clicked() -> Harness<Toy> {
    let mut h = lobby();
    h.click_text("Options");
    assert_eq!(h.screens(), ["lobby", "options"]);
    h
}

/// The options screen opened by keys, the focus moved to `key` by keys.
fn options_by_keys_on(key: &str) -> Harness<Toy> {
    let mut h = lobby();
    h.keys("f");
    for _ in 0..30 {
        if options(&h).focus(h.ctx()) == key {
            return h;
        }
        h.keys("Down");
    }
    panic!("no row {key}");
}

const THEME: &str = "options.row.theme";
const MUSIC: &str = "options.row.music_volume";
const LAYOUT: &str = "options.row.layout";

#[test]
fn a_click_on_the_colors_row_changes_it_as_enter_does() {
    let mut keys = options_by_keys_on(THEME);
    keys.clear_audio().keys("f");
    let mut clicked = options_clicked();
    let item = option(&clicked, THEME, 0);
    point(&mut clicked, WidgetKey::default(), item);
    assert_eq!(options(&clicked).focus(clicked.ctx()), THEME, "hover");
    clicked.clear_audio();
    click(&mut clicked, WidgetKey::default(), item);
    assert_eq!(clicked.ctx().settings(), keys.ctx().settings());
    assert_ne!(
        clicked.ctx().settings().theme,
        lobby().ctx().settings().theme
    );
    assert_eq!(clicked.sounds(), keys.sounds());
}

/// On the toy's small console the volume's `►` is past the frame's right
/// edge (the options look is laid out for 48 cells and more): its `◄`,
/// and a choice's `►`, show. The options screen's own tests click the
/// volume's `►` on a larger console.
#[test]
fn the_arrows_round_a_focused_value_step_it_as_left_and_right_do() {
    use shuyi_ui::audio::groups::MUSIC as GROUP;
    let mut h = options_clicked();
    let before = h.ctx().volume(GROUP);
    point_option(&mut h, MUSIC, 0);
    let mut keys = options_by_keys_on(MUSIC);
    keys.clear_audio().keys("Left");
    h.clear_audio();
    click_option(&mut h, MUSIC, 1);
    assert_eq!(h.ctx().volume(GROUP), before - VOLUME_STEP);
    assert_eq!(h.ctx().settings(), keys.ctx().settings());
    assert_eq!(h.sounds(), keys.sounds());
    assert!(options(&h).typing().is_none(), "no volume box");
    // The Colors row's `►`, as Right on it.
    point_option(&mut h, THEME, 0);
    keys.keys("Up Right");
    click_option(&mut h, THEME, 2);
    assert_eq!(h.ctx().settings(), keys.ctx().settings());
}

#[test]
fn leaving_with_a_change_and_clicking_keep_keeps_it() {
    let mut h = options_clicked();
    click_option(&mut h, THEME, 0);
    let theme = h.ctx().settings().theme;
    h.keys("d");
    assert!(options(&h).leaving().is_some());
    // A click on the rows under the question does nothing.
    click_option(&mut h, THEME, 0);
    assert_eq!(h.ctx().settings().theme, theme);
    assert_eq!(h.screens(), ["lobby", "options"]);
    let keep = shuyi_ui::screens::options::LEAVE_WIDGET;
    point(&mut h, keep, 0);
    h.clear_audio();
    click(&mut h, keep, 0);
    assert_eq!(h.screens(), ["lobby"]);
    assert_eq!(h.sounds(), ["ui_select"]);
    assert!(matches!(h.ctx().storage.read(SETTINGS_KEY), Ok(Some(_))));
    assert_eq!(h.ctx().settings().theme, theme);
}

#[test]
fn a_still_pointer_never_takes_the_options_focus_back_from_the_keys() {
    let mut h = options_clicked();
    point_option(&mut h, THEME, 0);
    h.keys("Down");
    h.wait(0.5);
    assert_eq!(options(&h).focus(h.ctx()), MUSIC);
}

#[test]
fn the_layout_row_then_the_second_panel_picks_the_second_layout() {
    let mut keys = options_by_keys_on(LAYOUT);
    keys.keys("f Down f");
    let mut h = options_clicked();
    click_option(&mut h, LAYOUT, 0);
    assert_eq!(h.screens(), ["lobby", "options", "layout_picker"]);
    click(&mut h, WidgetKey::default(), 1);
    assert_eq!(h.screens(), ["lobby", "options"]);
    assert_eq!(h.ctx().layout(), Some(LEFT_HANDED));
    assert_eq!(h.ctx().layout(), keys.ctx().layout());
}
