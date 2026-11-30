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
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::PanelLook;
use crate::frame::glyph_buffer::{BoxStyle, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::prelude::*;

/// Height of the typing box: the border, the name, the hint and a blank
/// row around each.
pub const TYPING_HEIGHT: i32 = 7;

/// The x that centres `text` in `rect` of `buf`.
fn text_x(buf: &GlyphBuffer, rect: Rect, text: &str) -> i32 {
    Rect::centered_in(rect, buf.text_cells(text), 1).x
}

/// A double-bordered box at `rect` with `title` in its top border.
fn paint_box(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, title: &str) {
    let c = |e| palette.engine(e);
    let look = PanelLook::new(
        BoxStyle::Double,
        c(EngineColor::Text),
        c(EngineColor::Panel),
    )
    .with_border(c(EngineColor::Border))
    .with_title(c(EngineColor::Highlight));
    buf.panel(rect, &look, Some(title));
}

/// The typing box at `rect` ([`TYPING_HEIGHT`] tall): the name so far
/// with a cursor, and the hint to type.
pub fn paint_typing(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, typing: &TypingView) {
    let c = |e| palette.engine(e);
    let bg = c(EngineColor::Panel);
    paint_box(palette, buf, rect, &typing.title);
    let shown = format!("{}_", typing.typed);
    let x = text_x(buf, rect, &shown);
    buf.print(x, rect.y + 2, &shown, c(EngineColor::Text), bg);
    let hint = &typing.hint;
    let x = text_x(buf, rect, hint);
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
/// say which).
pub fn paint_grid(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, grid: &GridView) {
    let c = |e| palette.engine(e);
    let bg = c(EngineColor::Panel);
    let rect = Rect::new(rect.x, rect.y, rect.w, grid_height(grid));
    paint_box(palette, buf, rect, &grid.title);
    buf.hit_cells(rect, grid.widget, Hit::AREA);
    let shown = format!("{}_", grid.spelled);
    let x = text_x(buf, rect, &shown);
    buf.print(x, rect.y + 2, &shown, c(EngineColor::Text), bg);
    for (r, labels) in grid.rows.iter().enumerate() {
        let y = rect.y + 4 + i32::try_from(r * 2).unwrap_or(0);
        // Each cell is its label with a space either side.
        let widths: Vec<i32> = labels.iter().map(|l| buf.text_cells(l) + 2).collect();
        let total: i32 = widths.iter().sum();
        let mut x = Rect::centered_in(rect, total, 1).x;
        for (col, (label, w)) in labels.iter().zip(&widths).enumerate() {
            let (fg, cell_bg) = if grid.focus == (r, col) {
                (bg, c(EngineColor::Focus))
            } else {
                (c(EngineColor::Text), bg)
            };
            buf.bar_label(x, y, label, fg, cell_bg);
            buf.hit_cells(Rect::new(x, y, *w, 1), grid.widget, grid_item(r, col));
            x += w;
        }
    }
}
