# Update plan: the engine at shardfall `d199a74` and the 52in1 game standards

Written 2026-11-28 from a review of shardfall at `d199a74` (2026-11-19) and of the 52in1 hub at
`37e2d82` (2026-11-28). There are two jobs:
- bring the vendored Pavilion engine up to shardfall's head;
- make *Assassin's Keg: Black Tap* meet the hub's game standards: AI Hub Catalogue v1,
  Languages v1 and the Session Protocol v1.

The work runs as five stages, each its own PR. The `/goal` in §9 executes Stages 1–4; Stage 5,
putting the game on the wall, is the owner's step. The facts below come from a trial merge and
from running the hub's own checker, not from reading alone.

## 1. Where we start

**The engine.**
- It was vendored from shardfall at `0098196` (#74). Every local engine change is listed in
  `ENGINE_UPSTREAM.md`.
- The vendoring commit `79061e4` is not in this repository's history. PR #1 was squash-merged
  as `514fc6f` onto `3815fea`, so `79061e4` survives only in GitHub's `refs/pull/1/head`.
- As a result, two things fail in a fresh clone: `ENGINE_UPSTREAM.md`'s `git diff 79061e4`, and
  the WGSL trigger in `scripts/check.sh`, which falls through to always running.

**Shardfall since then.**
- 34 commits (#75–#107): 154 files, +24.4k / −3.0k lines.
- No toolchain change (Rust 1.98.1) and no new outside crates. `Cargo.lock` gains 18 lines.

**Black Tap and 52in1.**
- Black Tap is not on 52in1.
- `node lib/hub/catalogue-check.mjs <dist page> --offline` reports 8 ✗ and 2 !. Failing: no
  `hub:catalogue`, `type`, `genre`, `tags`, `controls`, `model`, `session` and no `game-lines`
  block. Warnings: no `hub:effort` or `hub:harness`. Title, description, theme colour, icon,
  viewport and every code check pass.
- **Its browser storage keys clash with Shardfall's.** `pav_app` still keeps `shardfall_save`,
  `shardfall_prefs` and `shardfall_looks` (`save.rs:30`, `save.rs:118`, `look_ui.rs:34`); the
  prefs are read at every boot. Every game on the wall shares one storage origin, and Shardfall
  v10 uses the same keys. `PLAN.md` §2 already asks for `blacktap_*` keys.
- **A lost WebGPU device panics** (wgpu unwraps a failed `createBuffer`). The hub wants no
  console errors, and `AIHub.fail()` in a session.

**The container.**
- Its Chrome 158 (Playwright 1.63) destroys a WebGPU device that draws to a canvas under
  SwiftShader (BUILD_LOG 2026-11-28).
- So headless browser checks fail for any build: `browser_check.mjs`, the hub's harness, the
  pad and touch checks.
- Native checks and the hub's static `catalogue-check.mjs` are unaffected.

## 2. What shardfall added (0098196 → d199a74)

- **pav_core:**
  - `lines` (i18n: `t!`, plural rules, number formats, right-to-left, test languages,
    `set_source`), `plaza`, `HudFrame`;
  - `Sim.viewer` (outside `SimState`) with `frame_for`, `vehicle::Gearbox`, `zones::Label.lean`,
    `Sim::arrive_at`, `Rng::state()`;
  - `PropFrame.asset` → `owner` (#76).
  - Shardfall's own code in `arpg` gains a line book, `moments`, `party` and `round`.
- **The games hook** gains only `Game::prompts()`. There is nothing like our hook v2: the merged
  trait is ours plus `prompts`.
- **Input:** `pav_app/src/input.rs` rewritten:
  - DualSense button names and one controls table;
  - unmapped and extra pads;
  - Create+Options left to the hub;
  - analog triggers through the move magnitude;
  - same-screen co-op (Shardfall only);
  - DualSense extras through 52in1 (`pad_fx`, `motion`).
- **UI:** upstream's own `crates/pav_ui` (about 9.5k lines). It is Shardfall's egui UI moved out
  of pav_app, plus drawn glyphs, `padnav` (the D-pad over any egui window), `headless` (the UI
  readable by the tools and drawn into captures), fonts, plaza, splash and `ten_foot_zoom`. It
  shares no code with our `pav_ui` (the front-end kit), only the name.
- **Web:**
  - `web/index.html` +605 lines: the 52in1 page bridge, `pageLine`, an unmapped-pad wrapper. The
    phone turn hint and landscape lock are gone.
  - `build-web.sh --single-file` runs a native `pav lines` and always packs `--lines` and
    `--fonts`.
  - `pack_single_html.py` +159 lines: hub, lines and fonts options, and Shardfall's emblem as
    every page's icon.
- **52in1 (Shardfall's integration):**
  - the session client (`web/hub/session.js` 1.4.0) and `pav_app/src/hub.rs` (`Info`, `Event`,
    `Settings`);
  - the round lifecycle (`pav_app/src/round.rs`);
  - host-lockstep shared worlds (`pav_app/src/coop.rs`);
  - moments (`moment/<id>`) and `web/hub.json`;
  - `scripts/build-hub.sh` and `hub-package.sh`, and the checks `hub_check.py`,
    `pad_check.py`, `touch_check.py`, `hub_live.mjs`;
  - 9 Noto fonts (6.4 MB native, 4.9 MB in the page).
  - All of it calls `pav_core::arpg` (Shardfall's code) directly, not through the hook.
- **Title and plaza:** a splash and a plaza of 10 stations (a plain start now loads `world`),
  and a pause menu (`pav_app::menu`).
- **Tools:** `ui` and `lines`; `capture` draws the UI by default when a scene has one; the
  tool-list budget is 48,000 characters.
- **Docs:** `docs/DOCTRINE.md` is unchanged. Upstream's CLAUDE.md never commits builds, which is
  the opposite of our `dist/` rule; ours stays.
- **Fixes for our known limits:**
  - #76: patched copies draw their own materials. Confirmed, with a test.
  - #78: the campaign bot clears levels 1–12. Confirmed.
  - #77: the game UI through the tools. Partly: Shardfall's windows are readable, the pause
    menu isn't.

## 3. The trial merge

The trial grafted `514fc6f` onto `0098196` in a scratch clone and merged upstream.

**Scale.** 38 files changed on both sides. 126 files merged cleanly. 28 conflicted (25 content,
3 add/add): 44 hunks, 2,127 lines, of which 1,558 are the two `pav_ui` crates. With ours
renamed first, **25 files, 38 hunks, about 570 lines** remain:

| Area | Files (hunks) |
|---|---|
| pav_tools | `session.rs` (4), `tools.rs` (2), `tests/asset_errors.rs` (1: budget 51,500 vs 48,000), `Cargo.toml` (1), `animation_tools.rs`/`asset_tools.rs`/`creature_tools.rs` (1 each, the same clippy allow) |
| pav_app | `settings.rs` (4), `app.rs` (2), `main.rs` (1), `Cargo.toml` (1), `asset_watch.rs` (1) |
| pav_core | `lib.rs`, `scenes.rs`, `sim.rs`, `arpg/mechanics.rs` (1 each, take both) |
| pav_view, pav_render | `build.rs` (2), `scene.wgsl` (1: our `Globals` moved to `common.wgsl`) |
| scripts, root, docs | `build-web.sh` (1), `README.md` (3), `Cargo.lock` (3), `CLAUDE.md`, `AGENTS.md`, `docs/PROGRESS.md`, `vercel.json` (1 each) |

**Breaks git does not flag:**
1. `pav_ui` appears twice in the root and `pav_app` `Cargo.toml`s.
2. Upstream's `pav_ui` files land in our `src/`.
3. There are two tools named `ui`; ours wins, and 8 of upstream's 14 `game_ui` tests fail.
4. Our `--icon` step removes the link upstream's emblem step expects, so **`build-game.sh`
   fails** ("expected one icon link … found 0").
5. `zones::Label.lean` needs `lean: 0.0` at `pav_core/src/structures.rs:585`. This is the only
   compile error.
6. `render_ui` and `read_ui` skip our `capture_frame` camera overrides.
7. `CameraRig::max_reach` now pulls free cameras in under fog.

**Result with our crate renamed and the `lean` fix:**
- `cargo check --workspace --tests` and the wasm32 check pass.
- Tests: 744 passed, 8 failed (the two `ui` tools), 15 ignored. With our `ui` tool renamed too,
  all 14 `game_ui` tests pass; the tool list is 86 tools and 50,816 characters.
- Black Tap's determinism and Round tests pass.

**Behaviour that changes unless someone decides otherwise:**
- `capture` draws Black Tap's HUD by default.
- The page gains 4.9 MB of fonts and Shardfall's line book unless Black Tap calls
  `lines::set_source`.
- `App::new` runs `lang::init`, `install_fonts` and `game_style` before our theme loads.
- The event loop moves to `ControlFlow::Wait`.
- **A 52in1 session forces the scene `empty` and starts a Shardfall round.**

## 4. The 52in1 standards for a game

Specs (paths in the 52in1 repository; the scripts are public at `https://52in1.com/lib/hub/`):
- `lib/hub/catalogue.md`
- `lib/hub/languages.md`
- `lib/hub/README.md` (the Session Protocol)
- `lib/hub/catalogue-check.mjs`
- `scripts/hub-check.mjs`
- `docs/nightly-import.md`

How the standards map to Black Tap. "Engine" means the piece arrives with Stage 2; "Game" means
Black Tap writes its own.

| Standard | Level | Arrives with the engine? | Black Tap's work |
|---|---|---|---|
| **Package:** `games/FILE.html` plus `covers/SLUG/0–2.jpg` and nothing else; ≤ 25 MiB; `-vN` for later builds | MUST | packer: Engine | its own package script, file name and strip |
| **Head:** doctype, `lang` and charset in the first 1,024 bytes; viewport; `<title>NAME — TAGLINE</title>`; description ≤ 200; theme colour; data-URI icon ≤ 32 KB; hub tags before any script | MUST | Engine (packer options) | keep its own icon, not Shardfall's emblem |
| **Tags:** `hub:catalogue 1`, `type`, `genre`, 2–5 `tags`, `controls` (keys first, ≤ 160), `model`, `session`; no other `hub:*` tags | MUST | Engine (from a `hub.json`) | write `web/blacktap-hub.json` or similar |
| **Tags:** `hub:effort`, `hub:harness` | SHOULD (warnings) | — | `xhigh`, `Claude Code` |
| **Tags:** `hub:source`, `hub:series`, `hub:webgpu required` | where they apply | — | "Assassin's Creed IV: Black Flag", "Assassin's Creed", `required` |
| **In the hub's frame:** fill and follow the window; no navigation, new windows or dialogs; storage only under its own prefix (never `clear()`, never `ai-hub:`); nothing loaded from outside; keys by `event.code`; leave PS and Create+Options alone; follow `?lang=`; no console errors | MUST | the PS and Create+Options guard: Engine (`input.rs`) | **rename the storage keys**; handle device loss; guard its own gilrs path in `app/play.rs` |
| **Languages v1:** a `game-lines` block in `<head>` written at build time; a missing translation shows the English line | MUST | Engine: `lines`, fonts, `pav lines`, `pageLine` | **its own line book**: move the player-facing text in pav_front, blacktap and data to ids |
| **Languages:** `?lang`, then the saved choice, the browser, the game's own; a Language menu when there is no `?lang`; `en-XA`, `zh-XC`, `ar-XB`; right-to-left | SHOULD | Engine (`lines`) | mirror the front end; menu row |
| **Sound:** music × `AIHubSettings.music`, other sounds × `.effects`, again on `change`; never master | SHOULD | Engine: `hub::Settings`, the bridge | map onto Settings v2's buses |
| **Strip:** 0 is the title, 1 and 2 are play; 1920×1440 JPEG quality 90; no loading or debug screens | MUST | — | **own covers from native captures** (lavapipe); the hub's `pnpm shots` needs a browser |
| **Sessions:** a game with a score, time or finish offers at least *parallel*. With `hub:session 1`: `session.js` pasted first; straight into the round; `connect()`/`ready()` within 20 s with no key press; `progress` about once a second; one `result`; `fail()` when it can't run | SHOULD | Engine: client, bridge, round lifecycle, all wired to Shardfall's code | **a session layer in the hook**; Rounds as parallel play; session gating in `app/play.rs` |
| **Moments:** at least 5 `hub:moment ID VERB 3–60s GOAL`, seeded by `AIHub.rng(info.moment)`, reporting `{won, time}` | MUST when used | the framework is Shardfall's | 5+ moments from `blacktap/round/N@step` (gunboats, boarding, batteries, chapel, infiltration …) |
| **Controller:** `gamepad` only if the game plays fully on one; `touch` only by touch alone | MUST (tags) | — | tag `gamepad`, **not** `touch` (phones stay attract-only) |
| **Ingest:** a game from outside my-game-matrix comes only on the owner's word | HUB-SIDE | — | Stage 5 |
| **Translation** on arrival (Haiku/Sonnet 5.5 medium), then the 80-language pass | HUB-SIDE | — | keep the English under about 50k characters (larger books wait for the pass) and the page under 25 MiB |

Further owner rules on the wall:
- classic game names appear only on the site and in search, never in page titles;
- Shardfall-engine games made by Grok, or by Claude Opus/Sonnet at medium effort, are not kept;
- credits tiles need a my-game-matrix run record. Black Tap has none, and none may be faked.

## 5. Decisions

These defaults stand unless the owner answers otherwise. Log each call in `docs/BUILD_LOG.md`;
decisions that change `PLAN.md` also go in its §17.3 with the reason.

1. **Scope guards (`PLAN.md` §17.2) change**, at the owner's request of 2026-11-28:
   - allowed: localisation through the line book (Languages v1), and hub sessions (parallel
     Rounds and moments, run by the hub);
   - still out: in-game co-op, versus and ghosts, and touch play.
2. **`PLAN.md` §17.3 item 14** ("Don't push to ai-hub") becomes: build the 52in1 package; it
   goes onto the wall only by a 52in1 session on the owner's word (Stage 5).
3. **Wall name:** `assassins-keg-black-tap.html` (slug `assassins-keg-black-tap`), then `-v2`
   and so on.
   - The current dated name would give a slug carrying the source game's name, and couldn't
     take a version.
   - The title stays "Assassin's Keg — Black Tap".
4. **Metas:**
   - `Game`; genre `Action`; tags `third-person, stealth, vehicles, comedy, gamepad`;
   - `hub:controls` from `games/blacktap/bindings.toml`;
   - model `Claude Opus 5.5`, effort `xhigh`, harness `Claude Code`;
   - source, series and `webgpu` as in §4.
5. **`dist/` stays the distribution** (CLAUDE.md). The hub package is built into
   `target/hub/package/` and never committed: the covers are images (AGENTS.md, Assets).
6. **The crate clash:** our `pav_ui` becomes `crates/pav_front`, and our `ui` tool becomes
   `front`. Upstream's `pav_ui` keeps its name.
7. **Stage 2 merges with a merge commit, not a squash,** so `d199a74` stays an ancestor and the
   next sync needs no graft.
   - Shardfall's history (about 196 commits, about 44 MiB) enters the repository.
   - Remove the local graft afterwards.
8. **Behaviour after the merge:**
   - `capture` keeps Black Tap's current default (the HUD only with `ui=true`);
   - `max_reach` applies to the engine's own camera rig, not to a game's camera;
   - Black Tap's page packs its own icon, its own lines and only the fonts its languages need;
   - the start scene stays `blacktap`;
   - Shardfall's session path never runs for a hook game.
9. **Browsers:**
   - No second Chromium is pinned without the owner's word.
   - Checks that need a working WebGPU browser (the 4 browser checks Chrome 158 fails, the hub's
     harness, the pad and touch checks) run on the owner's GPU machine or are left for it.
   - Until the harness has passed somewhere real, the page says `hub:session 0`.
10. **Merging PRs** follows AGENTS.md's procedure when the owner's `/goal` says so; otherwise
    the PRs wait for the owner.

## 6. Stages

### Stage 1: prepare (our side only)
1. Fetch shardfall as the remote `up` and confirm `0098196` is there.
2. Rename `crates/pav_ui` → `crates/pav_front` (about 18 files and 30 references), and our
   `ui` tool → `front`. Keep `capture ui=` working.
3. Repoint `79061e4` → `0098196` in `ENGINE_UPSTREAM.md` and `scripts/check.sh`. The WGSL
   trigger compares against `0098196` when `up` is fetched, and runs the check otherwise.
4. `PLAN.md` §17.2 and §17.3: record decisions 1 and 2.
5. Check: `scripts/check.sh` green; `scripts/build-game.sh` produces an unchanged-looking page.

### Stage 2: the engine sync
1. Run:
   ```sh
   git fetch up
   git replace --graft 514fc6f 0098196
   git merge up/main
   ```
2. Resolve per §3:
   - most hunks take both sides;
   - `pav_tools` `session.rs`/`tools.rs` and `pav_app` `app.rs`/`settings.rs` need decisions;
   - keep our root `README.md`, `CLAUDE.md`, `AGENTS.md`, `docs/PROGRESS.md` and `vercel.json`,
     taking upstream's process changes only where they fit;
   - upstream's README changes go into `docs/ENGINE_README.md`, which is identical to the base;
   - `pavilion-lite/` stays out.

   Then fix breaks 1–7.
3. Decision 8 in code:
   - **gate upstream's 52in1 session path to Shardfall's scenes**, so a hook game never starts
     an arpg round;
   - make the packer use `--icon` when given, and the emblem otherwise;
   - Black Tap's page skips Shardfall's lines and fonts until Stage 3.
4. `scripts/check.sh`: the crate list adds `pav_front`, `pav_ui` and `pav_app`; the WGSL base
   becomes `d199a74`.
5. Check:
   - `cargo fmt --check`;
   - clippy `-D warnings` native and wasm32;
   - `scripts/check-wgsl.sh`;
   - `scripts/check.sh --full`;
   - `scripts/build-game.sh`, then `browser_check.mjs`: compare with the committed `dist/`,
     both 6 of 10 here;
   - `scripts/build-windows.sh` and `smoke-windows.sh 30`;
   - a capture of every Round and of the title, compared with the pre-merge captures.
6. Docs:
   - `ENGINE_UPSTREAM.md`: rebase every row on `d199a74`. Note what upstream now has
     (haptics: two rumble paths; the `ui` tool).
   - Drop the fixed known limits (#76, #78) from PROGRESS.
   - Add a BUILD_LOG entry.
7. Rebuild and commit `dist/`. Merge with a merge commit, then delete the graft:
   ```sh
   git replace -d 514fc6f
   ```

### Stage 3: Catalogue v1 and Languages v1 (no sessions yet)
1. `scripts/hub-package.sh`, modelled on upstream's:
   - it builds `target/hub/package/games/assassins-keg-black-tap.html` from a `web/` hub file of
     Black Tap's own, with the head order and tags of §4, `hub:session 0` and its own icon;
   - it writes the strip `covers/assassins-keg-black-tap/0–2.jpg`: 1920×1440, quality 90, from
     native captures (`pav capture` / `pav ui`: the title and two Rounds), converted with
     ImageMagick;
   - it runs `catalogue-check.mjs` (downloaded from 52in1.com) on the folder.
2. **Storage:** every key Black Tap reads or writes starts with `blacktap`. This includes the
   engine's save, prefs and looks, which take a per-game prefix (`PLAN.md` §2). Migrate an
   existing native file once.
3. **Device loss:** no panic. Stop drawing and show a message; in a hub page call
   `AIHub.fail()`.
4. **Input:** PS and Create+Options do nothing in Black Tap's own gilrs path
   (`pav_app/src/app/play.rs`). Map stays on Create and the touchpad, pause on Options.
5. **Sound:** `AIHubSettings.music` and `.effects` multiply Settings v2's music and effects
   buses, and are applied again on `change`.
6. **Line book:**
   - Call `lines::set_source` with Black Tap's book (`games/blacktap/lines.toml`), and move the
     player-facing text to ids. That covers pav_front's settings, front end and HUD; blacktap's
     drydock, stealth and presentation; and `dialog.toml` and the missions.
   - The packer writes the `game-lines` block; a missing translation shows English.
   - Support `?lang`, the Language row when there is none, `en-XA`/`zh-XC`/`ar-XB`, and
     right-to-left mirroring in pav_front.
   - Fonts: the Noto set behind the theme's Latin faces.
   - Keep the English under about 50k characters and the page under 25 MiB (about 18.4 MB with
     fonts, before translations).
7. Check:
   - **`catalogue-check.mjs` on the package folder: 0 ✗ and 0 !**;
   - a test that every id resolves and the English has no gaps;
   - captures in `en-XA` and `ar-XB`;
   - `scripts/check.sh`; `dist/` rebuilt with the same lines.

### Stage 4: the Session Protocol (parallel Rounds and moments)
1. **A game-agnostic session layer in the hook**, e.g. `Game::session_*`:
   - it builds a round from `info.seed`, gives progress and a result (time to finish a Round),
     and lists moments with their outcomes;
   - upstream's `round.rs` and `hub.rs` call it instead of `arpg`.
   - Shardfall's own path goes through the same trait, a candidate to send upstream.
2. **Black Tap:**
   - parallel Rounds;
   - at least 5 moments of 3–60 s from Round checkpoints (`blacktap/round/N@step`), each won or
     lost in the sim;
   - in a session, no title, menus, attract, kiosk or quitting;
   - `connect()` and `ready()` before the heavy warm-up;
   - low quality on CPU adapters;
   - `fail()` without WebGPU.
3. Native tests: rounds and moments deterministic per seed; every moment winnable by the bot.
4. **Check on a real WebGPU browser:**
   - `hub_check.py` (the hub's harness, cases from the page's tags) at 1–2 players, and
     `node scripts/hub-check.mjs` in a 52in1 checkout;
   - then set `hub:session 1` with the session tags.
   - Without such a browser: `hub:session 0`, the layer behind a flag, and the reason logged.

### Stage 5: onto the wall (the owner's step, not the `/goal`'s)
The owner says yes; then a 52in1 session runs, in that repository's rules:
1. `pnpm ingest target/hub/package/games/assassins-keg-black-tap.html --dry-run`, then the same
   command without `--dry-run`;
2. `node scripts/translate.mjs --games` and `--catalogue assassins-keg-black-tap` (Haiku or
   Sonnet 5.5, medium);
3. `pnpm test`;
4. a PATCH-NOTES "New games:" line;
5. a push to 52in1's `main`, which deploys 52in1.com.

Later builds follow `docs/nightly-import.md`, "A new build of a game on the wall": the old build
comes out and `-v2` keeps the date and votes. Stage 3's package script leaves a hand-off note
with the file, its checks and its size.

**The hand-off** (2026-11-29): `docs/HUB_HANDOFF.md` lists the owner's steps in order: land
Stage 2 with a merge commit, optionally run the hub's harness on a GPU machine to turn sessions
on, make the package, then the 52in1 session above.

## 7. Benefits

**From the engine sync:**
- Two known limits fixed: patched copies' materials (#76) and the campaign bot (#78).
- The UI readable by the tools (#77).
- Any pad in the browser (standard and unmapped), the Create+Options guard, D-pad navigation for
  egui windows, a TV scale.
- An i18n engine with plurals, right-to-left text and fonts.
- The 52in1 plumbing (client, bridge, settings, round lifecycle, checks) written and proved
  once.
- Future syncs are an ordinary `git merge`, and our engine changes (`ENGINE_UPSTREAM.md`) can go
  upstream as plain PRs: one engine, not a fork drifting further each week.

**From the 52in1 standards:**
- Black Tap can go on 52in1.com:
  - the wall, search and filters;
  - the Couch view with its controls as keycaps;
  - game nights and solo random (parallel Rounds);
  - moments;
  - the hub's frame (Back, ✕, phone fullscreen);
  - the player's volumes;
  - translations into the first nine languages on arrival, and later 80.
- Objective gates replace judgement: the hub's catalogue checker (49 checks on the page, more
  with the strip) and its session harness.
- Real bugs fixed whatever the wall decides: the storage clash with Shardfall (shared origin) and
  the panic on a lost GPU device.
- Provenance on the page: model, effort and harness tags.

## 8. Risks

| Risk | Mitigation |
|---|---|
| The container's browser can't verify the page | Native checks plus the static checker here; the browser checks on the owner's GPU machine. `hub:session 0` until the harness has passed somewhere real |
| A hook game slips into Shardfall's session path | Stage 2 gates it to Shardfall's scenes; Stage 4 replaces it with the hook layer |
| Page size: 13.45 MB now, about 18.4 MB with fonts, more with translations | Only the fonts its languages need; a size line in the package script; 25 MiB is the limit |
| Readiness within 20 s with up to 4 copies on one page | Upstream's fixes come with the sync (wait not poll, low quality on CPU, round logic every 50 ms); `ready()` before the warm-up |
| `dist/` grows by about 5 MB a build (committed) | One file at a time (`build-game.sh`); history grows. The owner may later move `dist/` to releases |
| Shardfall's history in our repository (merge commit) | About 44 MiB once; every later sync is cheap |
| Theme and fonts order (`App::new` runs `lang::init` and `game_style` first) | Title and settings captures before and after, Stage 2 |

## 9. The `/goal` and the effort level

**Effort: `xhigh`** (Claude Opus 5.5):
- **Why not lower:** Stage 2 is a 25-file merge with silent breaks, and Stages 3–4 touch most
  crates. The trial merge showed the subtle failures that need careful work (a tool name clash,
  a packer step, a hidden session path). The wall also doesn't keep Shardfall-engine games made
  at medium effort.
- **Why not higher:** most of the merge is "take both" with checks to prove it, so `max` costs
  more without a clear gain.
- **Provenance:** Black Tap was implemented at `xhigh`, so `hub:effort` stays true.

**Size:** Stage 1 small; Stage 2 about one session (2–4 h of resolving, 1–1.5 h of checks);
Stage 3 the largest (the line book); Stage 4 about one session, plus a GPU browser to finish.
Set the `/goal` running and expect it to take several hours.

The goal (2,875 characters, plain ASCII; a `/goal` must start the message and its text is capped
at 4,000):

```text
/goal Execute docs/UPDATE_PLAN.md: read it whole first, with AGENTS.md and docs/PROGRESS.md. Bring Assassin's Keg: Black Tap onto shardfall's engine at d199a74 and up to the 52in1 game standards (Catalogue v1, Languages v1, Session Protocol v1): Stages 1-4 in order, each its own PR into main, each merged by you when its checks pass (Stage 2 with a merge commit, never a squash, so d199a74 stays an ancestor; delete the graft after).

Rules:
- The plan's Decisions (section 5) stand unless I said otherwise here. Log each call in docs/BUILD_LOG.md; changes to PLAN.md also go in its section 17.3.
- Keep AGENTS.md's key rules: same inputs and seed give the same state, SimState stays Clone, no threads, blocking or files on wasm32, no image or audio files committed. The hub covers are built into target/hub/package, never committed.
- Every PR: scripts/check.sh (--full in Stages 2 and 4), clippy -D warnings native and wasm32, scripts/check-wgsl.sh after WGSL changes. A PR that changes the browser build rebuilds dist/ with scripts/build-game.sh and runs node scripts/browser_check.mjs. This container's Chrome 158 fails 4 of 10 browser checks for any build (BUILD_LOG 2026-11-28): compare with the committed dist/, don't chase them, and don't pin another browser.
- Use the hub's public checker: https://52in1.com/lib/hub/catalogue-check.mjs (session.js and harness.html sit beside it).
- Never push to michaelcrosato/52in1 or run its ingest: Stage 5 is mine.
- A Shardfall session path must never run for Black Tap.

Done when:
1. main has d199a74 as an ancestor; our old pav_ui is crates/pav_front; ENGINE_UPSTREAM.md lists our changes against d199a74; scripts/check.sh --full is green; the Windows .exe still smokes under Wine.
2. scripts/hub-package.sh writes target/hub/package/games/assassins-keg-black-tap.html (under 25 MiB) and covers/assassins-keg-black-tap/0-2.jpg, and catalogue-check.mjs on that folder reports 0 failures and 0 warnings.
3. Every storage key Black Tap uses starts with blacktap; a lost WebGPU device shows a message (AIHub.fail() in a hub page) instead of panicking; PS and Create+Options do nothing; AIHubSettings music and effects volumes apply.
4. The player-facing text comes from Black Tap's own line book: the page carries a game-lines block, ?lang=en-XA and ?lang=ar-XB render in captures (ar-XB mirrored), and a missing translation shows English.
5. Sessions: hub:session 1 with parallel Rounds and at least 5 moments of 3-60 s, passed by the hub's harness in a real WebGPU browser; or, with no such browser here, hub:session 0, the session layer behind a flag with native tests, and the reason logged.
6. docs/BUILD_LOG.md, docs/PROGRESS.md and ENGINE_UPSTREAM.md are current, and the Stage 5 hand-off note says what I need to do to put the game on the wall.

Or stop after 60 turns, with a report of what is done and what is left.
```
