//! The fuzz driver's tests: the registry holds every format it should, a
//! format that panics or answers twice differently makes the driver panic,
//! and the second walk runs only the formats that read other files.
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use super::*;
use crate::error::ContentError;
use crate::format::builtin_tests as fixture;
use crate::format::codec_tests;
use crate::format::{AssetPath, Format};

/// Each kind's name and format id, one pair a format.
fn ids(formats: &Formats) -> Vec<(&'static str, &'static str)> {
    formats
        .kind_ids()
        .into_iter()
        .flat_map(|(kind, ids)| ids.into_iter().map(move |id| (kind, id)))
        .collect()
}

/// The formats of a game's types [`registry`] holds, by kind name and id.
const GAMES: &[(&str, &str)] = &[
    ("keymap", "keymap"),
    ("map", "map"),
    ("cinematic", "cinematic"),
    ("language pack", "lang-pack"),
    ("table", "ron"),
    ("terrain tiles", "terrain-tiles"),
    ("picture set", "picture-set"),
    ("part set", "parts"),
];

#[test]
fn the_registry_holds_the_standard_formats_a_games_and_every_baked_kind() {
    let mut expected = ids(&Formats::standard());
    expected.extend(GAMES);
    let mut baked = Formats::new();
    crate::pack::tests::every_kind()
        .register(&mut baked)
        .unwrap_or_else(|e| panic!("{e}"));
    let baked = ids(&baked);
    assert!(baked.iter().all(|&(_, id)| id == Packed::<Table>::ID));
    expected.extend(baked);
    let mut held = ids(registry());
    held.sort_unstable();
    expected.sort_unstable();
    assert_eq!(held, expected);
    // The standard ones are first in each kind, in their order.
    for (kind, standard) in Formats::standard().kind_ids() {
        let (_, all) = registry()
            .kind_ids()
            .into_iter()
            .find(|&(name, _)| name == kind)
            .unwrap_or_default();
        assert!(all.starts_with(&standard), "{kind}: {all:?}");
    }
}

/// A kind of these tests.
struct Toy;

impl AssetKind for Toy {
    const NAME: &str = "toy";
}

/// A format that panics on bytes that start with `boom`.
struct Panics;

impl Format for Panics {
    type Asset = Toy;

    fn id(&self) -> &'static str {
        "panics"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &[]
    }

    fn decode(
        &self,
        _file: &AssetPath,
        bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<Toy, Vec<ContentError>> {
        assert!(!bytes.starts_with(b"boom"), "boom");
        Ok(Toy)
    }
}

/// A format whose every decode gives another error.
#[derive(Default)]
struct Flips(AtomicU32);

impl Format for Flips {
    type Asset = Toy;

    fn id(&self) -> &'static str {
        "flips"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["toy"]
    }

    fn decode(
        &self,
        file: &AssetPath,
        _bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<Toy, Vec<ContentError>> {
        let n = self.0.fetch_add(1, Ordering::Relaxed);
        Err(vec![ContentError::new(file.shown(), format!("decode {n}"))])
    }
}

/// What a [`Records`] saw: its id, the path it decoded at, and whether it
/// was in a bundle.
type Seen = Arc<Mutex<Vec<(&'static str, String, bool)>>>;

/// A format that records where it decodes, under any id.
struct Records {
    id: &'static str,
    seen: Seen,
}

impl Format for Records {
    type Asset = Toy;

    fn id(&self) -> &'static str {
        self.id
    }

    fn extensions(&self) -> &'static [&'static str] {
        &[]
    }

    fn decode(
        &self,
        file: &AssetPath,
        _bytes: &[u8],
        cx: &DecodeCx<'_>,
    ) -> Result<Toy, Vec<ContentError>> {
        let seen = (self.id, file.path().to_owned(), cx.bundle.is_some());
        self.seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(seen);
        Ok(Toy)
    }
}

/// A registry of [`Records`] with `ids`, and what they will see.
fn recording(ids: &[&'static str]) -> (Formats, Seen) {
    let seen = Seen::default();
    let mut formats = Formats::new();
    for &id in ids {
        let format = Records {
            id,
            seen: Arc::clone(&seen),
        };
        formats.register(format).unwrap_or_else(|e| panic!("{e}"));
    }
    (formats, seen)
}

/// What `seen` holds.
fn taken(seen: &Seen) -> Vec<(&'static str, String, bool)> {
    seen.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Whether `run` panics.
fn panics(run: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(run)).is_err()
}

#[test]
#[cfg_attr(
    target_os = "wasi",
    ignore = "needs unwinding, which WASI preview 1 lacks"
)]
fn a_format_that_panics_makes_the_formats_driver_panic() {
    let mut toys = Formats::new();
    toys.register(Panics).unwrap_or_else(|e| panic!("{e}"));
    assert!(!panics(|| {
        formats_in(&toys, b"calm");
    }));
    assert!(panics(|| {
        formats_in(&toys, b"boom");
    }));
}

#[test]
#[cfg_attr(
    target_os = "wasi",
    ignore = "needs unwinding, which WASI preview 1 lacks"
)]
fn a_format_whose_second_decode_differs_makes_the_formats_driver_panic() {
    let mut toys = Formats::new();
    toys.register(Flips::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(panics(|| {
        formats_in(&toys, b"");
    }));
}

#[test]
fn alone_a_format_runs_once_a_pass_at_its_first_extension() {
    let mut toys = Formats::new();
    toys.register(Flips::default())
        .unwrap_or_else(|e| panic!("{e}"));
    let outcomes = pass(&toys, b"");
    let only = ContentError::new("a.toy", "decode 0");
    assert_eq!(
        outcomes,
        [Outcome {
            kind: "toy",
            format: "flips",
            sniffed: false,
            result: Err(vec![only]),
        }]
    );
}

#[test]
fn the_second_walk_runs_the_formats_that_read_other_files_and_no_other() {
    let ids = [
        "font-atlas",
        "audio-manifest",
        "lang-pack",
        "atlas",
        "other",
    ];
    let (toys, seen) = recording(&ids);
    assert_eq!(pass(&toys, b"x").len(), 9);
    let by_itself = ids.map(|id| (id, "a".to_owned(), false));
    let bundled = [
        ("font-atlas", "fonts/atlas.ron"),
        ("audio-manifest", "audio/audio.ron"),
        ("lang-pack", "lang/xx/lang.ron"),
        ("atlas", "sprites/atlas.ron"),
    ]
    .map(|(id, path)| (id, path.to_owned(), true));
    let expected: Vec<_> = by_itself.into_iter().chain(bundled).collect();
    assert_eq!(taken(&seen), expected);
    // A sound effect alone is at the only name it reads.
    assert_eq!(alone("sfx", &["ron"]), "a.sfx.ron");
    assert_eq!(alone("wav", &["wav", "wave"]), "a.wav");
}

#[test]
fn the_fixtures_hold_the_files_the_bundled_formats_name() {
    let held = |bytes: &[u8], format: &str| {
        let outcomes = pass(registry(), bytes);
        let mut runs = outcomes.iter().filter(|o| o.format == format);
        let alone = runs.next().map(|o| o.result.is_ok());
        let bundled = runs.next().map(|o| o.result.is_ok());
        (alone, bundled)
    };
    // Each reads in the bundle what it can't read alone.
    let atlas = fixture::ATLAS.as_bytes();
    assert_eq!(held(atlas, "font-atlas"), (Some(false), Some(true)));
    let pack_info = fixture::PACK_INFO.as_bytes();
    assert_eq!(held(pack_info, "lang-pack"), (Some(false), Some(true)));
    let sprites = br#"(from: "sprites/", page_size: 64)"#;
    assert_eq!(held(sprites, "atlas"), (Some(false), Some(true)));
    let manifest = fixture::MANIFEST
        .replace("sfx/gone.wav", "sfx/tick.wav")
        .replace("sfx/trim.wav", "sfx/tick.wav");
    let manifest = held(manifest.as_bytes(), "audio-manifest");
    assert_eq!(manifest, (Some(false), Some(true)));
}

#[test]
fn every_fixture_of_the_built_in_tests_goes_through_the_formats_driver() {
    let texts = [
        fixture::PALETTE,
        fixture::PATTERN_MAP,
        fixture::LIGHTS,
        fixture::NAMES,
        fixture::ATLAS,
        fixture::CREDITS,
        fixture::BAD_CREDITS,
        fixture::MANIFEST,
        fixture::SCRIPT,
        fixture::MAP,
        fixture::FILM,
        fixture::ENGLISH_UI,
        fixture::PACK_INFO,
        fixture::PACK_UI,
        fixture::TABLE,
        fixture::TERRAIN_TILES,
        fixture::PICTURE_SET,
        sample::SOURCE,
        crate::sfx::preset_source("coin").unwrap_or_default(),
    ];
    for text in texts {
        formats(text.as_bytes());
    }
    let rate = crate::audio::SAMPLE_RATE;
    let made = [
        fixture::png_file([1, 2, 3, 255, 4, 5, 6, 128]),
        fixture::wav(1, rate, 1),
        fixture::ogg(2, rate),
        fixture::ogg_file(rate, 88_200),
        crate::image::png_header(16, 16),
    ];
    let files = [codec_tests::PICTURE, codec_tests::OPAQUE];
    let all = made
        .iter()
        .map(Vec::as_slice)
        .chain(files)
        .chain(fixture::CODEC_FIXTURES.iter().copied());
    for bytes in all {
        formats(bytes);
    }
}

#[test]
fn the_driver_takes_nothing_at_all_through_every_format() {
    assert_eq!(formats(b""), pass(registry(), b"").len());
    assert!(formats(b"") > 60, "{}", formats(b""));
}

#[test]
fn a_map_reads_the_sample_terrains_and_no_other() {
    let read = |text: &str| {
        let outcomes = pass(registry(), text.as_bytes());
        let map = outcomes
            .into_iter()
            .find(|o| (o.kind, o.format) == ("map", "map"));
        map.map(|o| o.result.is_ok())
    };
    assert_eq!(read(fixture::MAP), Some(true));
    assert_eq!(read(&fixture::MAP.replace("water", "lava")), Some(false));
    assert_eq!(read(&fixture::MAP.replace("plain", "lava")), Some(false));
}

#[test]
fn the_fuzz_feature_turns_on_every_feature_a_standard_format_needs() {
    let source = include_str!("../format.rs");
    let body = source
        .split("pub fn register_standard")
        .nth(1)
        .and_then(|rest| rest.split("Ok(())").next())
        .unwrap_or_default();
    let needed: Vec<&str> = body
        .match_indices("feature = \"")
        .map(|(at, start)| {
            let rest = &body[at + start.len()..];
            &rest[..rest.find('"').unwrap_or(0)]
        })
        .collect();
    assert!(needed.contains(&"png"), "{needed:?}");
    let manifest = include_str!("../../Cargo.toml");
    let fuzz = manifest
        .lines()
        .find(|line| line.starts_with("fuzz = ["))
        .unwrap_or_default();
    for feature in needed {
        assert!(
            fuzz.contains(&format!("\"{feature}\"")),
            "{feature}: {fuzz}"
        );
    }
}
