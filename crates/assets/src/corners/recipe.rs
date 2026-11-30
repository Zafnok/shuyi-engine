//! A corner sheet's recipe: a RON file, `<name>.corners.ron`, saying what
//! the sheet is made from and where it goes. A tool's input, not an asset
//! kind: the game never loads it, only the PNG it makes.
//!
//! ```ron
//! (
//!     make: Generated(
//!         tile: (image: "tiles/terrain.png", at: (24, 0), size: (24, 24)),
//!         wobble: Some((strength: 30, cells: 4, seed: 7)),
//!         rim: Some((colour: "#E8F4FF", width: 2, side: Outside)),
//!     ),
//!     out: "tiles/water-corners.png",
//! )
//! ```
//!
//! Or from five drawn pieces of one picture, turned
//! ([`rotated`](super::rotated)), their top-lefts in the order of
//! [`PIECES`](super::PIECES):
//!
//! ```ron
//! (
//!     make: Rotated(
//!         image: "tiles/shore.png",
//!         size: (16, 16),
//!         pieces: [(0, 0), (16, 0), (32, 0), (48, 0), (64, 0)],
//!     ),
//!     out: "tiles/shore-corners.png",
//! )
//! ```
//!
//! Paths are relative to the recipe's folder. `wobble` and `rim` may be
//! left out; `pieces` lists exactly 5.
//!
//! # From a bought kit
//!
//! A kit already drawn as tiles gives its 15 pictures as they are, cut by
//! its layout: a Tiled tileset ([`Make::Tiled`]). It makes the same sheet
//! as the others, so a tileset's layer doesn't know which drew it.
//!
//! A Tiled tileset whose terrains, or a Wang set of corners, tag each
//! tile's corners: the tiles of the terrain `terrain`, its other corners
//! `grass` (left out, any one terrain or none), the first of a mix's tiles
//! (`pick`, 0 when left out; past the last, the last):
//!
//! ```ron
//! (
//!     make: Tiled(tsx: "tiles/farm.tsx", terrain: "soil", outside: Some("grass")),
//!     out: "tiles/soil-corners.png",
//! )
//! ```

use crate::prelude::*;

use serde::Deserialize;

use crate::error::ContentError;
use crate::image::{Image, ImageRect};

use super::tsx;
use super::{Rim, Wobble};

/// The end of a recipe's file name.
pub const EXTENSION: &str = ".corners.ron";

/// A recipe, as [`parse`] reads it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Recipe {
    /// What the sheet is made from.
    pub make: Make,
    /// The PNG it is written to, from the recipe's folder.
    pub out: String,
    /// The file it was read from, and the lines of its pictures.
    #[serde(skip)]
    from: Source,
}

/// Where a recipe was read from, for its errors.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Source {
    file: String,
    /// The line of the tile's `at`.
    tile: usize,
    /// The line of the pieces' `pieces`.
    pieces: usize,
    /// The line of a Tiled recipe's `tsx`.
    tsx: usize,
    /// The line of its `terrain`.
    terrain: usize,
}

/// How a sheet is made. It grows (`#[non_exhaustive]`, ADR-0039): a
/// `match` on it has an arm for the rest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum Make {
    /// From one tile ([`generate`](super::generate)).
    Generated {
        /// The tile.
        tile: Tile,
        /// Its edges' wobble, if any.
        wobble: Option<Wobble>,
        /// Its edges' rim, if any.
        rim: Option<Rim>,
    },
    /// From five drawn pieces turned ([`rotated`](super::rotated)).
    Rotated {
        /// The picture they are in, from the recipe's folder.
        image: String,
        /// A piece's size, across and down: square.
        size: (u32, u32),
        /// The pieces' top-lefts in it, of the mixes in
        /// [`PIECES`](super::PIECES) in its order: a list of 5.
        #[serde(deserialize_with = "five")]
        pieces: [(u32, u32); 5],
    },
    /// From a Tiled tileset (`.tsx`) whose tiles' corners are tagged: by
    /// older Tiled's terrains (a `<tile>`'s `terrain`) or a Wang set of
    /// corners (newer Tiled's `<wangtile>`s). Mix `m`'s picture is a tile
    /// whose corners in `terrain` are `m`'s, and the rest one other
    /// terrain, or none.
    Tiled {
        /// The `.tsx`, from the recipe's folder; its image is from its own.
        tsx: String,
        /// The name of one of its terrains, or of a colour of a Wang set of
        /// corners: the first set that has it.
        terrain: String,
        /// The terrain of the other corners, in the same set. Left out,
        /// any one terrain, or none.
        #[serde(default)]
        outside: Option<String>,
        /// Which of a mix's tiles, in the file's order, when it has
        /// several: 0 when left out, and past the last, the last.
        #[serde(default)]
        pick: u32,
    },
}

/// The bits of a mix's corners: top-left, top-right, bottom-left,
/// bottom-right.
const BITS: [u8; 4] = [8, 4, 2, 1];

/// Five pieces' places, written as a list (RON reads an array as a tuple).
fn five<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[(u32, u32); 5], D::Error> {
    let places = Vec::<(u32, u32)>::deserialize(d)?;
    let count = places.len();
    places
        .try_into()
        .map_err(|_| serde::de::Error::custom(format!("`pieces` lists 5 places, not {count}")))
}

/// A tile in a picture.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Tile {
    /// The picture, from the recipe's folder.
    pub image: String,
    /// The tile's top-left in it.
    pub at: (u32, u32),
    /// Its size, across and down.
    pub size: (u32, u32),
}

/// The recipe `text`, read from `file` (a path shown in errors, and the
/// one a tool remakes it from).
///
/// # Errors
/// What RON and the recipe's shape find, with the file, line and column:
/// an unknown field, a colour not `#RRGGBB`, a missing field.
pub fn parse(file: &str, text: &str) -> Result<Recipe, ContentError> {
    let mut recipe: Recipe = crate::ron::parse_ron(file, text)?;
    let line = |key| line_of(text, key).unwrap_or(1);
    recipe.from = Source {
        file: file.to_owned(),
        tile: line("at"),
        pieces: line("pieces"),
        tsx: line("tsx"),
        terrain: line("terrain"),
    };
    Ok(recipe)
}

/// The line, from 1, of the first field `key` in `text`.
pub(super) fn line_of(text: &str, key: &str) -> Option<usize> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.lines()
        .position(|line| {
            line.match_indices(key).any(|(at, _)| {
                let before = line[..at].chars().next_back();
                let after = line[at + key.len()..].trim_start();
                !before.is_some_and(is_word) && after.starts_with(':')
            })
        })
        .map(|line| line + 1)
}

/// The path `path`, written in the file `file`, from the folder `file`'s
/// path is from.
fn beside(file: &str, path: &str) -> String {
    match file.rfind(['/', '\\']) {
        Some(at) => format!("{}/{path}", &file[..at]),
        None => path.to_owned(),
    }
}

/// Mix `m`'s corners written as `#` (in) and `.`: top-left, top-right,
/// bottom-left, bottom-right.
fn written(m: u8) -> String {
    BITS.iter()
        .map(|&bit| if m & bit == 0 { '.' } else { '#' })
        .collect()
}

/// The sheet of `size` pictures, mix `m`'s from `picture(m)`.
fn sheet_of(
    size: (u32, u32),
    mut picture: impl FnMut(u8) -> Result<Image, String>,
) -> Result<Image, String> {
    let mut sheet = Image::filled(size.0 * super::COLUMNS, size.1 * super::ROWS, [0; 4]);
    for m in 1..16u8 {
        let made = picture(m)?;
        let at = super::sheet_rect((0, 0), size, m);
        copy(&made, (0, 0), &mut sheet, (at.x, at.y), size);
    }
    Ok(sheet)
}

/// Copies the `size` pixels of `from` at `at` to `to` at `into`.
fn copy(from: &Image, at: (u32, u32), to: &mut Image, into: (u32, u32), size: (u32, u32)) {
    for y in 0..size.1 {
        for x in 0..size.0 {
            let pixel = from.pixel(at.0 + x, at.1 + y).unwrap_or([0; 4]);
            super::put(to, (into.0 + x, into.1 + y), pixel);
        }
    }
}

impl Recipe {
    /// The file it was read from, as [`parse`] was given it.
    pub fn file(&self) -> &str {
        &self.from.file
    }

    /// The sheet it makes, with `picture` decoding the picture at a path
    /// written in the recipe (from its folder). A [`Make::Tiled`] recipe
    /// reads its `.tsx`'s text too: [`sheet_reading`](Self::sheet_reading).
    ///
    /// # Errors
    /// As [`sheet_reading`](Self::sheet_reading)'s, and a
    /// [`Make::Tiled`] recipe's.
    pub fn sheet(&self, picture: impl Fn(&str) -> Result<Image, String>) -> Result<Image, String> {
        let text = |path: &str| {
            Err(format!(
                "{path}: a Tiled recipe reads its .tsx: make it with `Recipe::sheet_reading`"
            ))
        };
        self.sheet_reading(text, picture)
    }

    /// The sheet it makes, with `text` reading a text file and `picture`
    /// decoding a picture, each at a path written in the recipe (from its
    /// folder), or in a `.tsx` it names (from the recipe's folder too:
    /// the `.tsx`'s folder joined to the path the `.tsx` writes).
    ///
    /// # Errors
    /// `text`'s and `picture`'s, with their paths; and with the recipe's
    /// file and line: a tile or piece outside its picture, a terrain the
    /// `.tsx` doesn't have, a mix no tile of it has, or the sheet's
    /// ([`CornersError`](super::CornersError)).
    /// A `.tsx` that can't be read names its own file and line.
    pub fn sheet_reading(
        &self,
        text: impl Fn(&str) -> Result<String, String>,
        picture: impl Fn(&str) -> Result<Image, String>,
    ) -> Result<Image, String> {
        let open = |path: &str| picture(path).map_err(|e| format!("{path}: {e}"));
        let file = &self.from.file;
        let made = match &self.make {
            Make::Generated { tile, wobble, rim } => {
                let image = open(&tile.image)?;
                let at = (tile.at, tile.size);
                let cut = self.cut(&image, &tile.image, at, "the tile", self.from.tile)?;
                super::generate(&cut, *wobble, *rim)
            }
            Make::Rotated {
                image: path,
                size,
                pieces,
            } => {
                let image = open(path)?;
                let cut = |n: usize| {
                    let what = format!("piece {n}");
                    self.cut(&image, path, (pieces[n], *size), &what, self.from.pieces)
                };
                let [one, two, across, three, four] = core::array::from_fn(cut);
                super::rotated([&one?, &two?, &across?, &three?, &four?])
            }
            Make::Tiled {
                tsx,
                terrain,
                outside,
                pick,
            } => {
                let xml = text(tsx).map_err(|e| format!("{tsx}: {e}"))?;
                let read = tsx::parse(&xml).map_err(|p| p.in_file(tsx))?;
                super::tile_size_of(read.tile).map_err(|e| format!("{tsx}: {e}"))?;
                let path = beside(tsx, &read.image);
                let image = open(&path)?;
                let kit = (&read, tsx.as_str());
                return self.tiled(kit, (&image, &path), (terrain, outside.as_deref()), *pick);
            }
        };
        made.map_err(|e| format!("{file}: {e}"))
    }

    /// A [`Make::Tiled`] sheet: the tiles of `read`, the `.tsx` at `tsx`,
    /// in its image `image` at `path`.
    fn tiled(
        &self,
        (read, tsx): (&tsx::Tsx, &str),
        (image, path): (&Image, &str),
        (terrain, outside): (&str, Option<&str>),
        pick: u32,
    ) -> Result<Image, String> {
        let (file, line) = (&self.from.file, self.from.terrain);
        let mixes = read
            .mixes(terrain, outside)
            .map_err(|e| format!("{file}:{line}: {tsx}: {e}"))?;
        let pick = usize::try_from(pick).unwrap_or(usize::MAX);
        sheet_of(read.tile, |m| {
            let listed = mixes.get(usize::from(m)).map_or(&[][..], Vec::as_slice);
            let Some(&id) = listed.get(pick).or(listed.last()) else {
                let others = outside.map_or(String::new(), |o| format!(", the others \"{o}\""));
                return Err(format!(
                    "{file}:{line}: {tsx} has no tile of terrain \"{terrain}\" with corners {} \
                     (mix {m}){others}",
                    written(m)
                ));
            };
            let at = read.place(id, image.width);
            let what = format!("tile {id} of {tsx}");
            let mut cut = self.cut(image, path, (at, read.tile), &what, self.from.tsx)?;
            if let Some(clear) = read.clear {
                for pixel in cut.rgba.as_chunks_mut::<4>().0 {
                    if pixel[..3] == clear {
                        pixel.fill(0);
                    }
                }
            }
            Ok(cut)
        })
    }

    /// The `size` picture at `at` cut out of `image`, the picture at
    /// `path`: `what`, written on the recipe's line `line`, for its error.
    fn cut(
        &self,
        image: &Image,
        path: &str,
        (at, size): ((u32, u32), (u32, u32)),
        what: &str,
        line: usize,
    ) -> Result<Image, String> {
        let rect = ImageRect::cell((0, 0), size, at);
        if !image.info().holds(rect) {
            return Err(format!(
                "{}:{line}: {what}, {}×{} pixels at ({}, {}), lies outside {path}, {}×{} pixels",
                self.from.file, size.0, size.1, at.0, at.1, image.width, image.height,
            ));
        }
        let mut cut = Image::filled(size.0, size.1, [0; 4]);
        copy(image, (rect.x, rect.y), &mut cut, (0, 0), size);
        Ok(cut)
    }
}
