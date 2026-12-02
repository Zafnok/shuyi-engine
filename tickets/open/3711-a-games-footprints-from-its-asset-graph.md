---
id: "3711"
title: "shuyi work footprint maps a game's items and diffs to asset kinds, registries and the goldens that read them, so two items on one image atlas never run together"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3709"]
nick_input: none
completed:
---

# 3711 — A game's footprints from its asset graph

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*),
as amended on 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*), shape this ticket, and where its
text below says otherwise they win:

- **The studio is for games first, and its layers serve the engine
  too** (amended 2026-12-02). It is for every game made with Shuyi, and
  Nick tries it first on Visions of Shuyi's work; where a game's need and
  the engine's pull apart, the game's wins. The decision lists which
  layers serve the engine's own tickets.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

Nick's example: two tickets that mention sprites almost certainly
conflict. In the engine's history the word "sprite" carried 4.8 times
the base conflict rate (13 pairs: a small sample). A game's shared files
are its strings table (`crates/game/files/en.ron` in the template), its
keymap (`keymap.ron`), its palette (`palette.ron`), its sound list
(`audio.ron`), its image atlases and tilesets (binary: no text merge
exists) and its rules crate (a rules change moves every golden replay).
No asset kind is called a sprite sheet: the image-like kinds are
`atlas`, `tileset`, `picture_set` and `image` (`crates/assets/src/`),
with flipbooks planned (2248). The engine knows each as a typed asset.
A coding tool outside an engine lacks this; Roblox's and Unity's
assistants read their own engines' data models, and none of the
products found uses it to schedule work. That use is Shuyi's to build,
not an advantage it has today.

A game's text words are matched as 3568 does (the lift words); the
asset graph then names the atlas, so the reason is concrete.

**Either order with 3730:** if 3730 is done, add a game's item's
footprint to its addressing, so a run hears an intent on an atlas its
item will pack into; if not, nothing to do (3730 reads the footprints).

## Nick input

None.

## Scope

**In:**
- A vocabulary shipped with the engine (`crates/cli/src/work/vocabulary.ron`):
  words and extensions to resources ("sprite", "sprite sheet",
  "animation", "tile", `.aseprite`, `.png` → the image kinds the format
  registry lists and the atlas or tileset that packs them; "keymap",
  "rebind", "controls" → `registry:keymap`; "balance", "damage", "spawn
  rate" → `rules`), extended by the game's optional `work/resources.ron`.
  A game never hand-writes its asset resources: the asset graph is the
  one source (ADR-0187 §3). A word the game has no asset for yet (no
  atlas exists) still holds the pair apart on a `kind:` resource
  (`kind:image`), with the reason "both add images; the atlas they will
  share does not exist yet".
- `shuyi work footprint <item>|--diff <rev>` for a game: path → asset
  kind through the format registry of `shuyi-assets`, registry keys
  (strings ids, keymap actions), dependents (goldens and replays that
  read them, as `golden:` resources such as `golden:replays`). Binary
  assets (`binary:<path>`) and the atlases that pack them, the palette,
  the keymap (`registry:keymap`) and the rules crate (`rules`) are
  `Exclusive`; the strings table (`registry:strings`) `Append`
  (ADR-0187 §3). A new image of its own in its own file is a `binary:`
  resource no other item writes, so it holds nothing apart until an
  atlas packs it.
- A keymap change also runs the duplicate-binding check.

**Out (do not do):**
- Splitting a game's registries into one file per entry: a breaking
  change for the game, its own ticket after this one proves which split
  matters.

**Estimated size:** about 1,200 lines (code 550, tests 450, docs 200).

**Split:** past 1,000 lines, split off `--diff` into a new ticket.

## Implementation steps

1. The vocabulary and its loader.
2. Path to asset kind and dependents, from the asset graph the CLI loads.
3. Exclusive kinds; the keymap check.
4. Skills (`shuyi-conduct`), book.

## Acceptance criteria

- [ ] Two items, one saying "hero animation" and one "new enemy sprite",
      in a game with one atlas, are apart, the reason naming the atlas.
- [ ] The same two items in a game with no atlas are apart, the reason
      saying both add images.
- [ ] Two items touching different strings screens are together.
- [ ] Any two items writing the rules crate are apart.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the vocabulary; each acceptance case on a template game.

## Completion notes
