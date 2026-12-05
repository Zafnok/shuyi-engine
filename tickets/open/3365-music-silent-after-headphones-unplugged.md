---
id: "3365"
title: "The in-house sound's music goes on after headphones are unplugged or plugged back on Windows"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: sign-off
completed:
---

# 3365 — The in-house sound's music goes on after headphones are unplugged or plugged back on Windows

## Context

3087 was the listening check 3031 left: with headphones in a Windows machine, play the
game with `in-house-sound` on, unplug them while music plays, plug them back. It
failed. Nick, 2026-12-04, on the game at engine `0839c3e5` (game main `1d1564e4`, the
private art in): "No, still silent", silent on the speakers after unplugging and silent
on the headphones after plugging back. The same at the older pin `81ff016f`.

The engine's sound probe (`crates/app/examples/sound_probe.rs`, built at `0839c3e5`
with `sound-probe in-house-sound`) on the same machine, Realtek audio, with headphones
and speakers as two endpoints, 40 seconds each, unplugged at about 10 s and plugged back
at about 25 s:

| What played | After unplugging | After plugging back | Its `output` line |
|---|---|---|---|
| a looped effect (`Start(1, "tone_loop", 0.2)`) | heard on the speakers | heard on the headphones | `rebuilds` 2, `errors` 2, `stalls` 0, `silent_callbacks` 0, `rebuilt_because` "The stream configuration is no longer valid and must be rebuilt", the last device Headphones |
| streamed music (`Load` then `Music("music_a", 0.2)`) | heard on the speakers | **not heard** | `rebuilds` 5, `errors` 2, `stalls` 0, `silent_callbacks` 0, `rebuilt_because` "no stream", the last device Headphones, 1,768,320 frames in 3,678 callbacks; its `streams` line: `music_a.ogg` `stalled` 11,853 frames, `lowest` 0 |

So the output itself (`crates/sound-out/src/system.rs`) follows the device both ways:
it rebuilds on WASAPI's invalidation, ends on the headphones, and its callbacks run.
What goes quiet is above it. The music's feed ran empty at least once (`lowest` 0), and
after it the music was not heard again though callbacks went on. An effect, which plays
from the bank, carries on. The first suspect is the music path in
`crates/app/src/audio/in_house.rs` (`Feeding`, `Feeding::step`, which ends a feeding
when `Feeder::is_closed`) and `shuyi-sound`'s stream (`mix::stream`): whether a stream
that underruns while the output has no device, or is rebuilt (the "no stream" reopen in
between runs `Quiet`), is ended or left closed so the worker stops feeding it. In the
game it went quiet at the first unplug too, where the probe's music didn't. The game
plays more at once than the probe, and has a window. A search of the game at
`1d1564e4` (engine pin `0839c3e5`), in a checkout:
`grep -rln 'MusicCommand::\|play_music' crates/ui/src` finds music started from the
title, camp, battle, dialogue and credits screens, and camp's switches fade one track
into the next (`MusicSwitch::after_fade` in `crates/ui/src/screens/camp/music.rs`).
`grep -n 'looped: true\|ambience' assets/audio/audio.ron` finds a looped effect on the
title (`title_campfire`), the places' looped sound beds (`bed_meadow_river`, …) and an
`ambience` group. So the step that reproduces it in the game comes first, and it says
whether the looped effects went quiet there too, which the probe's didn't.

CI's `device_loss` cell (3031, [ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md))
takes one virtual endpoint away and gives the same one back, with a looped effect
(`noise_loop`): neither a move to another endpoint nor streamed music. That is why it
passed. 3350 (done) added the stall check, which doesn't fire here: callbacks run.

No earlier ticket fixed this: `tickets/done` has 3031 (the device watch) and 3350 (a
stalled stream), and neither covers a music stream across a rebuild.

## Nick input

**Sign-off:** with headphones plugged into the Windows machine, play the game built
with the new sound (the commands as 3087's completion notes give them), unplug them
while music plays, and say whether the music carries on from the speakers within about
a second; plug them back and say whether it moves there again.

## Scope

**In:**
- Reproduce it first, on Nick's machine or in CI: the probe's `output` and `streams`
  lines, and a line of them at each step (a `Tick` step in a scenario says the state
  now), so a run says *when* the music stopped, not only that it did.
- The fix, for the whole class: every streamed track (music and voices, each
  `Feeding`) goes on, or starts again from where it was, after the output loses its
  stream, runs without one (`Quiet`) or rebuilds on any device. An underrun is a gap,
  never an end.
- The guard: a test in `shuyi-sound` or `shuyi-app` that drives a stream through an
  underrun and an output rebuild with no device, and holds it to being heard after;
  and a CI cell on Windows that moves the default between two endpoints while streamed
  music plays (`tools/sound-parity/install-endpoint.ps1` gives one; a second, and a
  default switch through `IPolicyConfig`, which `wasapi.py` already reaches, give the move),
  held to the music being heard again within a second.
- If the game's silence at the first unplug has a second cause, it is fixed here too
  when it is the same class (a sound path that ends on a lost device), or written as
  its own ticket otherwise.

**Out (do not do):**
- Changing the default backend (3084).
- A device picker or exclusive mode (3031's **Out**).
- A fork of CPAL, or an upstream report (`AGENTS.md`, rule 12).

**Estimated size:** about 600 lines (code 150, tests 250, CI and the probe 150, docs 50).

## Implementation steps

1. Add a per-step `output` line to the probe (or to a `Tick` step), and two Windows
   scenarios like 3087's: a looped effect and streamed music, 40 seconds. Have Nick run
   them while unplugging, as 3087 did, and read when the music's feed ran empty and when
   it stopped. The commands and the staged folder (a corpus from
   `cargo xtask sound-parity corpus --out`, `scenarios.ron`, `probe.txt`) are in 3087's
   completion notes.
2. Find what ends the music: read `Feeding::step`, `Feeder::is_closed`, the mixer's
   `take_stream` and what it does with a stream that ran dry, and `Quiet::run` (how fast
   it pulls the mix while there is no stream). Write a unit test that fails the way the
   probe did, before the fix.
3. Fix it, for every streamed track.
4. Add the CI cell that moves the default endpoint while music streams, in
   `tools/sound-parity/scenarios.ron` and `capture.py`, as `device_loss` is.
5. Build the game with the fix (3087's notes) and have Nick listen again.

## Acceptance criteria

- [ ] A test drives a streamed track through an underrun and a rebuild with no device and holds it to being heard after; it fails on `0839c3e5`.
- [ ] CI's Windows cell moves the default endpoint while streamed music plays, and the music is heard again within a second.
- [ ] Nick unplugs headphones while the game plays with the new sound, and says the music goes on from the speakers within a second, and back on the headphones when he plugs them in; his words are in the completion notes.
- [ ] The completion notes say which operating system documentation the Windows output wasn't checked against when it was built (3031), what it says, and what works now (Nick's ask, 2026-12-04).
- [ ] Every device crate a backend is built on (CPAL now, wgpu and winit when the graphics come) has its platform facts as data: for each system, what the crate calls underneath, the vendor's documentation of it, and the guard (a test, a CI cell or a sign-off) that holds each behavior the backend relies on, pinned to the crate's version that was read. A `cargo xtask` check fails a crate in the lock whose version moved from the one read, and a guard that doesn't exist; CI runs it (Nick's ask, 2026-12-04).
- [ ] The rule that a backend is written from the system's own documentation, and not only its library's, says what to do where a library leaves a behavior open, in an ADR and the skill a backend ticket follows (Nick's ask, 2026-12-04).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the endpoint itself opened where the default device refused; a failed open retried after a while; the quiet output owing only the time with no stream.
- A check: `cargo xtask` over the platform facts.

- Unit: a streamed track across an underrun and an output rebuild.
- Integration: the Windows parity cell above.
- Manual: Nick's sign-off.

## Progress

- Step 1: the probe prints a `state` line at each step (the output's counts, the mix's
  loudest sample since the step before, the tracks fed); `unplug_effect` and
  `unplug_music` in `scenarios.ron`, 40 s with a state line each half second. A
  staged folder (`target/probe-3365`, `run.ps1`) waits for Nick's run. Found on the way:
  the quiet output owed the mix the time since the output opened, so the first loss
  pulled 64 blocks at once and ran the music's ring dry (`lowest` 0); fixed, with
  `a_quiet_output_mixes_only_the_time_with_no_stream`. A stream through that stall
  and the real `music_a.ogg` resampled to 48 kHz is heard again in a test, so the
  silence may be below the mix. Next: Nick's run, then the CI cell (step 4).
- Step 2: Nick's run (2026-12-04, the build above): the effect went silent at the
  replug, the music didn't. The state lines: at the replug the stream ended ("The
  stream configuration is no longer valid") and every open after it failed, 450 in
  14 s, callbacks stopped, the mix ran on unheard. The music's play opened at once. A
  race in opening, not the music path. Fix in progress: the open's error kept in
  `rebuilt_because`; on Windows a stream that won't open on CPAL's "default" device is
  opened on the default endpoint itself, by its id; endpoints compared by id; a
  failed open retried after 100 ms, not 30 times a second. Next: Nick's second run.
- Step 3: Nick's second run: every unplug and replug heard, both plays. CPAL's default
  device refused at each unplug and one replug with RPC_E_CHANGED_MODE ("Cannot
  change thread mode after it is set"); the endpoint itself opened at once each time.
  Nick then added three criteria (what documentation was missed, the platform facts
  as checked data, the rule in an ADR and the skill): ADR-0202,
  `tools/platform-facts.ron`, `cargo xtask check-layers`, 3366 and 3367 written.
- Step 4: the `device-move` cell (a second Scream endpoint, `capture.py --move-device`,
  the gate's cell and its budget). Next: the game built against this branch for
  Nick's sign-off, then the notes and the move to done.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
