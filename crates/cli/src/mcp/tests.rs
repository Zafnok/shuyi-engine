//! The tools the server lists, and base64.

use super::*;

#[test]
fn every_operation_and_session_tool_is_a_tool_once() {
    let listed = tools();
    let names: Vec<&str> = listed.iter().filter_map(|t| t["name"].as_str()).collect();
    for op in Op::ALL.iter().copied().chain(Op::SESSION.iter().copied()) {
        assert_eq!(
            names.iter().filter(|name| **name == op.name()).count(),
            1,
            "{}",
            op.name()
        );
    }
    assert_eq!(names.len(), Op::ALL.len() - 1 + Op::SESSION.len());
    for tool in &listed {
        let name = tool["name"].as_str().unwrap();
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{name}");
        assert_eq!(tool["inputSchema"]["type"], "object", "{name}");
        assert_eq!(tool["outputSchema"]["type"], "object", "{name}");
        let (op, session) = super::tool(name).unwrap();
        assert_eq!(op.name(), name);
        assert_eq!(
            tool["inputSchema"]["properties"]["project"].is_object(),
            takes_project(op, session) || op == Op::Start,
            "{name}"
        );
    }
    assert_eq!(super::tool("scene"), Some((Op::Scene, true)));
    assert_eq!(super::tool("bots"), None);
    assert_eq!(super::tool("playtest"), Some((Op::Playtest, false)));
    assert_eq!(super::tool("fly"), None);
}

#[test]
fn each_tool_says_what_it_does_in_its_own_words() {
    let listed = tools();
    let mut descriptions: Vec<&str> = listed
        .iter()
        .filter_map(|tool| tool["description"].as_str())
        .collect();
    assert!(descriptions.iter().all(|d| d.ends_with('.')));
    descriptions.sort_unstable();
    descriptions.dedup();
    assert_eq!(descriptions.len(), listed.len());
    assert_ne!(description(Op::Scene, false), description(Op::Scene, true));
}

#[test]
fn the_tools_that_run_the_game_or_read_its_files_take_a_project() {
    let takes: Vec<&str> = Op::ALL
        .iter()
        .copied()
        .filter(|op| takes_project(*op, false))
        .map(Op::name)
        .collect();
    assert_eq!(
        takes,
        [
            "check",
            "lint",
            "modules",
            "add",
            "run",
            "scene",
            "replay",
            "clip",
            "compare",
            "playtest",
            "autobalance",
            "import",
            "bake",
            "export"
        ]
    );
    assert!(!takes_project(Op::Scene, true));
}

#[test]
fn the_changes_tool_is_listed_and_answers_as_the_cli_does() {
    use crate::contract::changes::{self, ChangesInput};
    let changes_tool = tools().into_iter().find(|t| t["name"] == "changes");
    let description = changes_tool.unwrap()["description"].clone();
    assert!(
        description
            .as_str()
            .unwrap()
            .contains("Call it before moving the game's engine pin: its answer is the plan."),
        "{description}"
    );
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-changes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let feed = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/contract/changes/fixture.json")
        .to_string_lossy()
        .into_owned();
    let from = "b2".repeat(20);
    let call = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "changes", "arguments": { "feed": feed, "from": from } },
    });
    let game = crate::contract::fake::Fake::default();
    let mut server = server::Server::new(dir.clone(), Box::new(host::InProcess::new(&game)));
    let mut output = Vec::new();
    let line = std::io::Cursor::new(format!("{call}\n").into_bytes());
    serve(&mut server, line, &mut output).unwrap();
    let reply: Value = serde_json::from_slice(&output).unwrap();
    let input = ChangesInput {
        feed: Some(feed),
        from: Some(from),
        ..ChangesInput::default()
    };
    let cli = serde_json::to_value(changes::changes(&input, &dir)).unwrap();
    assert_eq!(reply["result"]["structuredContent"], cli, "{reply}");
    assert_eq!(cli["result"]["entries"].as_array().unwrap().len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn base64_is_the_standard_alphabet_with_padding() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"a", "YQ=="),
        (b"ab", "YWI="),
        (b"abc", "YWJj"),
        (b"abcdef", "YWJjZGVm"),
        (&[0xfb, 0xff, 0xbf][..], "+/+/"),
    ] {
        assert_eq!(base64(bytes), text);
    }
}

#[test]
fn the_server_answers_each_line_with_a_line() {
    let game = crate::contract::fake::Fake::default();
    let mut server = server::Server::new(".".into(), Box::new(host::InProcess::new(&game)));
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\
                 {\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n\
                 {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n";
    let mut output = Vec::new();
    serve(&mut server, input.as_bytes(), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    let ids: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["id"].clone())
        .collect();
    assert_eq!(ids, [json!(1), json!(2)]);
    assert!(text.ends_with('\n'));
}

#[test]
fn mcp_install_installs() {
    let dir = std::env::temp_dir().join(format!("shuyi-mcp-main-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let args = ["install".to_owned(), "--dry-run".to_owned()];
    assert_eq!(main(&args, &dir), 0);
    assert!(!dir.join(".mcp.json").exists(), "a dry run writes nothing");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn mcp_with_a_word_it_doesnt_know_prints_its_usage() {
    assert_eq!(main(&["serve".to_owned()], Path::new(".")), 2);
    assert!(usage("shuyi").contains("mcp install [--dry-run]"));
}

#[test]
fn no_tool_description_holds_a_run_of_spaces_or_a_line_break() {
    for tool in tools() {
        let name = tool["name"].as_str().unwrap();
        let description = tool["description"].as_str().unwrap();
        assert!(!description.contains("  "), "{name}: {description}");
        assert!(!description.contains('\n'), "{name}: {description}");
    }
}

/// Ticket 3462: the `new` tool's description names, in backticks, every
/// short name of the built-in template and every field of `new`'s input,
/// so a short name or a field added is never left out of it.
#[test]
fn the_new_tools_description_names_every_short_name_and_field() {
    let new = tools().into_iter().find(|t| t["name"] == "new").unwrap();
    let description = new["description"].as_str().unwrap();
    let template = crate::template::built_in().unwrap();
    let names = crate::contract::new::short_names(&template);
    assert!(names.len() >= 2, "{names:?}");
    for name in names {
        assert!(
            description.contains(&format!("`{name}`")),
            "{name}: {description}"
        );
    }
    let fields = new["inputSchema"]["properties"].as_object().unwrap();
    assert!(fields.len() >= 10, "{fields:?}");
    for field in fields.keys() {
        assert!(
            description.contains(&format!("`{field}`")),
            "{field}: {description}"
        );
    }
    // Each explained field is one of the input's: a field renamed is
    // listed under its new name, not explained under its old one.
    for field in NEW_EXPLAINED {
        assert!(fields.contains_key(field), "{field}");
    }
}

#[test]
fn the_new_tools_answer_is_the_game_made_or_with_questions_the_questions() {
    let new = tools().into_iter().find(|t| t["name"] == "new").unwrap();
    let schema = &new["outputSchema"];
    let any_of = schema["properties"]["result"]["anyOf"].as_array().unwrap();
    let refs: Vec<&str> = any_of.iter().filter_map(|r| r["$ref"].as_str()).collect();
    assert_eq!(refs, ["#/$defs/NewOutput", "#/$defs/Questions"]);
    // Every definition either schema names is there, as it was.
    let questions: Value = serde_json::from_str(&crate::contract::questions_schema().text).unwrap();
    for (name, def) in questions["$defs"].as_object().unwrap() {
        assert_eq!(&schema["$defs"][name], def, "{name}");
    }
    assert!(new["inputSchema"]["properties"]["questions"].is_object());
    let description = new["description"].as_str().unwrap();
    assert!(description.contains("from the session's folder"));
    assert!(description.contains("`questions`"));
    assert!(!description.contains("``"), "{description}");
    // The other tools' answers are their own schema's.
    let check = tools().into_iter().find(|t| t["name"] == "check").unwrap();
    let [_, output] = op_schemas(Op::Check, false);
    assert_eq!(
        check["outputSchema"],
        serde_json::from_str::<Value>(&output.text).unwrap()
    );
}
