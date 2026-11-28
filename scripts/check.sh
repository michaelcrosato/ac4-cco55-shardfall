#!/usr/bin/env bash
# The quality gate for Assassin's Keg: Black Tap (PLAN.md §15.1). Run from anywhere.
#   scripts/check.sh          fmt, clippy -D warnings (native + wasm32), tests of the game's crates
#   scripts/check.sh --full   also the long runs: each Round x 5 seeds, the full Tab x 3 seeds,
#                             attract mode (30 min of demo play, headless), determinism suites
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
full=false
[[ ${1:-} == --full ]] && full=true

step() { printf '\n== %s\n' "$*"; }

# The crates this repository changed or added (the engine's other crates are untouched).
crates=(pav_core pav_kit pav_front pav_ui blacktap pav_view pav_render pav_audio pav_tools pav_app)
present=()
for c in "${crates[@]}"; do [[ -d crates/$c ]] && present+=(-p "$c"); done
tested=()
for c in pav_core pav_kit pav_front pav_ui blacktap pav_audio pav_tools pav_view pav_app; do [[ -d crates/$c ]] && tested+=(-p "$c"); done

step "cargo fmt --check"
cargo fmt --all --check

step "clippy (native, -D warnings)"
cargo clippy --locked -q "${present[@]}" --all-targets -- -D warnings

step "clippy (wasm32, -D warnings)"
cargo clippy --locked -q -p pav_app --target wasm32-unknown-unknown -- -D warnings

# WGSL: whenever the shaders differ from the engine's base, shardfall's commit (ENGINE_UPSTREAM.md;
# fetch shardfall as the remote `up` to have it). Without that commit here, always.
base=d199a74
if ! git cat-file -e "$base^{commit}" 2>/dev/null || ! git diff --quiet "$base" -- crates/pav_render/src/shaders ||
	[[ ${CHECK_WGSL:-0} == 1 ]]; then
	step "WGSL (Tint)"
	scripts/check-wgsl.sh
fi

step "tests"
cargo test --locked -q "${tested[@]}"

if $full; then
	step "long runs (ignored tests: Rounds x5, full Tab x3, attract, determinism)"
	cargo test --locked -q -p blacktap -- --ignored --test-threads 2
	cargo test --locked -q -p pav_tools --test attract -- --ignored
fi
printf '\ncheck.sh: all green%s\n' "$($full && echo ' (full)')"
