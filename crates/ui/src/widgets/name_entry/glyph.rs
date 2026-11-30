//! The glyph look of the name boxes: the typing box and the letter grid,
//! each a double-bordered box with its title in the top border and the
//! name so far with a cursor. Everything about the look lives here;
//! nothing here decides what a box shows. Another look is another
//! `paint_*` of the same views.
//!
//! The grid records the pointer's hit areas under the view's key
//! ([`GridView::widget`]): its box as [`Hit::AREA`], then each cell (its
//! label and the space either side) as [`grid_item`]`(row, column)`. The
//! typing box records none.

use super::{GridView, TypingView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::{PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::prelude::*;

/// Height of the typing box: the border, the name, the hint and a blank
/// row around each.
pub const TYPING_HEIGHT: i32 = 7;

/// The x that centres `text` in `rect` of `buf`.
fn centred_in(buf: &GlyphBuffer, rect: Rect, text: &str) -> i32 {
    rect.x + (rect.w - buf.text_cells(text)) / 2
}

/// The look of the name entry's boxes: double lines in the palette's
/// border colour, the title highlighted, its text colour on its panel
/// colour.
pub fn look(palette: &Palette) -> PanelLook {
    let c = |e| palette.engine(e);
    PanelLook::new(
        BoxStyle::Double,
        c(EngineColor::Text),
        c(EngineColor::Panel),
    )
    .with_border(c(EngineColor::Border))
    .with_title(c(EngineColor::Highlight))
}

/// A box at `rect` in `look` with `title` in its top border.
fn paint_box(buf: &mut GlyphBuffer, rect: Rect, title: &str, look: &PanelLook) {
    buf.panel(rect, look, Some(title));
}

/// The typing box at `rect` ([`TYPING_HEIGHT`] tall): the name so far
/// with a cursor, and the hint to type, in [`look`]. The engine's screens
/// paint with [`paint_typing_in`], which asks the game.
pub fn paint_typing(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, typing: &TypingView) {
    paint_typing_looking(palette, buf, (rect, &look(palette)), typing);
}

/// [`paint_typing`] in the look the game gives a [`PanelKind::NameEntry`]
/// from [`look`] ([`Ctx::panel_look`]).
pub fn paint_typing_in<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    typing: &TypingView,
) {
    let look = ctx.panel_look(PanelKind::NameEntry, look(&ctx.palette));
    paint_typing_looking(&ctx.palette, buf, (rect, &look), typing);
}

/// [`paint_typing`] at `rect` in `look`.
fn paint_typing_looking(
    palette: &Palette,
    buf: &mut GlyphBuffer,
    (rect, look): (Rect, &PanelLook),
    typing: &TypingView,
) {
    let c = |e| palette.engine(e);
    let bg = look.bg;
    paint_box(buf, rect, &typing.title, look);
    let shown = format!("{}_", typing.typed);
    let x = centred_in(buf, rect, &shown);
    buf.print(x, rect.y + 2, &shown, c(EngineColor::Text), bg);
    let hint = &typing.hint;
    let x = centred_in(buf, rect, hint);
    buf.print(x, rect.y + 4, hint, c(EngineColor::TextDim), bg);
}

/// The height of the grid's box for `grid`: the border, the name, and two
/// rows per row of cells.
pub fn grid_height(grid: &GridView) -> i32 {
    4 + 2 * i32::try_from(grid.rows.len()).unwrap_or(0)
}

/// The name grid's box from `rect`'s top left, `rect.w` wide and as tall
/// as [`grid_height`]: the name so far with a cursor, then the grid, the
/// focused cell as a lit bar. Records its hit areas (the module's docs
/// say which). Its box is in [`look`]: the engine's screens paint with
/// [`paint_grid_in`], which asks the game.
pub fn paint_grid(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, grid: &GridView) {
    paint_grid_looking(palette, buf, (rect, &look(palette)), grid);
}

/// [`paint_grid`] in the look the game gives a [`PanelKind::NameEntry`]
/// from [`look`] ([`Ctx::panel_look`]).
pub fn paint_grid_in<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    grid: &GridView,
) {
    let look = ctx.panel_look(PanelKind::NameEntry, look(&ctx.palette));
    paint_grid_looking(&ctx.palette, buf, (rect, &look), grid);
}

/// [`paint_grid`] from `rect` in `look`.
fn paint_grid_looking(
    palette: &Palette,
    buf: &mut GlyphBuffer,
    (rect, look): (Rect, &PanelLook),
    grid: &GridView,
) {
    let c = |e| palette.engine(e);
    let bg = look.bg;
    let rect = Rect::new(rect.x, rect.y, rect.w, grid_height(grid));
    paint_box(buf, rect, &grid.title, look);
    buf.hit_cells(rect, grid.widget, Hit::AREA);
    let shown = format!("{}_", grid.spelled);
    let x = centred_in(buf, rect, &shown);
    buf.print(x, rect.y + 2, &shown, c(EngineColor::Text), bg);
    for (r, labels) in grid.rows.iter().enumerate() {
        let y = rect.y + 4 + i32::try_from(r * 2).unwrap_or(0);
        // Each cell is its label with a space either side.
        let widths: Vec<i32> = labels.iter().map(|l| buf.text_cells(l) + 2).collect();
        let total: i32 = widths.iter().sum();
        let mut x = rect.x + (rect.w - total) / 2;
        for (col, (label, w)) in labels.iter().zip(&widths).enumerate() {
            let (fg, cell_bg) = if grid.focus == (r, col) {
                (bg, c(EngineColor::Focus))
            } else {
                (c(EngineColor::Text), bg)
            };
            buf.print(x, y, &format!(" {label} "), fg, cell_bg);
            buf.hit_cells(Rect::new(x, y, *w, 1), grid.widget, grid_item(r, col));
            x += w;
        }
    }
}
