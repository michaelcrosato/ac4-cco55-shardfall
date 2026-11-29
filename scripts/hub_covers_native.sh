#!/usr/bin/env bash
# A game's strip for 52in1 from native captures (lavapipe: no browser needed): 0 the title screen
# over the game's opening view, 1 and 2 two moments of play with the HUD. 1920x1440 baseline
# JPEGs at quality 90 (AI Hub Catalogue v1, "The screenshots"); never committed.
#
#   scripts/hub_covers_native.sh GAME OUT_DIR      (GAME: blacktap)
set -euo pipefail
cd "$(dirname "$0")/.."
game=${1:?game}
out=${2:?out dir}
mkdir -p "$out"
cargo build -q -p pav_tools --bin pav
pav=./target/debug/pav
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
case $game in
blacktap)
	# The title over the title scene; a Second Round broadside; ashore in the Fifth.
	printf 'load scene=blacktap\nstep ticks=120\nfront screen=title backdrop=true width=1920 height=1440 out=%s/0.png\n' "$tmp" |
		$pav repl >"$tmp/repl.log"
	$pav capture scene=blacktap/round/2 ticks=600 ui=true width=1920 height=1440 out="$tmp/1.png" >/dev/null
	$pav capture scene=blacktap/round/5 ticks=400 ui=true width=1920 height=1440 out="$tmp/2.png" >/dev/null
	;;
*) echo "hub_covers_native.sh: no strip for $game" >&2; exit 2 ;;
esac
for i in 0 1 2; do
	[[ -s $tmp/$i.png ]] || { echo "hub_covers_native.sh: no capture $i" >&2; cat "$tmp/repl.log" >&2; exit 1; }
	convert "$tmp/$i.png" -strip -interlace none -sampling-factor 4:2:0 -quality 90 "$out/$i.jpg"
done
ls -la "$out"
