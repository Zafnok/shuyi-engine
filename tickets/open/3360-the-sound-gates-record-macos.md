---
id: "3360"
title: "The sound gates record macOS: both backends through Shuyi Loopback, calibrated, and port-ready macos"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3348"]
nick_input: none
completed:
---

# 3360 — The sound gates record macOS

## Context

2573's rule ([ADR-0067](../../docs/adr/0067-sound-parity-is-judged-from-a-real-sink-against-expected-signals.md))
is that a port's new sound output can't support a parity claim until its real output
is recorded and judged. 3348 found the route on a hosted `macos-15` runner
([ADR-0179](../../docs/adr/0179-macos-sound-evidence-a-loopback-device-of-our-own-on-the-runner.md)):
neither of the runner's devices gives back what it plays, and a Core Audio tap
low-passes what it taps, so CI installs **Shuyi Loopback**, an Audio Server plug-in of
ours (`tools/sound-parity/loopback/`, `install-loopback.sh`), whose input is what its
output was given at 44,100 Hz. `mac-record.m` records that input, `capture.py`'s
`DeviceRecorder` reads it, and `loopback_test.py` proves in CI's `sound-parity-macos`
job that a known signal comes back sample for sample. 3348 split there, as its ticket
said to past 1,000 lines: the harness's `macos` platform is this ticket. `macos` is
still `Blocked` in `tools/sound-parity/budget.ron`, naming this ticket, and
`cargo xtask sound-parity port-ready macos` refuses. 3084 can't make the in-house
backend macOS's default until it passes.

**What is written already.** A split keeps finished work (3554), so the branch
`stack/3360-the-sound-gates-record-macos`, stacked on 3348's, holds, unchanged from the run below, a
`macos` mode of `capture.py` with a `Mac` player that reads the probe's CPU
and peak memory from outside (`proc_pid_rusage` with `RUSAGE_INFO_V4`, its times made
nanoseconds with `mach_timebase_info`, as Windows' are read with
`QueryProcessCycleTime`), and one loop shared by `native`, `windows` and `macos`
(`write_backends`). 3348's scratch run 46377844321 (commit 12d83567) recorded both probes
through the loopback, and the gate, run on them by hand with `budget.ron` marking
macOS recorded and Linux's limits borrowed, passed 94 of their 119 cells:

- **quad-snd (`macos`):** every scenario, repeat and fault cell it holds to passed,
  but `ogg_44k`, whose oracle that run lacked (`oggdec` is CI's Linux job's). Three
  timings were `inconclusive` on Linux's spreads (CPU 0.345, WAV decode 0.194, file
  reads 1.191), and `decoder-speed:wav` too (ratio 0.443, spread 0.059): limits of
  macOS's own are this ticket's.
- **In-house (`macos-in-house`):** every scenario but `ogg_48k` passed. `ogg_48k`
  (its 1 kHz and 500 Hz levels 0.386 and 0.242 against 0.5 over 650 to 1,350 ms, and
  `repeat:ogg_48k` 1.161 dB apart) and both `underruns` cells failed on the feeder:
  `music_a.ogg` and `music_b.ogg` stalled 512 to 1,024 frames in most timed plays
  (3,072 and 4,352 frames over the perf pairs), with no gap and the output's buffer
  never dry. That is 3320's handoff below, measured.
- The loopback's I/O overloaded, with a jump of 680 to 2,776 frames, in 6 of the run's
  recordings, each refused and made again (`whole`), none three times.

**From 3032 (done):** 3320's per-track stall counts hold macOS once it records: no
stalled frame in its calibration runs (the probe's `streams` line, `stalled_frames`
in a timing's metrics, which fail both `underruns` cells), and the `sound-feed`
thread either raised without rights a player lacks or its ring sized to the measured
margin (`lowest_margin`). `shuyi_sound_out::raise_worker` says false on macOS; an
app's main thread there already runs at the user-interactive QoS class, so "above the
game" would need more than a QoS class (a Mach time-constraint policy, which the
output's own thread already has). On Linux the ring was enough: in CI run 46301060422
it never held fewer than 3,328 of its 4,096 frames.

## Nick input

None.

## Scope

**In:**
- `capture.py macos --recorder BIN --probe BIN --new-probe BIN --set-device`, with
  `--only` and `--perf-only`, recording `macos` (quad-snd) and `macos-in-house` as the
  other systems do, the probe's CPU and memory read from outside it. `--set-device`
  makes the loopback the default output (`mac-record use`).
- `sound-parity-macos` records both backends after `loopback_test.py`, measures noisy
  timings again as `sound-parity-windows` does, and uploads `sound-parity-macos`.
  `sound-parity` needs it, downloads it, uploads the `macos` folders with its own, and
  its port-ready step checks `macos` and `macos-in-house` with the rest: the step that
  expected `macos` to fail goes. Its failure message names the job that recorded a
  failed cell, for macOS as for Windows. `tools/flaky.ron`'s `recorded` list names
  `sound-parity / sound-parity-macos` for the `macos` platforms.
- `budget.ron`: `macos` `Captured` and `macos-in-house` `NewBackend`, with
  `performance` rows for both, `decoders` and `mixer` rows for `macos`, and an
  `old_new` row for `macos-in-house`, each limit from 20 `calibrate.yml` runs
  (`gh workflow run calibrate.yml --ref <branch> -f job=sound-parity -f count=20`) by
  the file's rule and named beside it; `version` raised.
- 3320's stall counts held, as the *From 3032* note says.
- `--take-device` if a device can be taken away. Shuyi Loopback can't be without
  starting the sound server again, which ends the recorder's stream too: either time
  what a player has when headphones come out (the default output moved to the
  virtual machine's device while the in-house probe plays, the time to sound there,
  on a recording of that device begun before) as the gate's device-loss cell needs
  it (`clock`, `lead_ms`, `output.rebuilds`), or leave `device_loss_ms` without
  macOS and say why in the completion notes.
- `tools/sound-parity/README.md`'s macOS row and run instructions.

**Out (do not do):**
- Changing the loopback or its install (3348's), unless the recordings show a fault
  of it.
- Making anything the default (3084).
- Intel runners or an Intel cell (decision of 2026-11-29).

**Estimated size:** about 900 lines (code 400, tests and CI 250, docs and data 250),
the feeder's fix on macOS included.

**Split:** past 1,000 lines, split off `--take-device` into a new ticket, then the
feeder's fix on macOS (its stalls fail `macos-in-house`'s `underruns` and `ogg_48k`
cells, so the platform lands `Blocked` naming it until it does).

## Implementation steps

1. Rename `stack/3360-the-sound-gates-record-macos` to `t3360-<slug>`, merge `main`
   into it once 3348 is there, open its PR, and record in CI on it.
2. Make every scenario and fault cell pass on both platforms, then add the budget's
   rows from 20 calibration runs.
3. `--take-device`, or the note why not.

## Acceptance criteria

- [ ] quad-snd's and the in-house backend's real output on macOS are recorded in CI and
      every `macos` and `macos-in-house` cell is mandatory and passes.
- [ ] `cargo xtask sound-parity port-ready macos` and `port-ready macos-in-house` pass,
      and CI's step that expected `macos` to fail is gone.
- [ ] Each new limit in `budget.ron` names the calibration runs it came from.
- [ ] No stalled frame on `macos-in-house` in the calibration runs, and the `sound-feed`
      thread's ring is sized to its measured margin there.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: both backends' recordings judged by the gate, the fault fixtures
  caught on macOS's recordings as on the others.
- Unit: `capture_test.py` for what the `Mac` player measures and the loop it shares.

## Progress

- Step 1: branch `t3360-the-sound-gates-record-macos` from `main` (3348 merged as #742),
  the stacked commit cherry-picked onto it (its parent was 3348's unsquashed branch),
  and CI wired: `sound-parity-macos` records both backends on every run,
  `sound-parity` downloads them and checks them ready, `budget.ron` holds macOS's rows
  provisionally (Linux's) for the first recording. The ticket lint refuses a push of a
  `t3360-` branch whose ticket isn't done, so the work is on `scratch/3360-record-macos`
  (calibrate.yml dispatched there); `t3360-…` is moved to its tip for the PR.
- Step 2: recordings fixed: the `sound-feed` worker raised on macOS (Mach time
  constraint; no stall since, margin ≥ 3,072 of 4,096), xruns and late-replayed cycles
  refused, `mac-record`'s watchdog says the machine's stops, 6 tries on macOS, 64
  timed reads on macOS. A 4,096-frame recorder cycle lost frames unsaid: reverted.
  20-run calibration: run 47066589433 (`6c552d0d`). Open: quad-snd's timings gap
  (1,024–1,536 zeros) in 2 of the first 4 jobs, its AudioQueue run dry. Next: its
  rate over the 20, then `budget.ron`'s rows from them.
- Step 3: `--take-device` done: default output moved to the loopback, heard again in
  383–406 ms, `rebuilds` 1.

## Completion notes

*(Filled in by the session that completes the ticket.)*
