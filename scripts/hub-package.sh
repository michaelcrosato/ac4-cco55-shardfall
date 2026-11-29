#!/usr/bin/env bash
# Makes a game's package for 52in1 (AI Hub Catalogue v1, docs/AI_HUB.md; Assassin's Keg:
# docs/UPDATE_PLAN.md) and checks it:
#
#   scripts/hub-package.sh --model "NAME" [--effort LEVEL] [--build v2] [--game shardfall|blacktap] [--sessions]
#
# target/hub/package/ (never committed: the covers are images)
#   games/<slug>.html        the game in one file, with the hub's head (scripts/build-hub.sh);
#                            --build v2 names it <slug>-v2.html, a new build of a game the wall
#                            already holds (the checker refuses a slug the wall has)
#   covers/<slug>/0..2.jpg   the opening view and two moments of play: Shardfall's from the page in
#                            a browser (scripts/hub_covers.py), Black Tap's from native captures
#                            (scripts/hub_covers_native.sh: a browser here can't draw it)
# and target/hub/HANDOFF.txt beside it: what the 52in1 side does with the package
# then checks the size (25 MiB at most) and runs the hub's checker (catalogue-check.mjs, fetched
# from 52in1.com into .cache) on it. Needs Node 18+.
#
# --sessions builds the session page (hub:session 1, the session tags, the moments and the session
# client) even when the game's hub file says "session": 0, as Black Tap's does until the hub's
# harness has passed in a real WebGPU browser: run scripts/hub_check.py on that page on a GPU
# machine first (docs/AI_HUB.md, "Games on the hook").
set -euo pipefail
cd "$(dirname "$0")/.."
model=""
effort=""
build=""
game=shardfall
sessions=()
while (($#)); do
	case $1 in
	--model) model=$2; shift ;;
	--effort) effort=$2; shift ;;
	--build) build=$2; shift ;;
	--game) game=$2; shift ;;
	--sessions) sessions=(--sessions) ;;
	*) echo "hub-package.sh: unknown option $1" >&2; exit 2 ;;
	esac
	shift
done
[[ -n $model ]] || { echo "hub-package.sh: --model NAME (the model that wrote this build, as its maker names it)" >&2; exit 2; }
case $game in
shardfall) slug=shardfall ;;
blacktap) slug=assassins-keg-black-tap ;;
*) echo "hub-package.sh: --game shardfall or blacktap" >&2; exit 2 ;;
esac
args=(--model "$model" --game "$game" "${sessions[@]}")
[[ -n $effort ]] && args+=(--effort "$effort")
scripts/build-hub.sh "${args[@]}"
pkg=target/hub/package
rm -rf "$pkg"
mkdir -p "$pkg/games" "$pkg/covers/$slug"
file="$slug${build:+-$build}.html"
page="$pkg/games/$file"
cp "target/hub/pages/$game.html" "$page"
if [[ $game == shardfall ]]; then
	python3 -P scripts/hub_covers.py "$page" "$pkg/covers/$slug"
else
	scripts/hub_covers_native.sh "$game" "$pkg/covers/$slug"
fi
size=$(stat -c %s "$page")
limit=$((25 * 1024 * 1024))
echo "page: $page, $size bytes ($((size * 100 / limit))% of the 25 MiB limit)"
((size <= limit)) || { echo "hub-package.sh: the page is over 25 MiB" >&2; exit 1; }
session=$(grep -o '<meta name="hub:session" content="[01]">' "$page" | grep -o '[01]">' | tr -d '">')
note=""
if ((${#sessions[@]})); then
	note="
This is the session page (--sessions: hub:session 1). Hand it over only once the hub's harness has
passed on it in a real WebGPU browser: python3 -P scripts/hub_check.py $page (docs/AI_HUB.md)."
fi
cat >target/hub/HANDOFF.txt <<EOF
52in1 package: $file and covers/$slug/0.jpg, 1.jpg, 2.jpg ($size bytes, hub:session $session, built $(date -u +%F) from $(git rev-parse --short HEAD)).$note

On the owner's word, a 52in1 session (in that repository, by its CLAUDE.md):
  pnpm ingest PATH/games/$file --dry-run, then without --dry-run (the covers come from PATH/covers/$slug)
  node scripts/translate.mjs --games, and --catalogue ${slug} (Haiku or Sonnet 5.5, medium)
  pnpm test; a PATCH-NOTES "New games:" line; push to main (deploys 52in1.com).
A later build: --build v2, and docs/nightly-import.md "A new build of a game on the wall".
EOF
mkdir -p .cache
curl -fsSL -o .cache/catalogue-check.mjs https://52in1.com/lib/hub/catalogue-check.mjs
node .cache/catalogue-check.mjs "$pkg"
