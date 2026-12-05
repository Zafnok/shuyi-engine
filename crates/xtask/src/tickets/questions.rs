//! A ticket's `## Open questions` section: the question pass (ticket 3735).
//!
//! While a ticket has questions nobody has settled, its open file holds
//! them, one line each (a long one wraps onto indented lines):
//!
//! ```text
//! - Q<n> [<kind>] (needs Q<a>, Q<b>) <question> | default: <answer> | <state>
//! ```
//!
//! The kind is `fact`, `technical`, `product` or `look`; `(needs …)` is
//! optional; the state is `open`, `held: <why>`, `settled by doc: <ref>`,
//! `settled by agent: <where it is written>` or `settled by nick:
//! <decisions.md heading>`. The lint holds the rules a model would skip
//! (`tickets/README.md`, *Open questions*): the agent never settles a
//! product question, a doc that settles one is cited, an open product
//! question makes the ticket wait on Nick (`nick_input: decision`), a
//! `needs` names a question of the section and goes round no loop, and a
//! done ticket has no section. A section whose every line is settled
//! warns: its answers are folded into the ticket and it is deleted.

use std::collections::{HashMap, HashSet};

use super::Folder;

/// The section's heading's words, compared without case.
const HEADING: &str = "open questions";

/// What a question asks about, and so who may settle it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The repository, the docs or the game can answer it: looked up.
    Fact,
    /// The agent's to decide (`AGENTS.md`, *Who decides what*).
    Technical,
    /// Nick's, through the `ask-nick` skill; never the agent's.
    Product,
    /// How something looks or feels: asked with a picture, not in words.
    Look,
}

impl Kind {
    fn parse(word: &str) -> Option<Self> {
        match word {
            "fact" => Some(Self::Fact),
            "technical" => Some(Self::Technical),
            "product" => Some(Self::Product),
            "look" => Some(Self::Look),
            _ => None,
        }
    }
}

/// Where a question stands.
#[derive(Debug, PartialEq, Eq)]
enum State {
    Open,
    /// Waiting, with why: a parent not settled, a hands-off run.
    Held,
    /// A document answers it; the text after the colon cites it.
    ByDoc(String),
    /// The agent decided it, written where the text says.
    ByAgent,
    /// Nick answered it; the text names the heading in `docs/decisions.md`.
    ByNick(String),
}

impl State {
    const fn is_settled(&self) -> bool {
        matches!(self, Self::ByDoc(_) | Self::ByAgent | Self::ByNick(_))
    }
}

/// One question of the section.
#[derive(Debug)]
struct Question {
    /// Its first line in the file.
    line: usize,
    /// The number after the `Q`.
    id: u32,
    kind: Kind,
    /// The questions it needs settled first.
    needs: Vec<u32>,
    state: State,
}

/// The section's logical lines, each with its first line in the file: a
/// line and the more indented lines after it, joined with a space. `None`
/// when the body has no section. A heading inside a fenced block is
/// quoted, not a section. `first_line` is the body's first line.
fn section(body: &str, first_line: usize) -> Option<(usize, Vec<(usize, String)>)> {
    let mut fence: Option<(char, usize)> = None;
    let mut heading = None;
    let mut lines: Vec<(usize, String)> = Vec::new();
    for (n, line) in body.lines().enumerate() {
        fence = next_fence(fence, line);
        let fenced = fence.is_some();
        if heading.is_none() {
            if !fenced && is_heading(line) {
                heading = Some(first_line + n);
            }
            continue;
        }
        if !fenced && line.starts_with("## ") {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        match lines.last_mut() {
            Some((_, last)) if line.starts_with([' ', '\t']) => {
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => lines.push((first_line + n, line.trim().to_string())),
        }
    }
    heading.map(|at| (at, lines))
}

/// Whether `line` is an `## Open questions` heading as Markdown reads one:
/// indented three spaces at most, any case, any run of spaces between its
/// words, and optional closing `#`s.
fn is_heading(line: &str) -> bool {
    let text = line.trim_start_matches(' ');
    if line.len() - text.len() > 3 {
        return false;
    }
    let Some(rest) = text.strip_prefix("##") else {
        return false;
    };
    if !rest.starts_with([' ', '\t']) {
        return false;
    }
    let rest = rest.trim();
    // Closing `#`s count only after a space: `## Open questions #` is the
    // heading, `## Open questions#` a heading of other words.
    let kept = rest.trim_end_matches('#');
    let rest = if kept.len() < rest.len() && (kept.is_empty() || kept.ends_with([' ', '\t'])) {
        kept
    } else {
        rest
    };
    let words: Vec<&str> = rest.split_whitespace().collect();
    words.join(" ").eq_ignore_ascii_case(HEADING)
}

/// The line of each `## Open questions` heading outside a fenced block.
fn headings(body: &str, first_line: usize) -> Vec<usize> {
    let mut fence = None;
    let mut found = Vec::new();
    for (n, line) in body.lines().enumerate() {
        fence = next_fence(fence, line);
        if fence.is_none() && is_heading(line) {
            found.push(first_line + n);
        }
    }
    found
}

/// The fence open after `line`, given the one open before it: a run of
/// three or more `` ` `` or `~` opens one, and only a run of the same
/// character, at least as long, with nothing after it, closes it, as
/// Markdown reads them: indented three spaces at most, and a backtick
/// fence's info string holds no backtick (that line is inline code). The
/// closing line itself counts as outside.
fn next_fence(open: Option<(char, usize)>, line: &str) -> Option<(char, usize)> {
    let text = line.trim_start_matches(' ');
    if line.len() - text.len() > 3 {
        return open;
    }
    let Some(marker) = text.chars().next().filter(|c| matches!(c, '`' | '~')) else {
        return open;
    };
    let run = text.chars().take_while(|&c| c == marker).count();
    if run < 3 {
        return open;
    }
    match open {
        None if marker == '`' && text[run..].contains('`') => None,
        None => Some((marker, run)),
        Some((c, len)) if c == marker && run >= len && text[run..].trim().is_empty() => None,
        Some(_) => open,
    }
}

/// The shape every line of the section has, for the messages.
const SHAPE: &str = "`- Q<n> [fact|technical|product|look] (needs Q<a>, …) <question> | default: \
                     <answer> | <state>`";

/// The states a line may end with, for the messages.
const STATES: &str = "`open`, `held: <why>`, `settled by doc: <ref>`, `settled by agent: <where>` \
                      or `settled by nick: <decisions.md heading>`";

/// A question id, `Q` and digits.
fn question_id(word: &str) -> Option<u32> {
    let digits = word.strip_prefix('Q')?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Reads one logical line of the section, or says what is wrong with it.
fn parse_line(line: usize, text: &str) -> Result<Question, String> {
    let shape = || format!("line {line}: a question is one line, {SHAPE}");
    let rest = text.strip_prefix("- ").ok_or_else(shape)?;
    let (id_word, rest) = rest.split_once(' ').ok_or_else(shape)?;
    let id = question_id(id_word).ok_or_else(shape)?;
    let rest = rest.trim_start();
    let (kind_word, rest) = rest
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .ok_or_else(shape)?;
    let kind = Kind::parse(kind_word.trim()).ok_or_else(|| {
        format!(
            "line {line}: Q{id}'s kind `{kind_word}` is none of `fact`, `technical`, `product`, \
             `look`"
        )
    })?;
    let mut rest = rest.trim_start();
    let mut needs = Vec::new();
    if let Some(inside) = rest.strip_prefix("(needs ") {
        let (list, after) = inside.split_once(')').ok_or_else(shape)?;
        for word in list.split(',').map(str::trim) {
            needs.push(question_id(word).ok_or_else(|| {
                format!("line {line}: Q{id}'s `needs` reads `{word}`, not a question id `Q<n>`")
            })?);
        }
        rest = after.trim_start();
    }
    let (question, rest) = rest.split_once("| default:").ok_or_else(|| {
        format!("line {line}: Q{id} has no `| default: <answer>`, the answer it suggests: {SHAPE}")
    })?;
    if question.trim().is_empty() {
        return Err(format!("line {line}: Q{id} asks nothing: {SHAPE}"));
    }
    let (default, state) = rest.rsplit_once(" | ").ok_or_else(|| {
        format!("line {line}: Q{id} has no state after its default: one of {STATES}")
    })?;
    if default.trim().is_empty() {
        return Err(format!("line {line}: Q{id}'s default is empty"));
    }
    let state = parse_state(state.trim()).ok_or_else(|| {
        format!(
            "line {line}: Q{id}'s state `{}` is none of {STATES}, each with its text",
            state.trim()
        )
    })?;
    Ok(Question {
        line,
        id,
        kind,
        needs,
        state,
    })
}

/// A state, with the text each but `open` must carry.
fn parse_state(text: &str) -> Option<State> {
    if text == "open" {
        return Some(State::Open);
    }
    let (what, said) = text.split_once(':')?;
    let said = said.trim();
    if said.is_empty() {
        return None;
    }
    match what.trim() {
        "held" => Some(State::Held),
        "settled by doc" => Some(State::ByDoc(said.to_string())),
        "settled by agent" => Some(State::ByAgent),
        "settled by nick" => Some(State::ByNick(said.to_string())),
        _ => None,
    }
}

/// Whether `text` cites a place a reader can open: a file with its line
/// (`crates/core/src/lib.rs:42`, `…#L42`), an ADR (`ADR-0187`), a
/// decision (`docs/decisions.md#…`, or `decisions.md` and its date), or a
/// ticket (`3712`, `game#1131`).
fn names_a_ref(text: &str) -> bool {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '`')
        .map(|w| w.trim_matches(|c: char| matches!(c, '(' | ')' | '.' | '*' | '"' | '\'')))
        .filter(|w| !w.is_empty())
        .collect();
    let a_decision = text.contains("decisions.md") && words.iter().any(|w| is_date(w));
    a_decision
        || words
            .iter()
            .any(|w| is_adr(w) || is_ticket(w) || is_path_with_line(w) || is_decision_anchor(w))
}

fn all_digits(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_adr(word: &str) -> bool {
    word.strip_prefix("ADR-").is_some_and(|n| all_digits(n, 4))
}

fn is_ticket(word: &str) -> bool {
    all_digits(word, 4) || word.strip_prefix("game#").is_some_and(|n| all_digits(n, 4))
}

/// `YYYY-MM-DD`, with a colon after it as a heading has.
fn is_date(word: &str) -> bool {
    let word = word.trim_end_matches(':');
    let parts: Vec<&str> = word.split('-').collect();
    matches!(parts.as_slice(), [y, m, d] if all_digits(y, 4) && all_digits(m, 2) && all_digits(d, 2))
}

/// `path:42`, `path:42-50` or `path#L42`, whose path has a `.` or a `/`.
fn is_path_with_line(word: &str) -> bool {
    let a_line = |(path, line): (&str, &str)| {
        let line = line.split('-').next().unwrap_or(line);
        !line.is_empty()
            && line.bytes().all(|b| b.is_ascii_digit())
            && (path.contains('.') || path.contains('/'))
    };
    word.rsplit_once(':').is_some_and(a_line) || word.rsplit_once("#L").is_some_and(a_line)
}

fn is_decision_anchor(word: &str) -> bool {
    word.split_once("decisions.md#")
        .is_some_and(|(_, anchor)| !anchor.is_empty())
}

/// The questions whose `needs` lead back to themselves through another
/// question: each member of a strongly connected group of two or more,
/// by Tarjan's algorithm, so a section of `n` questions costs `O(n + e)`
/// whatever its shape. A question that needs itself is left to its own
/// message (`check_question`).
fn loops(questions: &[Question]) -> Vec<u32> {
    struct Walk<'a> {
        needs: HashMap<u32, &'a [u32]>,
        index: HashMap<u32, usize>,
        low: HashMap<u32, usize>,
        stack: Vec<u32>,
        on_stack: HashSet<u32>,
        found: Vec<u32>,
    }
    impl Walk<'_> {
        fn visit(&mut self, at: u32) {
            let n = self.index.len();
            self.index.insert(at, n);
            self.low.insert(at, n);
            self.stack.push(at);
            self.on_stack.insert(at);
            let edges = self.needs.get(&at).copied().unwrap_or_default();
            for &to in edges {
                if !self.needs.contains_key(&to) {
                    continue;
                }
                if !self.index.contains_key(&to) {
                    self.visit(to);
                    let low = self.low[&at].min(self.low[&to]);
                    self.low.insert(at, low);
                } else if self.on_stack.contains(&to) {
                    let low = self.low[&at].min(self.index[&to]);
                    self.low.insert(at, low);
                }
            }
            if self.low[&at] == self.index[&at] {
                let mut group = Vec::new();
                while let Some(member) = self.stack.pop() {
                    self.on_stack.remove(&member);
                    group.push(member);
                    if member == at {
                        break;
                    }
                }
                if group.len() > 1 {
                    self.found.extend(group);
                }
            }
        }
    }
    let mut walk = Walk {
        needs: questions
            .iter()
            .map(|q| (q.id, q.needs.as_slice()))
            .collect(),
        index: HashMap::new(),
        low: HashMap::new(),
        stack: Vec::new(),
        on_stack: HashSet::new(),
        found: Vec::new(),
    };
    for q in questions {
        if !walk.index.contains_key(&q.id) {
            walk.visit(q.id);
        }
    }
    let mut found = walk.found;
    found.sort_unstable();
    found.dedup();
    found
}

/// Whether a `settled by nick:` text names a heading of
/// `docs/decisions.md`: its anchor (`docs/decisions.md#…`, not empty), or
/// its date and at least one word of its title (`2026-12-03: which …`).
fn names_a_decision(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .iter()
        .any(|w| is_decision_anchor(w.trim_matches('`')))
        || words
            .iter()
            .position(|w| is_date(w))
            .is_some_and(|at| words.len() > at + 1)
}

/// The errors and warnings of a ticket's `## Open questions` section.
/// `nick_input` is its frontmatter's; `first_line` is the body's first
/// line in the file.
pub(super) fn check(
    folder: Folder,
    nick_input: Option<&str>,
    body: &str,
    first_line: usize,
) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let Some((heading, lines)) = section(body, first_line) else {
        return (errors, warnings);
    };
    if folder == Folder::Done {
        errors.push(format!(
            "line {heading}: a done ticket has no `## Open questions`: fold each answer into the \
             ticket and delete the section (`tickets/README.md`, *Open questions*)"
        ));
        return (errors, warnings);
    }
    for again in headings(body, first_line).into_iter().skip(1) {
        errors.push(format!(
            "line {again}: a second `## Open questions`: a ticket has one, so move its lines \
             under the first, at line {heading}"
        ));
    }
    let mut questions = Vec::new();
    for (line, text) in &lines {
        match parse_line(*line, text) {
            Ok(q) => questions.push(q),
            Err(e) => errors.push(e),
        }
    }
    let mut seen = HashSet::new();
    for q in &questions {
        if !seen.insert(q.id) {
            errors.push(format!(
                "line {}: Q{} is in the section twice",
                q.line, q.id
            ));
        }
    }
    let ids: HashSet<u32> = questions.iter().map(|q| q.id).collect();
    for q in &questions {
        errors.extend(check_question(q, &ids, nick_input));
    }
    for id in loops(&questions) {
        if let Some(q) = questions.iter().find(|q| q.id == id) {
            errors.push(format!(
                "line {}: Q{id}'s `needs` lead back to Q{id}: a question can't wait on itself",
                q.line
            ));
        }
    }
    if errors.is_empty() && questions.iter().all(|q| q.state.is_settled()) {
        warnings.push(format!(
            "line {heading}: every open question is settled: fold the answers into the ticket \
             and delete `## Open questions`"
        ));
    }
    (errors, warnings)
}

/// The errors of one parsed question, against the section's ids and the
/// ticket's `nick_input`.
fn check_question(q: &Question, ids: &HashSet<u32>, nick_input: Option<&str>) -> Vec<String> {
    let (line, id) = (q.line, q.id);
    let mut errors = Vec::new();
    for need in &q.needs {
        if *need == id {
            errors.push(format!("line {line}: Q{id} needs itself"));
        } else if !ids.contains(need) {
            errors.push(format!(
                "line {line}: Q{id} needs Q{need}, which isn't in the section"
            ));
        }
    }
    match &q.state {
        State::ByAgent if q.kind == Kind::Product => errors.push(format!(
            "line {line}: Q{id} is a product question, and only Nick settles one: ask it with \
             the `ask-nick` skill, then write `settled by nick: <decisions.md heading>`"
        )),
        State::ByDoc(cited) if !names_a_ref(cited) => errors.push(format!(
            "line {line}: Q{id} is settled by a doc that `{cited}` doesn't cite: name a file \
             with its line (`path:42`), an ADR (`ADR-NNNN`), a heading of \
             `docs/decisions.md`, or a ticket"
        )),
        State::ByNick(heading) if !names_a_decision(heading) => {
            errors.push(format!(
                "line {line}: Q{id} is settled by Nick, so `docs/decisions.md` holds his answer: \
                 name its heading (`2026-12-03: …` or `docs/decisions.md#…`), not `{heading}`"
            ));
        }
        State::Open | State::Held if q.kind == Kind::Product && nick_input != Some("decision") => {
            errors.push(format!(
                "line {line}: Q{id} is a product question not yet settled, so the ticket waits \
                 on Nick: set `nick_input: decision` (the `ask-nick` skill)"
            ));
        }
        _ => {}
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The errors and warnings of an open ticket whose body is `section`
    /// under the heading, at `nick_input: none`.
    fn lint(lines: &str) -> (Vec<String>, Vec<String>) {
        lint_as(Folder::Open, "none", lines)
    }

    fn lint_as(folder: Folder, nick_input: &str, lines: &str) -> (Vec<String>, Vec<String>) {
        let body = format!("# 9999 — x\n\n## Open questions\n\n{lines}\n## Scope\n\nText.\n");
        check(folder, Some(nick_input), &body, 1)
    }

    const GOOD: &str = "\
- Q1 [fact] Which crate holds the lint? | default: xtask | open
- Q2 [technical] (needs Q1) One module or two? | default: one, beside `criteria.rs` |
  open
- Q3 [fact] Where is the routing table? | default: ADR-0187 | settled by doc: ADR-0187 §5
- Q4 [technical] (needs Q2, Q3) A warning or an error? | default: an error | settled by
  agent: the ticket's Scope
";

    #[test]
    fn a_well_formed_section_with_open_fact_and_technical_lines_passes() {
        let (errors, warnings) = lint(GOOD);
        assert_eq!(errors, Vec::<String>::new());
        assert_eq!(warnings, Vec::<String>::new());
    }

    #[test]
    fn a_body_without_the_section_or_with_it_quoted_has_nothing_to_say() {
        assert_eq!(
            check(Folder::Done, None, "# x\n\n## Scope\n", 1),
            (vec![], vec![])
        );
        for quoted in [
            "# x\n\n```text\n## Open questions\n- nonsense\n```\n",
            "# x\n\n~~~\n## Open questions\n- nonsense\n~~~\n",
            // A shorter or other run inside a fence doesn't close it.
            "# x\n\n````\n```\n## Open questions\n~~~\n````\n",
        ] {
            assert_eq!(
                check(Folder::Done, None, quoted, 1),
                (vec![], vec![]),
                "{quoted}"
            );
        }
        // After the fence closes, the heading is read again.
        let after = "# x\n\n~~~\n~~~\n## Open questions\n";
        assert_eq!(check(Folder::Done, None, after, 1).0.len(), 1);
        // A run indented four spaces is text in the fence, not its end.
        let indented = "# x\n\n~~~\n    ~~~\n## Open questions\n~~~\n";
        assert_eq!(check(Folder::Done, None, indented, 1), (vec![], vec![]));
        // A line of inline code opens no fence, so the heading is read.
        let inline = "# x\n\n```text```\n## Open questions\n";
        assert_eq!(check(Folder::Done, None, inline, 1).0.len(), 1);
        let info = "# x\n\n```text\n## Open questions\n```\n";
        assert_eq!(check(Folder::Done, None, info, 1), (vec![], vec![]));
    }

    #[test]
    fn a_product_line_settled_by_agent_fails() {
        let (errors, _) =
            lint("- Q1 [product] Which name? | default: Shuyi | settled by agent: the Scope\n");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("only Nick settles one"), "{errors:?}");
        assert!(errors[0].starts_with("line 5:"), "{errors:?}");
    }

    #[test]
    fn a_line_settled_by_doc_must_cite_a_place() {
        let (errors, _) =
            lint("- Q1 [fact] Which crate? | default: xtask | settled by doc: the docs say so\n");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("doesn't cite"), "{errors:?}");
        for cited in [
            "crates/xtask/src/tickets.rs:205",
            "crates/xtask/src/tickets.rs:205-230",
            "tickets/README.md#L85",
            "ADR-0187 §5",
            "`docs/decisions.md#2026-12-03-which-of-others-agent-habits`",
            "docs/decisions.md, 2026-12-03: which of others' agent habits",
            "ticket 3712",
            "game#1131",
        ] {
            let (errors, _) = lint(&format!(
                "- Q1 [fact] Which crate? | default: xtask | settled by doc: {cited}\n"
            ));
            assert_eq!(errors, Vec::<String>::new(), "{cited}");
        }
    }

    #[test]
    fn an_open_product_line_needs_the_ticket_to_wait_on_nick() {
        let product = "- Q1 [product] Which name? | default: Shuyi | open\n";
        let (errors, _) = lint(product);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("nick_input: decision"), "{errors:?}");
        let held = "- Q1 [product] Which name? | default: Shuyi | held: a hands-off run\n";
        assert_eq!(lint(held).0.len(), 1);
        assert_eq!(
            lint_as(Folder::Open, "decision", product).0,
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_product_line_settled_by_nick_names_his_decision() {
        let named = "- Q1 [product] Which name? | default: Shuyi | settled by nick: 2026-12-03: \
                     which of others' agent habits\n";
        assert_eq!(lint(named).0, Vec::<String>::new());
        let anchored = "- Q1 [product] Which name? | default: Shuyi | settled by nick: \
                        `docs/decisions.md#2026-12-03-which-of-others-agent-habits`\n";
        assert_eq!(lint(anchored).0, Vec::<String>::new());
        for unnamed in [
            "he said yes",
            "docs/decisions.md#",
            "2026-12-03:",
            "2026-12-03",
        ] {
            let (errors, _) = lint(&format!(
                "- Q1 [product] Which name? | default: Shuyi | settled by nick: {unnamed}\n"
            ));
            assert_eq!(errors.len(), 1, "{unnamed}: {errors:?}");
            assert!(errors[0].contains("docs/decisions.md"), "{errors:?}");
        }
    }

    #[test]
    fn the_section_in_a_done_ticket_fails() {
        let (errors, _) = lint_as(Folder::Done, "none", GOOD);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("line 3: a done ticket"), "{errors:?}");
    }

    #[test]
    fn a_needs_id_not_in_the_section_fails_and_so_does_a_loop() {
        let (errors, _) = lint("- Q1 [fact] (needs Q7) Which crate? | default: xtask | open\n");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("needs Q7, which isn't"), "{errors:?}");
        let (errors, _) = lint("- Q1 [fact] (needs Q1) Which crate? | default: xtask | open\n");
        assert!(errors[0].contains("needs itself"), "{errors:?}");
        let (errors, _) = lint(
            "- Q1 [fact] (needs Q3) A? | default: a | open\n\
             - Q2 [fact] (needs Q1) B? | default: b | open\n\
             - Q3 [fact] (needs Q2) C? | default: c | open\n\
             - Q4 [fact] (needs Q3) D? | default: d | open\n",
        );
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors.iter().all(|e| e.contains("lead back")), "{errors:?}");
    }

    #[test]
    fn a_dense_tree_without_a_loop_is_checked_at_once() {
        // Each question needs every later one: a walk of every path would
        // take billions of steps and never end here; the check visits each
        // edge once.
        let lines: Vec<String> = (1..=60)
            .map(|id| {
                let needs: Vec<String> = (id + 1..=60).map(|n| format!("Q{n}")).collect();
                let needs = if needs.is_empty() {
                    String::new()
                } else {
                    format!("(needs {}) ", needs.join(", "))
                };
                format!("- Q{id} [fact] {needs}A? | default: a | open")
            })
            .collect();
        let lines = lines.join("\n") + "\n";
        let (errors, _) = lint(&lines);
        assert_eq!(errors, Vec::<String>::new());
    }

    #[test]
    fn each_malformed_line_fails_naming_its_line() {
        for (line, want) in [
            ("Q1 [fact] A? | default: a | open", "a question is one line"),
            (
                "- Question 1 [fact] A? | default: a | open",
                "a question is one line",
            ),
            ("- Q1 fact A? | default: a | open", "a question is one line"),
            ("- Q1 [guess] A? | default: a | open", "is none of `fact`"),
            (
                "- Q1 [fact] (needs 2) A? | default: a | open",
                "not a question id",
            ),
            ("- Q1 [fact] A? | open", "no `| default:"),
            ("- Q1 [fact]  | default: a | open", "asks nothing"),
            ("- Q1 [fact] A? | default: a", "no state"),
            ("- Q1 [fact] A? | default:  | open", "default is empty"),
            ("- Q1 [fact] A? | default: a | maybe", "is none of `open`"),
            ("- Q1 [fact] A? | default: a | held:", "is none of `open`"),
            (
                "- Q1 [fact] A? | default: a | settled by guess: b",
                "is none of `open`",
            ),
        ] {
            let (errors, _) = lint(&format!("{line}\n"));
            assert_eq!(errors.len(), 1, "{line}: {errors:?}");
            assert!(errors[0].starts_with("line 5:"), "{line}: {errors:?}");
            assert!(errors[0].contains(want), "{line}: {errors:?}");
        }
    }

    #[test]
    fn a_second_section_fails_so_no_question_hides_in_it() {
        let body = "# x\n\n## Open questions\n\n- Q1 [fact] A? | default: a | open\n\n\
                    ## Scope\n\n## Open questions\n\n\
                    - Q2 [product] B? | default: b | open\n";
        for second in [
            "## Open questions",
            "## Open questions ##",
            "  ##   open   QUESTIONS #",
        ] {
            let body = body.replace(
                "## Scope\n\n## Open questions",
                &format!("## Scope\n\n{second}"),
            );
            let (errors, _) = check(Folder::Open, Some("none"), &body, 1);
            assert_eq!(errors.len(), 1, "{second}: {errors:?}");
            assert!(
                errors[0].starts_with("line 9: a second `## Open questions`"),
                "{second}: {errors:?}"
            );
        }
    }

    #[test]
    fn the_heading_is_read_as_markdown_reads_it() {
        for heading in [
            "## Open questions",
            "## open questions ##",
            "   ## Open  questions",
            "##\tOpen questions",
        ] {
            assert!(is_heading(heading), "{heading}");
        }
        for not in [
            "### Open questions",
            "    ## Open questions",
            "##Open questions",
            "## Open questions#",
            "## Open questions later",
        ] {
            assert!(!is_heading(not), "{not}");
        }
    }

    #[test]
    fn a_question_twice_fails() {
        let (errors, _) =
            lint("- Q1 [fact] A? | default: a | open\n- Q1 [fact] B? | default: b | open\n");
        assert_eq!(
            errors,
            vec!["line 6: Q1 is in the section twice".to_string()]
        );
    }

    #[test]
    fn a_section_all_settled_warns_to_fold_it_in() {
        let (errors, warnings) =
            lint("- Q1 [fact] Which crate? | default: xtask | settled by doc: ADR-0032\n");
        assert_eq!(errors, Vec::<String>::new());
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("fold the answers"), "{warnings:?}");
    }

    #[test]
    fn a_wrapped_line_counts_from_its_first_line() {
        let (errors, _) = lint("- Q1 [product] Which\n  name? | default: Shuyi | open\n");
        assert!(errors[0].starts_with("line 5:"), "{errors:?}");
    }
}
