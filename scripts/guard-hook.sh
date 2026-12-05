#!/bin/sh
# The command guard's hook (ticket 3741): runs `shuyi-guard` on the tool
# call a harness hands it on stdin, and turns every run that gave no
# answer into a refusal. The guard exits 0 to let the command run and 2 to
# refuse it; anything else (it isn't found, it doesn't build, it crashed)
# would let the harness run the command anyway, so this exits 2 for it
# too, with why: the guard fails closed.
#
#   sh scripts/guard-hook.sh <the guard's command...>
#
# The engine runs its own source, built alone, so it works while the rest
# doesn't compile:
#
#   sh scripts/guard-hook.sh cargo run -q --manifest-path <root>/Cargo.toml -p shuyi-guard
#
# A game runs the one installed on the machine, `shuyi-guard`.

# Its own target folder: a build of the engine that holds `target/`'s lock
# never makes the hook wait, and the harness's timeout never runs out on it.
root=$(cd "$(dirname "$0")/.." && pwd)
CARGO_TARGET_DIR="$root/target/guard"
export CARGO_TARGET_DIR

# Its own limit, under the harness's (300 s in each hook entry): a harness
# whose hook times out runs the command anyway, so the guard must answer,
# or be stopped and refuse, first. `SHUYI_GUARD_SECONDS` sets it (the
# tests' short one).
limit="${SHUYI_GUARD_SECONDS:-240}"
if command -v timeout >/dev/null 2>&1; then
  timeout "$limit" "$@"
else
  "$@"
fi
code=$?
case $code in
  0 | 2) exit "$code" ;;
esac

echo "shuyi-guard gave no answer (\`$*\` exited $code), so the command is refused: the guard fails closed (ticket 3741)." >&2
case $code in
  126 | 127)
    echo "It wasn't found. A game installs it once per machine, at the engine revision the game pins:" >&2
    echo "  cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine --rev <the game's shuyi-engine.rev> shuyi-guard" >&2
    echo "In the engine, cargo must be on PATH." >&2
    ;;
  101)
    echo "It didn't build, or it crashed: the lines above say why. Fix crates/guard with the editor's tools (they aren't guarded), then run the command again." >&2
    ;;
  124)
    echo "It took longer than ${limit} s (a first build, or a build lock held), and was stopped before the harness's own timeout would let the command run. Run the command again: the build goes on where it stopped." >&2
    ;;
esac
exit 2
