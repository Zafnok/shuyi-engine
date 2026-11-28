//! A RON text's tree, and the two edits on it: what they give, what they
//! keep, and what fails.

use super::*;
use core::fmt::Write as _;
use proptest::prelude::*;

fn ron_reads(text: &str) {
    let parsed: Result<::ron::Value, _> = ::ron::from_str(text);
    assert!(parsed.is_ok(), "not RON: {text}\n{parsed:?}");
}

#[test]
fn the_tree_finds_fields_by_path_and_gives_their_spans() {
    let text = "Game(\n    // a ( comment: 1\n    title: \"x: (y)\",\n    crops: (wheat: (price: 3), corn: Some(1)),\n    list: [1, 2],\n)";
    let root = parse(text).unwrap();
    assert_eq!(root.span(), 0..text.len());
    let name = root.container().unwrap().name().unwrap();
    assert_eq!(&text[name], "Game");
    let price = root.at(&["crops", "wheat", "price"]).unwrap();
    assert_eq!(&text[price.span()], "3");
    assert_eq!(&text[root.field("title").unwrap().span()], "\"x: (y)\"");
    // Not a field: a name in a comment, in a string, in a list, in an
    // enum's parentheses.
    assert!(root.field("a").is_none());
    assert!(root.field("y").is_none());
    assert!(root.at(&["list", "x"]).is_none());
    assert!(root.at(&["crops", "corn", "x"]).is_none());
    assert_eq!(root.at(&[]), Some(&root));
    let list = root.field("list").unwrap();
    assert_eq!(list.delim(), Some(Delim::Bracket));
    let items = list.items();
    assert_eq!(items.len(), 2);
    assert_eq!(&text[items[1].span()], "2");
    assert_eq!(items[1].key(), None);
    let title = &root.items()[0];
    assert_eq!(&text[title.key().unwrap()], "title");
    assert_eq!(&text[title.span()], "title: \"x: (y)\"");
    assert!(text[title.lead()..title.span().start].contains("// a ( comment"));
    assert!(root.container().unwrap().trailing_comma());
    assert_eq!(price.items(), &[]);
    assert_eq!(price.delim(), None);
}

#[test]
fn a_parse_error_has_its_offset_its_place_and_its_message() {
    let e = parse("(\n  a 1)").unwrap_err();
    assert_eq!(e.offset(), 6);
    assert_eq!(e.line_column(), (2, 5));
    assert_eq!(e.message(), "expected `,` or `)`");
    assert_eq!(e.to_string(), "expected `,` or `)` at 2:5");
}

#[test]
fn an_item_goes_after_the_comments_between_and_after_a_lists_items() {
    let text = "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n\n        /* the middle */\n        \"caves\" // no comma\n        // \"secret\",\n    ],\n)\n";
    let out = append_to_list(text, &["levels"], "\"summit\"").unwrap();
    assert_eq!(
        out,
        "(\n    levels: [\n        // The start.\n        \"meadow\", // first\n\n        /* the middle */\n        \"caves\", // no comma\n        // \"secret\",\n        \"summit\",\n    ],\n)\n"
    );
    ron_reads(&out);
    // With a trailing comma, none is added.
    let out = append_to_list("[\n  1,\n  2,\n]", &[], "3").unwrap();
    assert_eq!(out, "[\n  1,\n  2,\n  3,\n]");
}

#[test]
fn an_empty_or_one_line_list_gains_its_item() {
    assert_eq!(append_to_list("(l: [])", &["l"], "1").unwrap(), "(l: [1])");
    assert_eq!(
        append_to_list("(l: [1, 2])", &["l"], " 3 ").unwrap(),
        "(l: [1, 2, 3])"
    );
    assert_eq!(
        append_to_list("(l: [1, 2,])", &["l"], "3").unwrap(),
        "(l: [1, 2, 3,])"
    );
    assert_eq!(
        append_to_list("(\n    l: [\n    ],\n)", &["l"], "1").unwrap(),
        "(\n    l: [\n        1,\n    ],\n)"
    );
    // A closing bracket on the last item's line.
    assert_eq!(
        append_to_list("  [\n    1]", &[], "2").unwrap(),
        "  [\n    1,\n    2,\n  ]"
    );
}

#[test]
fn new_lines_end_as_the_texts_lines_do() {
    let out = append_to_list("[\r\n    1,\r\n]\r\n", &[], "2").unwrap();
    assert_eq!(out, "[\r\n    1,\r\n    2,\r\n]\r\n");
    let out = set_field("(\r\n    a: 1\r\n)", &[], "b", "2").unwrap();
    assert_eq!(out, "(\r\n    a: 1,\r\n    b: 2,\r\n)");
}

#[test]
fn a_path_with_no_list_or_no_struct_is_an_error() {
    let text = "(a: 1, l: [1], t: (1, 2))";
    assert_eq!(
        append_to_list(text, &["a"], "2"),
        Err(EditError::NoList { path: "a".into() })
    );
    assert_eq!(
        append_to_list(text, &["x", "y"], "2")
            .unwrap_err()
            .to_string(),
        "no list at `x.y`"
    );
    assert_eq!(
        append_to_list(text, &[], "2").unwrap_err().to_string(),
        "no list at the root"
    );
    for path in [&["l"][..], &["t"], &["nope"]] {
        assert!(matches!(
            set_field(text, path, "b", "1"),
            Err(EditError::NoStruct { .. })
        ));
    }
    assert!(matches!(
        set_field("(a: ", &[], "a", "1"),
        Err(EditError::Parse(_))
    ));
    assert_eq!(
        set_field("(", &[], "a", "1").unwrap_err().to_string(),
        "not RON: a bracket never closed at 1:2"
    );
    for bad in ["", "1 2", "1 // c", "(", ","] {
        assert!(
            matches!(set_field(text, &[], "a", bad), Err(EditError::NotAValue(_))),
            "{bad:?}"
        );
        assert!(
            matches!(
                append_to_list(text, &["l"], bad),
                Err(EditError::NotAValue(_))
            ),
            "{bad:?}"
        );
    }
    assert!(
        set_field(text, &[], "a", "1 2")
            .unwrap_err()
            .to_string()
            .starts_with("not one RON value: more than one value")
    );
}

#[test]
fn a_field_is_replaced_whatever_its_spacing() {
    let text = "(\n    price   :\n        3 , // the price\n    name: \"price: 9\",\n    /* price: 7 */\n)";
    let out = set_field(text, &[], "price", "4").unwrap();
    assert_eq!(
        out,
        "(\n    price   :\n        4 , // the price\n    name: \"price: 9\",\n    /* price: 7 */\n)"
    );
    // A value across lines, replaced by a word.
    let out = set_field("(a: (\n  b: 1,\n), c: 2)", &[], "a", "None").unwrap();
    assert_eq!(out, "(a: None, c: 2)");
    let out = set_field("Crops(wheat: (price: 3))", &["wheat"], "price", "5").unwrap();
    assert_eq!(out, "Crops(wheat: (price: 5))");
}

#[test]
fn a_missing_field_is_added_after_the_last() {
    assert_eq!(
        set_field("(a: 1)", &[], "name", "\"x\"").unwrap(),
        "(a: 1, name: \"x\")"
    );
    assert_eq!(
        set_field("(a: 1,)", &[], "b", "2").unwrap(),
        "(a: 1, b: 2,)"
    );
    assert_eq!(set_field("()", &[], "b", "2").unwrap(), "(b: 2)");
    assert_eq!(set_field("A()", &[], "b", "2").unwrap(), "A(b: 2)");
    // A name only in a string or a comment is still missing.
    assert_eq!(
        set_field("(\n    s: \"b: 1\", // b: 1\n)", &[], "b", "2").unwrap(),
        "(\n    s: \"b: 1\", // b: 1\n    b: 2,\n)"
    );
}

/// A list's text across lines, with comments and blank lines at random.
fn lists() -> impl Strategy<Value = String> {
    let item = (
        0u32..1000,
        prop::sample::select(vec!["", " // c", " /* c */"]),
        any::<bool>(),
    );
    (
        prop::collection::vec(item, 0..6),
        any::<bool>(),
        prop::sample::select(vec!["", "        // after\n"]),
    )
        .prop_map(|(items, trailing, after)| {
            let mut text = String::from("Level(\n    // The list.\n    l: [\n");
            let n = items.len();
            for (i, (value, comment, blank)) in items.into_iter().enumerate() {
                if blank {
                    text.push('\n');
                }
                let comma = if i + 1 < n || trailing { "," } else { "" };
                let _ = writeln!(text, "        {value}{comma}{comment}");
            }
            text.push_str(after);
            text.push_str("    ],\n    other: (a: 1),\n)\n");
            text
        })
}

/// Whether every byte of `input` is in `output`, in order: nothing taken
/// out, nothing rewritten.
fn only_added(input: &str, output: &str) -> bool {
    let mut out = output.bytes();
    input.bytes().all(|b| out.any(|o| o == b))
}

proptest! {
    #[test]
    fn an_append_keeps_every_byte_and_the_output_parses(text in lists(), value in 0u32..1000) {
        let item = format!("{value}");
        let out = append_to_list(&text, &["l"], &item).unwrap();
        prop_assert!(only_added(&text, &out));
        let root = parse(&text).unwrap();
        let list = root.at(&["l"]).unwrap().container().unwrap();
        // Up to the last item, and from the closing bracket's line on, the
        // text is the input's.
        let kept = list.items().last().map_or(list.open() + 1, |i| i.span().end);
        prop_assert_eq!(&out[..kept], &text[..kept]);
        let close_line = text[..list.close()].rfind('\n').unwrap();
        prop_assert!(out.ends_with(&text[close_line + 1..]));
        ron_reads(&out);
        let new = parse(&out).unwrap();
        let last = new.at(&["l"]).unwrap().items().last().unwrap();
        prop_assert_eq!(&out[last.span()], item.as_str());
        prop_assert_eq!(new.items().len(), 2);
    }

    #[test]
    fn a_set_field_keeps_every_byte_outside_its_value(text in lists(), value in 0u32..1000, name in "[a-c]") {
        let value = format!("{value}");
        let out = set_field(&text, &["other"], &name, &value).unwrap();
        ron_reads(&out);
        let root = parse(&text).unwrap();
        let other = root.field("other").unwrap();
        match other.field(&name) {
            Some(old) => {
                let span = old.span();
                prop_assert_eq!(&out[..span.start], &text[..span.start]);
                prop_assert_eq!(&out[span.start + value.len()..], &text[span.end..]);
            }
            None => prop_assert!(only_added(&text, &out)),
        }
        let new = parse(&out).unwrap();
        let set = new.at(&["other", name.as_str()]).unwrap();
        prop_assert_eq!(&out[set.span()], value.as_str());
    }

    #[test]
    fn no_edit_panics_on_any_text(pieces in prop::collection::vec(
        prop::sample::select(vec![
            "(", ")", "[", "]", "{", "}", ",", ":", "\"", "'", "a", "l", "1", " ", "\n",
            "\r\n", "//", "/*", "*/", "r#", "#!", "é", "a:", "l:",
        ]),
        0..40,
    )) {
        let text = pieces.concat();
        let _ = parse(&text);
        if let Ok(out) = append_to_list(&text, &["l"], "1") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = append_to_list(&text, &[], "(x: 1)") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = set_field(&text, &[], "a", "2") {
            prop_assert!(parse(&out).is_ok());
        }
        if let Ok(out) = set_field(&text, &["a"], "b", "[]") {
            prop_assert!(parse(&out).is_ok());
        }
    }
}
