# Stage 5 hand-off: putting Black Tap on the 52in1 wall

Stages 1–4 of `docs/UPDATE_PLAN.md` got the game ready for 52in1 (AI Hub Catalogue v1, Languages
v1, Session Protocol v1). Putting it on the wall is the owner's step: nothing here pushes to
`michaelcrosato/52in1` or runs its ingest. These are the steps, in order.

## 1. Land the stages on `main`
PR #8 (branch `claude/busy-ptolemy-200kck`) holds Stages 2, 3 and 4 as separate commits, in that
order (`docs/ESCALATIONS.md`, 2026-11-29: this session could push only that branch).
- **It must not be squashed**: Stage 2 is the merge with shardfall's `d199a74`, which has to stay
  an ancestor of `main`. The repository allows only squash merges, and this session may not push
  to `main` itself.
- **All three at once:** turn on "Allow merge commits" (Settings → General → Pull Requests) and
  merge #8 with "Create a merge commit". Or, from your own clone, a fast-forward:
  `git fetch origin claude/busy-ptolemy-200kck && git push origin FETCH_HEAD:main`.
- **Stage 2 alone first:** `git fetch origin claude/busy-ptolemy-200kck && git push origin
  d53130f:main` (Stage 2's last commit), then Stages 3 and 4 as later PRs, which can be squashed.
- Afterwards, delete the local graft if your clone has one (`git replace -d 514fc6f`).

## 2. Decide on sessions (optional, needs a GPU machine)
The page says `hub:session 0` (catalogue only: the wall lists it and plays it alone) because
this container has no browser that can draw WebGPU, so the hub's harness couldn't be run. The
session layer is built and tested natively. To turn sessions on, on a Windows or Linux machine
with a GPU and Chrome or Edge:
1. `scripts/hub-package.sh --game blacktap --model "Claude Opus 5.5" --effort xhigh --sessions`
2. Once: `pip install playwright && python3 -m playwright install chromium`
3. `python3 -P scripts/hub_check.py target/hub/package/games/assassins-keg-black-tap.html --gpu`
   (parallel and moments, 1 and 2 players, a poor network; `--channel chrome` or `msedge` to use
   the installed browser). Optionally `node scripts/hub-check.mjs` in a 52in1 checkout.
4. If every case passes: set `"session": 1` in `games/blacktap/web/hub.json`, commit, and log the
   run in `docs/BUILD_LOG.md`. If one fails, leave it at 0 and file what failed.

## 3. Make the package
On the machine that has the 52in1 checkout (the covers are images and are never committed):

```
scripts/hub-package.sh --game blacktap --model "Claude Opus 5.5" --effort xhigh
```

It writes `target/hub/package/games/assassins-keg-black-tap.html` (about 19 MB, under 25 MiB) and
`target/hub/package/covers/assassins-keg-black-tap/0.jpg`, `1.jpg`, `2.jpg`. It then runs the hub's
public checker (`https://52in1.com/lib/hub/catalogue-check.mjs`) on that folder, which must report
0 failures and 0 warnings. `target/hub/HANDOFF.txt` repeats the commands below with the file's
size and commit.

## 4. On the wall (a 52in1 session, on your word)
In the 52in1 repository, by its `CLAUDE.md`:
1. `pnpm ingest PATH/target/hub/package/games/assassins-keg-black-tap.html --dry-run`, then the
   same without `--dry-run` (the covers come from `PATH/target/hub/package/covers/assassins-keg-black-tap`).
2. `node scripts/translate.mjs --games` and `node scripts/translate.mjs --catalogue
   assassins-keg-black-tap` (Haiku or Sonnet 5.5, medium effort): the game's lines and its
   catalogue entry in the hub's 21 languages.
3. `pnpm test`.
4. A `PATCH-NOTES` "New games:" line.
5. Push to 52in1's `main` (that deploys 52in1.com).

A later build of the game: `--build v2` on step 3, and 52in1's `docs/nightly-import.md`, "A new
build of a game on the wall" (the old build comes out; the date and votes carry over).

## What to expect
- The game opens on its title in English or the hub's language (`?lang=`); `?lang=ar-XB` mirrors.
- A tablet or phone shows the attract and a menu only (the game needs a pad or keyboard).
- Known limits: translated, the HUD's tool icons fall back to a star and the ship's weapon arcs
  to default positions (the kit matches English names); the Drydock's 3D signs stay English.
