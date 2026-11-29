#!/usr/bin/env bash
# Builds a game's page for 52in1 (docs/AI_HUB.md; Assassin's Keg: docs/UPDATE_PLAN.md): the
# browser build with the hub's head (the catalogue's tags; with sessions, the session protocol's
# tags and its client), the game's line book (its game-lines block) and the fonts for its
# languages.
#
#   scripts/build-hub.sh --model "NAME" [--effort LEVEL] [--game shardfall|blacktap] [--sessions]
#
# --sessions: the session page even when the game's hub file says "session": 0 (Black Tap's, until
# the hub's harness has passed in a real WebGPU browser: docs/AI_HUB.md, "Games on the hook").
#
# Out: target/hub/pages/<game>.html. The package itself (games/ and covers/) is
# scripts/hub-package.sh's.
set -euo pipefail
cd "$(dirname "$0")/.."
model=""
effort=""
game=shardfall
sessions=()
while (($#)); do
	case $1 in
	--model) model=$2; shift ;;
	--effort) effort=$2; shift ;;
	--game) game=$2; shift ;;
	--sessions) sessions=(--sessions) ;;
	*) echo "build-hub.sh: unknown option $1" >&2; exit 2 ;;
	esac
	shift
done
[[ -n $model ]] || { echo "build-hub.sh: --model NAME (the model that wrote this build, as its maker names it)" >&2; exit 2; }
case $game in
shardfall) hub=web/hub.json; pack=(); book=() ;;
blacktap) hub=games/blacktap/web/hub.json; pack=(--scene blacktap --icon games/blacktap/web/icon.svg); book=(game=blacktap) ;;
*) echo "build-hub.sh: --game shardfall or blacktap" >&2; exit 2 ;;
esac
cargo build --locked --profile dist --target wasm32-unknown-unknown -p pav_app
wasm=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/dist/shardfall.wasm
bindgen=target/hub/bindgen
rm -rf "$bindgen"
mkdir -p "$bindgen" target/hub/pages
wasm-bindgen --target web --no-typescript --out-dir "$bindgen" --out-name shardfall "$wasm"
cargo run -q -p pav_tools --bin pav -- lines "${book[@]}" out="$bindgen/game-lines.json" >/dev/null
extra=()
[[ -n $effort ]] && extra+=(--effort "$effort")
python3 -I scripts/pack_single_html.py "$bindgen" --lines "$bindgen/game-lines.json" --fonts assets/fonts \
	--hub "$hub" --model "$model" "${extra[@]}" "${pack[@]}" "${sessions[@]}" --out "target/hub/pages/$game.html"
