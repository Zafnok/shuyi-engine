#!/usr/bin/env bash
# cargo's runner for the test binaries of the mutants workflow
# (.github/workflows/mutants.yml, ticket 3587): it runs one test binary
# with its address space capped, so a mutant that makes a loop allocate
# without end fails its test (the allocator's "memory allocation of …
# failed" aborts it), instead of filling the runner's memory until GitHub
# reports the whole shard as a lost runner.
#
# cargo and nextest run every test binary through
# `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, and nothing else: rustc,
# the linker and the build scripts stay uncapped. A process a test spawns
# (a `cargo build` of a fixture) inherits the cap, each process on its own.
set -euo pipefail
ulimit -v "${MUTANTS_TEST_MEMORY_KIB:?the workflow sets the cap in KiB}"
exec "$@"
