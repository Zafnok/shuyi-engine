//! `check-leaks`' rules: the cases of the game's own check (game ticket
//! 0157), on a made-up story.

use std::fs;
use std::path::PathBuf;

use super::*;

/// A script of the made-up story the tests look for.
const SCRIPT: &str = "\
# A comment is never looked for: the lantern swings over the cold water.
@scene made_up
@caption The mill at Underbridge, after dark
@left miller neutral
> The lantern swings over the cold water and nobody says a word.
miller[sad] (quietly): Grind it fine, {n:baker}, the way your mother ground it every winter.
@place mill_yard 3,4
@choice
* earnest: Keep the wheel turning.
  miller: You will see the flour come down like snow from the loft above.
* wry: Let it rot.
@endchoice
@if baker
baker: The river rises every spring and takes the lower field.
@else
> Nobody answers the door at the bottom of the lane tonight.
@endif
@end
";

/// A map of the made-up story.
const MAP: &str = "(\n    name: \"Underbridge\",\n)\n---\n..TT~~~~..::..\n....\n";

fn sources() -> Sources {
    let mut sources = Sources::new(&Leaks::default());
    sources.add_script("private/files/dialogue/made_up.dlg", SCRIPT);
    sources.add_map("private/files/maps/made_up.map", MAP);
    sources
}

/// `(line, source)` of each quote, the source a line of the script.
fn at(found: &[(usize, &str)]) -> Vec<(usize, String)> {
    found
        .iter()
        .map(|&(line, from)| (line, format!("private/files/{from}")))
        .collect()
}

#[test]
fn a_line_wrapped_in_a_text_box_is_found_and_named_by_its_source() {
    let snapshot = "\
┌──────────────────────────────┐
│ The lantern swings over the  │
│ cold water and nobody says a │
│ word.                        │
└──────────────────────────────┘
";
    assert_eq!(
        sources().find(snapshot),
        at(&[(2, "dialogue/made_up.dlg:5")])
    );
}

#[test]
fn a_speech_a_reaction_and_both_parts_of_an_if_are_lines_but_not_a_comment() {
    let sources = sources();
    let speech = "let line = \"the way your mother ground it every winter\";";
    assert_eq!(sources.find(speech), at(&[(1, "dialogue/made_up.dlg:6")]));
    let reaction = "see the flour come down like snow";
    assert_eq!(
        sources.find(reaction),
        at(&[(1, "dialogue/made_up.dlg:10")])
    );
    let then = "the river rises every spring and takes";
    assert_eq!(sources.find(then), at(&[(1, "dialogue/made_up.dlg:14")]));
    let otherwise = "answers the door at the bottom of the lane";
    assert_eq!(
        sources.find(otherwise),
        at(&[(1, "dialogue/made_up.dlg:16")])
    );
    // The comment's words are not, nor the speaker's id and direction run
    // into the line, nor a game's directive.
    assert_eq!(sources.find("a comment is never looked for"), []);
    assert_eq!(sources.find("sad quietly grind it fine the way"), []);
    assert_eq!(sources.find("@place mill_yard 3,4"), []);
}

#[test]
fn a_short_line_a_reply_and_a_caption_are_found_whole_as_written() {
    let sources = sources();
    assert_eq!(
        sources.find("> Keep the wheel turning."),
        at(&[(1, "dialogue/made_up.dlg:9")])
    );
    assert_eq!(
        sources.find("The mill at Underbridge, after dark"),
        at(&[(1, "dialogue/made_up.dlg:3")])
    );
    // A short line in other words, or cased otherwise, is not a quote; nor
    // is a reply of fewer words than `short`.
    assert_eq!(sources.find("keep the wheel turning"), []);
    assert_eq!(sources.find("Keep turning the wheel."), []);
    assert_eq!(sources.find("Let it rot."), []);
}

#[test]
fn a_common_six_word_phrase_is_not_a_quote() {
    // Six words of the narration, in order: one short of `phrase`.
    assert_eq!(sources().find("over the cold water and nobody"), []);
    assert_eq!(
        sources().find("swings over the cold water and nobody"),
        at(&[(1, "dialogue/made_up.dlg:5")])
    );
}

#[test]
fn a_token_splits_a_line_into_parts_looked_for_apart() {
    // "Grind it fine," is short and the token cuts it from the rest.
    assert_eq!(sources().find("Grind it fine, Bob, the way"), []);
}

#[test]
fn a_map_row_is_found_but_not_a_short_or_plain_one() {
    let sources = sources();
    assert_eq!(
        sources.find("let map = \"..TT~~~~..::..\";"),
        at(&[(1, "maps/made_up.map:5")])
    );
    assert_eq!(sources.find("...."), []);
    // The map's header is not a row.
    assert_eq!(sources.find("name: \"Underbridge\","), []);
    // A row of one tile, however long, is not looked for, nor one of two.
    let mut plain = Sources::new(&Leaks::default());
    plain.add_map("m.map", "()\n---\n~~~~~~~~~~~~~~~~\n~~~~~~~~..~~~~~~\n");
    assert!(plain.is_empty());
}

#[test]
fn the_thresholds_come_from_the_rules() {
    let rules = Leaks {
        phrase: 5,
        short: 2,
        row: 4,
        ..Leaks::default()
    };
    let mut sources = Sources::new(&rules);
    sources.add_script("a.dlg", SCRIPT);
    sources.add_map("a.map", "()\n---\n.T~.\n");
    assert_eq!(
        sources.find("cold water and nobody says"),
        [(1, "a.dlg:5".to_owned())]
    );
    assert_eq!(sources.find("Let it rot."), [(1, "a.dlg:11".to_owned())]);
    assert_eq!(sources.find(".T~."), [(1, "a.map:3".to_owned())]);
}

#[test]
fn a_made_up_line_is_not_found() {
    let other = "The lantern swings over the warm water and everybody sings.";
    assert_eq!(sources().find(other), []);
}

#[test]
fn the_tickets_and_the_checkout_are_not_searched_but_a_readme_is() {
    let rules = Leaks::default();
    assert!(!searched("tickets/open/0160-x.md", &rules, "private"));
    assert!(!searched("private/files/a.dlg", &rules, "private"));
    for path in [
        "tickets/README.md",
        "crates/game/files/dialogue/made_up.dlg",
        "crates/game/tests/snapshots/x.snap",
        "docs/story.md",
        "privateer.md",
    ] {
        assert!(searched(path, &rules, "private"), "{path}");
    }
    let none = Leaks {
        unsearched: Vec::new(),
        ..Leaks::default()
    };
    assert!(searched("tickets/open/0160-x.md", &none, "private"));
}

/// A folder of `files` under the system's temp folder.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-leaks-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

/// The private files of the template's games.
fn private() -> PrivateAssets {
    PrivateAssets {
        checkout: "private".to_owned(),
        folders: vec!["files".to_owned(), "docs".to_owned()],
        ..PrivateAssets::default()
    }
}

#[test]
fn the_sources_are_every_script_and_map_under_the_checkouts_folders() {
    let root = folder(
        "sources",
        &[
            (
                "crates/game/files/dialogue/made_up.dlg",
                "@scene a\n> Public words only here for the placeholder scene.\n@end\n",
            ),
            ("private/files/dialogue/made_up.dlg", SCRIPT),
            (
                "private/docs/drafts/old.dlg",
                "@scene b\n> An old draft line that never made it into the game.\n@end\n",
            ),
            ("private/files/maps/deep/made_up.map", MAP),
            (
                "private/library/pack.dlg",
                "@scene c\n> A bought pack is not in the checkout's folders at all.\n@end\n",
            ),
            (
                "private/files/notes.txt",
                "The lantern swings over the cold water and nobody says a word.",
            ),
            (
                "docs/notes.md",
                "nobody says a word.\nThe lantern swings over the cold water and\nan old draft line that never made it\n",
            ),
            (
                "README.md",
                "..TT~~~~..::..\nPublic words only here for the placeholder scene.\n",
            ),
        ],
    );
    let sources = Sources::read(&root, &private()).unwrap();
    let tracked = ["docs/notes.md", "README.md"].map(str::to_owned);
    assert_eq!(
        quotes(&root, &tracked, &sources),
        [
            "docs/notes.md:2 quotes private/files/dialogue/made_up.dlg:5",
            "docs/notes.md:3 quotes private/docs/drafts/old.dlg:2",
            "README.md:1 quotes private/files/maps/deep/made_up.map:5",
        ]
    );
    // Without the checkout there is nothing to look for.
    fs::remove_dir_all(root.join("private")).unwrap();
    assert!(Sources::read(&root, &private()).unwrap().is_empty());
    fs::remove_dir_all(&root).unwrap();
}
