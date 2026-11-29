# Build log — Assassin's Keg: Black Tap

Newest first. Each entry: what was built, how to verify it (exact commands), decisions and why,
open problems. This file and the ticks in `PLAN.md` §14 are the memory across context
compactions: after any restart read §14, then the top of this file, then `git log -20`.

---

## 2026-11-29 — Touch play on phones (portrait and landscape); game nights on (build 2)

The owner's `/goal`: sessions on; touch-only devices played in portrait (9:16) and landscape
(16:9), the mobile UI redesigned where needed, touch an add-on that never changes pad or mouse
and keyboard play; swipes dismiss, multitouch, context pop-ups, simple assists; then replace the
build on 52in1.

**Built**
- **`pav_front::touch`** (the kit): a game's `[touch]` layout in `bindings.toml` (main buttons
  and small ones per context, `foot` or `ship`; the assist bit; run, confirm, skip and map
  actions). Each finger keeps one role until it lifts: a floating move stick where the left
  thumb lands (past the rim it follows; at the rim on foot it holds `run`), a look drag
  anywhere else, a button (held while touched; `toggle` buttons flip), or a pop-up.
  - **Context pop-ups:** the game's prompts become pills above the buttons (portrait) or beside
    them (landscape); a prompt that names a gesture rather than a button ("Raise the sails")
    shows as words instead. A cinematic gets a hold-to-skip pill, the map a Close pill; the
    game's choices (plunder tiles, results) are tapped where they are: a tap on another choice
    steps the focus there, a tap on the chosen one confirms.
  - **Flicks:** a quick swipe that starts on a toast, a subtitle, a banner or the objective
    dismisses it until it leaves the screen (`hud::touch_targets`, `hud::without_dismissed`);
    in a menu a flick is Back.
  - **Sizes from the shorter side** (68 "mm"): the controls keep their size in both
    orientations. Landscape: small buttons along the top beside pause and the map; portrait:
    above the stick. `cargo test -p pav_front --lib touch` checks every control is on screen and
    none overlap, in 16:9 and 9:16, and the roles, holds, toggles, flicks and taps.
- **The UI scales by the shorter side** (`pav_front::pixels_per_point`): a portrait phone is
  1080 × 1920 points, so text keeps its size when the phone turns; landscape and desktop are as
  before. The HUD keeps clear of the controls (`HudEnv::touch`), leaves its prompts and hint
  bars to touch, moves the compass and the objective under the top row, keeps portrait
  subtitles above the ship's widget, and on narrow screens wraps the objective, sets tiles two
  to a row, stacks the results' panel and its choices, and puts the pause card under the menu
  (`cargo test -p pav_front --test raster overlays_fit_a_portrait_phone`).
- **Phones play:** a tap on the game leaves attract for the title, "Tap to start" (no hint bars
  after a tap), a tap opens the menu; taps count as activity. The ☰ button keeps its menu.
- **The app** (`pav_app/src/app/play.rs`): touches go to the touch layer in play (stick, look as
  an impulse, buttons, the assist bit into the `InputFrame`) or are taps in menus. Fixed on the
  way: a tap in play was also a mouse click, which pressed Attack.
- **Assists** (Black Tap, `b::TOUCH`, bit 21: held only while the player plays by touch, so
  replays keep them and pads never see them): the light attack swings by itself at a foe that
  is fighting the player within 2.6 m (never an assassination, never an unaware guard); Fire
  at the helm turns the guns on the nearest enemy ship or battery within 160 m, wherever the
  camera looks; the pistol's lock widens from 25° to 40°. Two tutorial prompts say the touch
  gesture. `cargo test -p blacktap --test touch` (3 tests, each against the same moment
  without the bit).
- **Sessions on** (`"session": 1`): 52in1's harness (`node scripts/hub-check.mjs` in a 52in1
  checkout) passes parallel and moments at 1 and 2 players and with the host leaving. Chrome 158
  keeps a WebGPU device alive with its compositor on lavapipe's Vulkan (`--use-vulkan=native
  --use-angle=vulkan --disable-vulkan-surface`, `VK_ICD_FILENAMES=…/lvp_icd.json`); the old
  flags put it on SwiftShader, where the device died (2026-11-28). The harness's "on its own: it
  draws its screen" can't pass here: screenshots show a blank page with these flags, even for a
  20-line WebGPU page, and a software frame outlasts its 30 s.
- **Catalogue:** the `touch` tag (it plays by touch alone) replaces `vehicles` (five at most),
  and `touch` joins the controls.
- **Tools:** `pav front screen=hud touch=true width=540 height=960` draws the controls over the
  HUD and returns their layout.
- **On the wall (build 2):** `scripts/hub-package.sh --build v2` from `main` (#10), in 52in1 as
  its nightly replaces a build: the old page and strip out, the new one in with the old date (the
  slug, votes and place in Newest kept), 686 lines and the catalogue entry translated into nine
  languages (Sonnet 5.5 at medium, $5.37), `pnpm test` green on Node 24, hub-check's six session
  cases passed on the final page; 52in1 `6337bdc0`, live (the old address answers 404). Its
  page replaced again from `main` after #12 (a tap clicks when it lifts), same name and date:
  52in1 `d7a649be`, live; its 686 lines retranslated ($5.29: a game's translations live in its
  page, so a freshly packaged page starts with none).

**Verified**
- **On a real phone:** the owner played build 2 from 52in1 on their phone (2026-11-29): "the
  game runs and plays fine with the mobile controls".
- `scripts/check.sh --full`: all green, 800 tests (each Round x 5 seeds, the Tab x 3, every
  moment x 5, 30 min of attract): pad and keyboard play is what it was.
- `node scripts/browser_check.mjs dist/…html out/browser`: 23 of 23: desktop; a landscape phone
  (attract, ☰); a portrait phone (attract → a tap → the title → a tap → the menu); and **touch
  play in a game on a landscape and a portrait phone**, through Chrome's own touch events (the
  path a phone's browser takes): New Game; two fingers at once, a thumb on the stick and one
  turning the view, and the touch controls show with the stick at 0.71; a tap on their pause
  button pauses; a swipe in the pause menu goes back to the game; no console errors. The app
  publishes `data-touch` ("on PX,PY SX,SY": the pause button in CSS px, the stick) for it.
- Fixed by that check: outside play a tap clicked where the finger landed, so a swipe that began
  on a menu row opened it (Settings); a tap now clicks when the finger lifts without travelling.
  A swipe is a finger that travelled far before it lifted, at any speed: on the software GPU a
  frame takes seconds, and the app saw a quick swipe's lift seconds late. The check ignores
  Chrome's "Ignored attempt to cancel a touchstart" there (the page stuck in a seconds-long
  frame), which a phone at speed never shows.
- Captures (`pav front screen=hud touch=true`, 540x960 and 960x540) at sea and on foot, of the
  title, pause and settings in portrait, and of the tiles and results overlays: looked at.

**Decisions**
- Touch's buttons are the game's data (`[touch]`), not code: another game on the kit names its
  own. Prompts stay the game's (no touch-only prompts), drawn as pop-ups.
- Assists only where they are simple and the rules are already there (the attack's target, the
  guns' bearing, the pistol's cone); no auto-counter, no auto-parkour.
- Auto-run is the stick's rim on foot only: at the helm the stick sets the sails.
- In landscape the optional objectives stay on the pause menu's objectives screen under touch
  play (the buttons need the right side's height).

---

## 2026-11-29 — Stages 2–4 in `main` (squashed); Black Tap on the 52in1 wall (Stage 5)

**Done**
- **PR #8 squash-merged** as `3f82c89`, on the owner's word ("squash it"): the repository allows
  only squash merges. `main`'s tree is #8's head exactly, but shardfall's `d199a74` is not an
  ancestor of `main`; the next engine sync grafts first (`ENGINE_UPSTREAM.md`, checked:
  `git replace --graft 3f82c89 e8754b8 d199a74` makes `d199a74` the merge base with upstream).
  The goal's "each stage its own PR, Stage 2 with a merge commit" was not met; the owner chose
  the squash (`docs/ESCALATIONS.md`).
- **Stage 5, on the owner's `/goal`** ("send it to 52in1 ... as Claude Opus 5.5 xhigh built"),
  in `michaelcrosato/52in1` by its `CLAUDE.md` and `docs/HUB_HANDOFF.md` §3–4:
  - the package of 2026-11-29 (`hub-package.sh --model "Claude Opus 5.5" --effort xhigh`, built
    from `035fd6a`, the code `main` now holds): `pnpm ingest` brought in
    `games/assassins-keg-black-tap.html` (19.3 MB) and its three covers;
  - the wall credits it to Claude Opus 5.5, effort xhigh, Claude Code (`data/games.json` after
    `scripts/scan.mjs`);
  - `translate.mjs --games` (667 lines) and `--catalogue assassins-keg-black-tap` into the first
    nine languages with Sonnet 5.5 at medium: $5.22 in all, no line left in English;
  - `pnpm test` on Node 24 (the version its builds use): 1222 pass, 0 fail (on this container's
    Node 22 one test fails only for the Node version);
  - a PATCH-NOTES "New games:" line; pushed to 52in1's `main` as `287436e4`, which deploys
    52in1.com.

---

## 2026-11-29 — Stage 4: 52in1 sessions (parallel Rounds and eight moments), behind a flag

**Built** (`docs/UPDATE_PLAN.md` §6, Stage 4; AI Hub Session Protocol v1)
- **A session layer any hook game can use** (`pav_core::games`).
  - A game registers it with `Entry.with_session(fn() -> SessionInfo)`: the parallel round's
    scene from the hub's seed, its minutes, and its moments.
  - `MomentDef { id, verb, seconds, goal_en, scene, lasts }` and `SessionInfo::check()` hold the
    protocol's rules: a verb from its list, 3–60 s, a goal of at most 60 characters, distinct ids,
    none or at least five.
  - The game answers `Game::session_status` (progress, a label, finished) and
    `Game::moment_outcome` from its own state, so copies and replays agree.
- **The driver** (`pav_app::session::HookRound`), for a hub page whose start scene is such a game:
  - `connect()` with the page's modes, then the round's scene built from the seed and held, then
    `ready()`, a 3-2-1 countdown, progress about once a second, and one result: `{time}` when a
    parallel Round is finished, `{score}` at time-up, `{won, time}` for a moment. Nothing after
    `end`.
  - In a session the front end stays in play mode: no title, menus, pause, attract, kiosk or
    quitting, and saved progress is neither read nor written. CPU adapters get the Low preset.
  - Shardfall's own round path (`round.rs`) still runs only when the start scene isn't a hook
    game, so it never runs for Black Tap.
- **Black Tap** (`games/blacktap/session.toml`, `crates/blacktap/src/session.rs`).
  - Parallel: Round 1 or Round 4, picked by the seed, 5 minutes. Scenes `blacktap/session/N`
    play one Round alone (the Tab doesn't flow on).
  - Eight moments from Round checkpoints (`blacktap/moment/ID`), each with its own clock that
    runs with the world, cleared or failed in the sim, with a CLEARED/FAILED banner and a time
    bar:

    | id | verb | s | from | the bot, 12 seeds |
    |---|---|---|---|---|
    | flotsam | collect | 40 | Round 1 @flotsam | 23–25 s |
    | gunboat | defeat | 60 | Round 2 | 29–45 s |
    | boarding | defeat | 30 | Round 2 @board | 10 s |
    | chapel | climb | 30 | Round 4 @chapel | 19 s |
    | leap | jump | 12 | Round 4 @leap | 3 s |
    | infiltrate | sneak | 20 | Round 6 | 3 s |
    | drye | defeat | 40 | Round 6 | 9 s |
    | dive | escape | 20 | Round 6 @dive | 9 s |
  - One new condition, `gunboat_sunk`; `level_check` checks `session.toml` too; five new lines
    (`hud.moment.time`, `moment.cleared`, `moment.failed`, `session.progress`,
    `session.finished`).
- **The flag.** `games/blacktap/web/hub.json` has every session tag (parallel and moments, 1–4
  players, 5 minutes, the goals, the eight moments) but keeps `"session": 0`, so the page is
  catalogue-only. `scripts/hub-package.sh --game blacktap --sessions` builds the `hub:session 1`
  page with the session client for the hub's harness; `scripts/hub_check.py --gpu` runs it on a
  GPU machine.
- **Round 2 fix** (`sea.rs`): fire or running aground could wear the TS Restraint to 0 hull without
  disabling it, and the next hit sank it, so "Disable the TS Restraint" could never be finished.
  Now the Restraint is checked every tick and is disabled, never sunk. Test
  `a_worn_out_restraint_is_disabled_never_sunk`.
- **The Stage 5 hand-off:** `docs/HUB_HANDOFF.md`, the owner's steps in order.

**Verified** (on `035fd6a`)
- `scripts/check.sh --full`: all green, 775 tests plus the long runs: every Round x 5 seeds,
  the Tab x 3, every moment x 5 seeds with the bot (all cleared) and left alone (all failed),
  the parallel Rounds x 5 seeds, 30 min of attract. Clippy native and wasm32 clean; no WGSL
  changed.
- New tests: `crates/blacktap/tests/session.rs` (the hub file matches the code; the same seed
  gives the same set-up and state hash; the bot clears every moment within 80% of its time; the
  shortest moment left alone fails; a parallel Round reports progress, finishes and doesn't flow
  on) and `pav_app`'s `session::tests` (the protocol against a stand-in game: progress, one
  `{time}`, `{score}` at time-up, a moment won and lost, seeds and scenes, nothing after `end`).
- `scripts/hub-package.sh --game blacktap`: the hub's checker reports 0 failures, 0 warnings,
  83 checks. The page is 19.3 MB (73% of 25 MiB) and the covers are 1920x1440 baseline q90.
  With `--sessions`: 0 failures, 0 warnings, 111 checks.
- The hub's harness on SwiftShader (Node Playwright, one parallel and one moments case): hello
  with both modes and seats 1–4, `ready` with no key press, the countdown, seeded
  `Math.random`, a progress report, the welcome naming the moment; then Chrome 158 destroyed the
  device at about 2 s and the game called `fail()`.
- `dist/` rebuilt (19.3 MB); `node scripts/browser_check.mjs`: 6 of 10, the same four Chrome 158
  failures as the committed page (BUILD_LOG 2026-11-28).
- The Windows `.exe` (`scripts/build-windows.sh`, `scripts/smoke-windows.sh 40` under Wine +
  lavapipe): boots to the title, attract at 10.8 s, `blacktap_settings.json` saved beside it, 0
  errors.

**Decisions**
- **`hub:session 0`, the layer behind a flag** (the goal's fallback): the protocol needs the hub's
  harness to pass in a real WebGPU browser, and this container has none. Its Chrome 158 destroys
  a WebGPU device that draws under SwiftShader, and the goal rules out pinning another browser.
  The steps for a GPU machine are `docs/HUB_HANDOFF.md` §2.
- Parallel uses Rounds 1 and 4 only: the bot finishes them in 23–26 s and 50 s on every seed.
  Rounds 2, 3, 5 and 6 vary too much with the seed (90 s to 10 min) for a race.
- Moments dropped: "silence a battery" (the bot needs 73–84 s on 2 of 12 seeds), "escape to the
  open sea" (47 s) and "disable the Restraint" (39–45 s), too close to the 60 s cap.
- `MomentDef.lasts`: a moment still going at time-up counts as cleared, for "survive" goals as
  the spec allows. None of Black Tap's use it.
- `pav_app`'s session tests use a stand-in game: building Black Tap's scenes there swaps the
  global line book and raced the menu tests.

**Open**
- Sessions turn on only after the hub's harness passes on a GPU machine (`docs/HUB_HANDOFF.md`).
- The moments' time limits come from the bot. A first-time player may need longer for `gunboat`,
  the tightest (the bot uses up to 75% of its 60 s).

---

## 2026-11-29 — Stage 3: AI Hub Catalogue v1 and Languages v1

**Built** (`docs/UPDATE_PLAN.md` §6, Stage 3)
- **The 52in1 package.**
  - `scripts/hub-package.sh --game blacktap --model "Claude Opus 5.5" --effort xhigh` writes
    `target/hub/package/games/assassins-keg-black-tap.html` and
    `covers/assassins-keg-black-tap/0–2.jpg`, plus `target/hub/HANDOFF.txt` beside it.
  - The head comes from `games/blacktap/web/hub.json`: Action; third-person, stealth, vehicles,
    comedy, gamepad; source and series; `webgpu required`; `hub:session 0` (Stage 4).
  - The strip comes from native captures (`scripts/hub_covers_native.sh`): the title, a Second
    Round broadside, ashore in the Fifth.
  - `pack_single_html.py` learnt catalogue-only pages, `hub:source`/`hub:series` and 3–60 s
    moments.
- **Languages.**
  - Black Tap has a line book of 663 lines: its own, lines made from its data, and the UI kit's
    `front.*` lines.
  - Every word players read goes through it: `t!`, `data_line`, and `Said` for text kept in game
    state.
  - The kit draws any of the hub's scripts (`set_script_fonts`) and mirrors right to left.
  - `dist/` now packs the book and the fonts (19.1 MB).
  - How it works: `docs/LANGUAGES.md`, "Games on the hook".
- **The hub's rules.**
  - Every storage key is `blacktap_*` or `blacktap.*`.
  - A lost GPU device stops drawing and says so (`AIHub.fail()` in a hub page) instead of
    panicking.
  - The PS button and Create+Options mean nothing to the game. Black Tap had the touchpad on
    gilrs's Mode, which is the PS button.
  - 52in1's music and effects volumes multiply the game's.

**Verified**
- `scripts/check.sh`: all green (762 tests).
- New tests:
  - `crates/pav_front/tests/lines.rs`: every `t!` id is in the book and every line is used; in
    ar-XB the pointer hovers the menu on the right;
  - `crates/blacktap/tests/lines.rs`: the same for the game's lines, data-line families,
    blanks, and Round 2 played in `en` and `en-XA` to the same state hash;
  - `crates/blacktap/tests/translations.rs`: a missing, empty or broken translation shows the
    English;
  - the hub's buttons and volumes (`pav_app`);
  - the ignored long runs (`cargo test -p blacktap -- --ignored`), 10 of 10.
- English output is pixel-identical: all 43 of the kit's test screenshots and the Round 2 HUD.
- `pav front screen=title lang=en-XA` / `ar-XB` (mirrored, Arabic letters joined) / `zh-XC`,
  and the HUD the same, read through.
- **The hub's checker on the package: 0 failures, 0 warnings, 83 checks** (strip included,
  compared with the 3,235 games on the wall). The page is 19.1 MB, 72% of the 25 MiB limit, and
  its head is in the spec's order with the `game-lines` block after the tags.
- `node scripts/browser_check.mjs`: 6 of 10, as before (Chrome 158). The device loss is now a
  message, with no CRASH.

**Decisions**
- Battery markers now say "West Battery", "Mortar Tower" (whole lines), not "west battery", so
  translators don't see an internal key.
- In right-to-left languages the D-pad follows the arrows as drawn.
- Lost-device handling stops the app with a message. It doesn't try to rebuild the device.

**Open**
- The kit picks HUD tool icons and ship weapon arcs by matching the game's English names, so in
  a translated language they fall back to a star or the default arcs. Fixing it needs a key in
  `pav_core`'s UI model.
- 3D sign text in the Drydock stays English: the renderer's own font, as `docs/LANGUAGES.md`
  says.

---

## 2026-11-28 — Stage 2: the engine synced with shardfall `d199a74`

**Built** (`docs/UPDATE_PLAN.md` §6, Stage 2)
- Shardfall's 34 PRs since `0098196` (#75–#107) merged in with a merge commit (`5e19beb`), so
  `d199a74` is an ancestor of `main`.
  - It came in on a local graft (`git replace --graft 514fc6f 0098196`), deleted after.
  - What came: `lines` (languages), the plaza and splash, controller-first input, upstream's
    `pav_ui`, the 52in1 plumbing (`hub`, `round`, `coop`, moments), #76 patched copies'
    materials, #78 the campaign bot.
- 25 files conflicted, as the trial predicted. Their resolutions are in the merge commit's
  message and `ENGINE_UPSTREAM.md`, "The sync with `d199a74`".
- Breaks git didn't flag, fixed:
  - a 52in1 session ran Shardfall's round for any page; now only when the page starts on
    Shardfall;
  - `capture` would draw Black Tap's HUD by default; a hook game draws it only with `ui=true`;
  - `build-game.sh` failed on the packer's icon step; `--icon` now gives the page its own
    icon;
  - the page would carry Shardfall's line book and fonts (`build-web.sh --no-lines` until
    Stage 3);
  - `zones::Label.lean` in `structures.rs`;
  - `pav_app`'s `touch` moved to `pav_ui`;
  - `check.sh` tests `pav_ui` and `pav_app`, and its WGSL base is `d199a74`.
- `dist/` rebuilt: 13,963,235 bytes (+0.5 MB of engine code). `README.md` links it.

**Verified**
- `scripts/check.sh --full`: **all green, 17 m 23 s**:
  - fmt, clippy `-D warnings` native and wasm32, WGSL;
  - tests **763 passed, 0 failed, 15 ignored** (612 before: upstream's tests plus `pav_app`'s and
    `pav_ui`'s);
  - each Round × 5 seeds, the whole Tab × 3, 30 min of attract.
- Captures against the pre-merge build (title, Rounds 1–6 at tick 240, Round 2's HUD): identical,
  except Round 5 (RMSE 0.017).
  - There, a dithered patch on the sand between camera and player is gone: upstream's "keep the
    ground" in `cut_away` (#83/#84) stops the occluder fade from dithering the floor.
- `node scripts/browser_check.mjs`: 6 of 10, the same as the committed build. The 4 failures are
  the container's Chrome 158 (2026-11-28 entry).
- Windows: `scripts/build-windows.sh` 2 m 54 s, `shardfall.exe` 91,764,361 bytes (+7.5 MB: the Noto fonts
  native builds now carry); `scripts/smoke-windows.sh 30`: scene `blacktap`, title 2.4 s, boot 4.1 s,
  attract 11.1 s (DEMO PLAY over the Second Round), 0 ERROR / WARN / CRASH.

**Decisions** (the plan's decision 8)
- The start scene is the first game with a front end, else upstream's splash and plaza.
- A game's camera hint skips the height and front cuts (as before); `max_reach` limits the engine
  rig only.
- Two UI crates, two rumble paths, two settings stores and two UI tools stay side by side for now
  (`ENGINE_UPSTREAM.md`).

---

## 2026-11-28 — Stage 1 of the update plan: our UI kit is `pav_front`, the base is findable

**Built** (`docs/UPDATE_PLAN.md` §6, Stage 1)
- `crates/pav_ui` → `crates/pav_front`, with every reference: crates, `use` paths, `scripts/check.sh`
  and the current docs. Its egui ids now say `pav_front_*`.
- The kit's tool `ui` is now `front` (`front screen=pause_map family=xbox`), and `capture ui=true`
  is unchanged. Why: shardfall's engine brings a different crate named `pav_ui` and a tool named
  `ui` of its own (Stage 2).
- The engine's base is findable again. `ENGINE_UPSTREAM.md` explains that the import commit
  `79061e4` was squashed into PR #1, and how to compare with shardfall's `0098196` (the remote
  `up`). `scripts/check.sh` compares the shaders with `0098196` when it is fetched, and otherwise
  always runs the WGSL check.
- `PLAN.md` §17.2 and §17.3 record the plan's decisions 1 and 2:
  - localisation and hub sessions are allowed, while in-game co-op and touch stay out;
  - the 52in1 package is delivered from `target/hub/package/`, onto the wall only on the user's
    word;
  - item 15 records the rename.

**Verify**: `scripts/check.sh`: all green in 7 m 18 s (fmt, clippy native and wasm32, WGSL, 612 tests
 passed, 0 failed, 14 ignored: the counts before the rename).

**Decisions**
- `dist/` is not rebuilt for this PR. The rename changes the wasm's symbol names, not what the game
  does, and a rebuild would add about 13 MB to history for an identical page. Stage 2 rebuilds it.

---

## 2026-11-28 — A plan: the engine at shardfall `d199a74` and the 52in1 game standards

**Built**
- `docs/UPDATE_PLAN.md`, from a review of shardfall at `d199a74` (34 commits since our base
  `0098196`) and of the 52in1 hub at `37e2d82`:
  - what upstream added;
  - a trial merge;
  - the hub's standards mapped to Black Tap;
  - decisions with defaults;
  - five stages, the benefits, the risks;
  - the `/goal` for Stages 1–4 (2,875 characters) and the effort level (xhigh).
- `scripts/smoke-windows.sh`: Codex's review of #5 (a non-root user without `/run/user/<uid>`
  was stopped before Wine). It now warns and lets Wine try its fallback. Checked as root and as
  `nobody`.

**Found**
- **The vendoring commit `79061e4` is not in `main`'s history.** PR #1 was squash-merged as
  `514fc6f` onto `3815fea`.
  - So `ENGINE_UPSTREAM.md`'s `git diff 79061e4` fails in a clone, and `check.sh`'s WGSL trigger
    always runs.
  - A sync must graft `514fc6f` onto `0098196` (plan, Stage 1).
- **The trial merge** (scratch clone; numbers in the plan's §3):
  - 28 conflicted files, 1,558 of their 2,127 lines being two different crates both named
    `pav_ui`. After renaming ours to `pav_front`: 25 files, 38 hunks.
  - It compiled native and wasm32 after a one-line fix. Tests: 744 passed; 8 failed, all from a
    second `ui` tool, and they pass once ours is renamed.
  - Breaks git doesn't flag: `build-game.sh`'s `--icon` against upstream's emblem step, and a
    52in1 session starting a Shardfall round.
- **The hub's checker** (`lib/hub/catalogue-check.mjs --offline`) on our `dist/` page: 8 ✗ and
  2 !. Missing: the `hub:` tags and the `game-lines` block.
- **A real clash on the wall:** `pav_app`'s `shardfall_save`/`_prefs`/`_looks` storage keys
  against Shardfall v10's, on 52in1's one shared origin.

**Decisions**
- The plan lives in `docs/`: a root `plan.md` would collide with `PLAN.md` on Windows and macOS,
  whose file systems ignore case.
- Its §5 defaults stand until the user answers:
  - localisation and hub sessions allowed past `PLAN.md` §17.2, in-game co-op and touch still
    out;
  - the wall name `assassins-keg-black-tap.html`;
  - a merge commit for the sync;
  - `hub:session 0` until the hub's harness passes in a real WebGPU browser.
- Effort xhigh: the merge's silent breaks need care, `max` buys little on "take both" hunks, and
  it keeps `hub:effort` true to how Black Tap was built.

**Open**
- The user's calls: the §5 defaults; who merges PRs; Stage 5 (52in1 takes an outside game only
  on the owner's word); a WebGPU browser for the checks Chrome 158 can't run.

---

## 2026-11-28 — A new container set up and re-checked; the hook survives the toolchain race

**Found**
- The session hook failed at start, so nothing was built: the pinned toolchain (Rust 1.98.1)
  isn't in the image, and the MCP server's `cargo run` and the hook's rustup calls installed it
  at the same moment. rustup isn't safe to run twice at once: it was left half-installed
  (`components` listed only rust-std and rust-docs, no `bin/`), every `cargo` failed ("the
  'cargo' binary … is not applicable to the '1.98.1-…' toolchain"), `wasm-bindgen` and `pav`
  were never built and the `shardfall` MCP server didn't connect.
- Wine 9.0 aborted at start ("free(): invalid pointer"): the container has no `/run/user/0`, and
  Wine's fallback (a server directory under /tmp, named in `~/.wine/wineserver`) crashes (strace).
- The image's Playwright is now 1.63.0 with Chrome for Testing 158 (1.56.1 with Chromium 1194 on
  2026-10-18): see Open.

**Built**
- `.claude/hooks/session-start.sh`: after apt it waits while any process still runs rustup's own
  binary (a proxy such as `cargo` execs the real tool once its toolchain is in, so one still
  running is installing), for at most 3 min (a rustup that collided with another can hang for
  good); checks cargo, rustc, fmt and clippy with `RUSTUP_AUTO_INSTALL=0`; and reinstalls the
  toolchain if any is broken, up to 3 times (a failed install goes round again instead of ending
  the hook). With no toolchain it first gives the MCP server's `cargo run` 10 s to start the
  install, so the server still connects.
- `scripts/smoke-windows.sh` creates `/run/user/<uid>` (mode 700) when it is missing.
- This container, by hand: the toolchain reinstalled; `scripts/setup-linux.sh`'s missing packages
  (mingw-w64, `wine64`, `x11-apps`); `scripts/setup-game.sh` (wasm-bindgen 0.2.129, 63 s); `pav`
  (210 s); the creature compiler (`npm ci` and build, 3 s; its tracked outputs unchanged).

**Verified**
- `CHECK_WGSL=1 scripts/check.sh` on `fa596b3`: **all green, 7 m 31 s**: fmt, clippy `-D
  warnings` native and wasm32, WGSL through Tint (8 modules, 0 errors), tests **612 passed, 0
  failed, 14 ignored** (91 suites, the counts of 2026-10-18).
- `pav gpu` → llvmpipe (Mesa 25.2.8); `pav capture scene=blacktap/round/1` draws the brig at sea.
- `scripts/build-windows.sh`: 3 m 48 s, `shardfall.exe` 84,300,680 bytes (the 2026-10-19 size).
  `scripts/smoke-windows.sh 30` from a clean Wine state (no `/run/user/0`, no prefix): 13 boot
  stages ok, title 1.3 s, attract 13.4 s, 0 ERROR / WARN / CRASH; the screenshot is DEMO PLAY over
  the Second Round broadside; stdout's only errors are ALSA finding no sound card.
- The single-file HTML builds (`scripts/build-web.sh` with `build-game.sh`'s flags, to scratch:
  2 m 46 s, 13,452,612 bytes; the committed one is 13,452,628). Its browser check: see Open.
- The hook, run as a cloud session runs it (`CLAUDE_CODE_REMOTE=true`): a healthy toolchain →
  exit 0 in 1 s; `bin/` removed (this session's state) → reinstalled, exit 0 in 33 s; a `cargo`
  auto-installing as the hook starts (the MCP server's case) → the hook waits for it, exit 0 in
  22 s, and that `cargo` succeeds; a `cargo` arriving late, during the hook's own install (at 11,
  14 and 18 s) → exit 0 in 31–34 s with a healthy toolchain (that `cargo` failed at 11 and 14 s:
  in that order the server needs `/mcp`); a hung rustup (a `rustup check` under SIGSTOP) → exit 0
  in 185 s with the note. These runs caught two faults of the first version, both fixed above: a
  collided install ended the hook through `set -e`, and a collided rustup that hung (a panic in
  its disk thread) held the unbounded wait.
- Python's `venv` and pip work (the asset bench's tiktoken venv); crates.io, npm and the Ubuntu
  mirrors are reachable through the proxy.

**Decisions**
- The fix lives in the repo's hook, not in a cloud-environment setup script: this session runs in
  the user's Default environment, shared by all their repositories, and a new per-repo
  environment would have a limited network. The hook goes wherever the repo goes.
- `.mcp.json` stays `cargo run …` (it must keep working on Windows): the hook waits for the
  server's install rather than the server waiting for the hook.
- The hook still leaves the Windows cross-build and Wine to `scripts/setup-linux.sh`: 61 packages
  and 1.44 GB is too much for every session start, for an occasional job.
- No older browser for the check: getting 10/10 back means downloading Chromium 1194 beside the
  container's own, which the container's setup advises against. The user's call.

**Open**
- `node scripts/browser_check.mjs` fails 4 of 10 on Chrome 158 (idle → attract, ☰ → overlay, no
  console errors on desktop and on phone): about 2 s after boot the browser destroys the WebGPU
  device ("Device was destroyed" or "A valid external Instance reference no longer exists"), the
  next `createBuffer` with `mappedAtCreation` throws, and wgpu unwraps it (`webgpu.rs:2461`): the
  game panics. The committed `dist/` (10/10 on 2026-10-17) fails the same way. A 20-line plain-JS
  page reproduces it: a device lives 10 s untouched but is destroyed 5–48 ms after it first draws
  to a canvas, in the headless shell and in new headless, with every flag set tried
  (`--enable-unsafe-swiftshader`, `--use-gl=angle`, `--use-webgpu-adapter=swiftshader`, without
  the Vulkan feature, `--disable-vulkan-surface`, `--disable-gpu-compositing`). Real Chrome or
  Edge on a GPU is most likely unaffected, unverified. Until the browser is fixed or pinned, only
  the boot to the title, the saves and the reload still mean something in this check.
- The game panics on a lost WebGPU device instead of saying so; a real GPU reset would do the same.
- The `shardfall` MCP server didn't connect this session (the toolchain was broken when it
  started); with `pav` built, `/mcp` reconnects it.

---

## 2026-11-02 — No more Vercel: the self-contained HTML is the distribution

**Built**
- The user's call: distribution and testing use the committed single-file HTML in `dist/`, not
  Vercel. `CLAUDE.md`'s "Deploying to Vercel" became "Distribution": no Vercel deploys, and a PR
  that changes what the browser build runs rebuilds `dist/` (`scripts/build-game.sh`), runs the
  browser check and commits it. `AGENTS.md`'s PR rule and `docs/PROGRESS.md` say the same.
- `vercel.json` cut to the guard alone (`"git": { "deploymentEnabled": false }`);
  `scripts/build-vercel.sh` (its build command) removed.

**Verify**: docs only. The `dist/` file (2026-10-17) is still current: every commit after the
one that built it changed only docs and `vercel.json`.

**Decisions**
- `vercel.json` stays while the Vercel project may still be linked to the repo: without it,
  Vercel's default would deploy every push. Delete it once the project is removed on Vercel.
- `docs/ENGINE_README.md` (shardfall's README, vendored) keeps its Vercel section: history.

---

## 2026-10-22 — Vercel deploys only on request

**Built**
- `vercel.json`: `"git": { "deploymentEnabled": false }`, so a push to GitHub never deploys.
- `CLAUDE.md`, "Deploying to Vercel": the rules, and the one way to deploy (the Vercel
  connector's `create_deployment` from `main`, production). `AGENTS.md`'s PR rule no longer
  mentions pausing deployments.

**Decisions**
- The Vercel project name `ac4-cco55-shardfall` is Vercel's default, the repo's name. This
  session had no Vercel connector to confirm it, so check it the first time you deploy.

---

## 2026-10-19 — The Windows `.exe`: built and smoked under Wine (Phase 10's last item)

**Built**
- `scripts/build-windows.sh` on `main` (`f71af5e`): `cargo build --profile dist --target
  x86_64-pc-windows-gnu -p pav_app -p pav_tools`, cold, **5 m 45 s, 0 warnings**.
  `target/x86_64-pc-windows-gnu/dist/shardfall.exe` 84,300,680 bytes (sha256 `62eab9b8…19d`),
  `pav.exe` 72,953,747 bytes. The `.exe` was handed to the user as a file, not committed.

**Verified**
- `scripts/smoke-windows.sh 40` (Wine 9.0 `wine64`, Xvfb 1600×900, Vulkan on llvmpipe / Mesa
  25.2.8): `out/smoke/shardfall.log` — all 13 boot stages `ok`, `scene 'blacktap'`, `frontend:
  title` at 5.7 s, boot complete 13.7 s (cold: the Wine prefix's first Vulkan instance took
  3.4 s), `frontend: attract` at 20.5 s after the idle timeout; **0 ERROR, 0 CRASH, 0 WARN**.
  `out/smoke/screen.png` (at 40 s): DEMO PLAY over the Second Round broadside — the HUD, compass,
  objective, sail gauge, the Ballast bark, "PRESS ANY BUTTON", the Assassin's Keg badge.
- `scripts/smoke-windows.sh 7` (kept in `out/smoke_title/`): warm boot 3.0 s, title at 1.7 s,
  attract at 10.7 s, 0 errors; the screenshot is the title: logo, "Black Tap", "Press any key to
  start", the build ID `AssassinsKegBlackTap-W9`, keyboard glyphs (no gamepad under Wine).
- Native saves work on the Windows path: `blacktap_settings.json` and `shardfall.toml` are
  written next to the `.exe`.
- `stdout.txt`'s only error lines are Wine's ALSA layer finding no sound card in the container;
  the game logs "no sound output device; continuing silently", as designed.

**Decisions**
- No Windows-only fault turned up, so nothing changed in code: `scripts/check.sh` and a `dist/`
  rebuild weren't needed (the HTML is still current from `a0c43f3`).
- The `.exe` keeps the engine's file names (`shardfall.exe`, `shardfall.log`, `shardfall.toml`
  with a "Shardfall startup settings" header); the window, the title, the storage keys and the
  saves say Assassin's Keg. Renaming them touches the engine app, its scripts and docs for a
  cosmetic gain; left as is.

**Open**
- Wine + lavapipe proves boot, the front end, attract and saving; real Windows on the user's
  RTX cards (frame rate, DX12, gamepads, audio) is still unmeasured.

---

## 2026-10-18 — A new session: the container re-checked, the session docs point at the game

**Verified**
- Container: Rust 1.98.1 with the wasm32 and x86_64-pc-windows-gnu targets, mingw-w64, Wine
  9.0 (`wine64`), Xvfb, `xwd` and ImageMagick (for `scripts/smoke-windows.sh`), lavapipe
  (`pav gpu` → llvmpipe), wasm-bindgen 0.2.129, Playwright 1.56.1 with Chromium 1194 at
  `/opt/pw-browsers`, crates.io reachable through the proxy; the session hook had built `pav`.
- **`scripts/check.sh` on `main` (`514fc6f`) + these docs: "check.sh: all green", 12 m 24 s**
  (4 cores, cold clippy): fmt, clippy `-D warnings` native (nine crates) and wasm32, WGSL through
  Tint (every module 0 errors), tests **612 passed, 0 failed, 14 ignored** (91 suites; the same
  counts as `a0c43f3`), `docs_limits.rs` included.
- `main` is PR #1's head `e11f663` squashed (identical tree). `dist/` was built from `a0c43f3`;
  only `PLAN.md`, this log and `scripts/browser_check.mjs` changed after it, so it is current.

**Changed**
- `docs/PROGRESS.md` rewritten for this repository (it still described Shardfall), which
  Phase 10 asked for; a "This repository" section at the top of `AGENTS.md` and a pointer in
  `CLAUDE.md`, which §8.1 asked for. Both had been missed.

**Open**
- The Windows `.exe` (Phase 10, optional) has never been built or smoked.

---

## 2026-10-17 — Final verification: the gate, the browser build, the Definition of Done

**Built** (since the last entry)
- **Bodies stop blocking** (found by the full-level gate: seed 2 stood still in the fort for an
  hour of game time). Two escorts' corpses wedged the bot against Drye's guard: a dead character
  stayed a standing capsule, and steering ignores entity hits. Engine: `Sim::set_ghost` turns a
  character's capsule into a sensor (`Character.ghost`, kept through sleep and snapshots); every
  kill ghosts its body (`rounds::on_kill`). Test `ghosts_let_the_living_walk_through`
  (`pav_core/tests/movement.rs`). The bot trace can save states (`BT_SAVE_AT=600,700`) for
  `pav snapshot_load`, which is how the stall was found.
- Phone ☰: the front end took taps only as "any input", which phone taps deliberately aren't, so
  the button never opened the overlay; it now reads the tap first, and the app publishes the
  button's rectangle after drawing, in CSS pixels. Test
  `a_phone_tap_on_the_button_opens_the_menu_as_the_app_sends_it` (`pav_ui/tests/frontend.rs`).
- Buoyancy: `ships_ride_the_waves` (`pav_kit` naval) — hulls heave, pitch and roll on a sea and
  sit level on a flat one. Free roam's first convoy sails 30 s in.
- The engine's own demos follow the new core assets: store index and Library Hall regenerated
  (26 materials), the Store Showcase shows the eight new materials; `pav_tools` store tests.
- Docs: `README.md` (Source Information, how to play, controls, build and test, features,
  credits), `docs/ENGINE_ANALYSIS.md`, `docs/CONTENT_GUIDE.md` (every content kind with a worked
  example), `ENGINE_UPSTREAM.md` (every engine change, by crate).

**Verified**
- **`scripts/check.sh --full` on `a0c43f3`: "check.sh: all green (full)", exit 0, 21.7 min.**
  fmt; clippy `-D warnings` on the nine crates (native) and `pav_app` (wasm32); WGSL through
  Tint (every module 0 errors); tests: **612 passed, 0 failed** (14 ignored: the long runs and
  opt-in suites); long runs: `rounds` 6 passed (each Round × 5 seeds, 178 s), `full_level` 3
  passed (111 s), `attract_thirty_minutes_no_stalls` passed (≥ 5 seed sets, 0 stalls, 0 load
  errors, every segment ≥ 3 mechanics; 110 s). The run before it, on `c54c4f8`, failed on
  `full_level_seed_2` — the stall fixed above.
- `scripts/check.sh` (the quick gate) is the first half of the same run, green: fmt, clippy
  `-D warnings` on the nine crates (native) and `pav_app` (wasm32), WGSL through Tint (every
  module 0 errors), the tests of `pav_core pav_kit pav_ui blacktap pav_audio pav_tools pav_view`.
- Full level after the fix (`cargo test -p blacktap --test full_level -- --ignored`): seed 1
  **874 s**, seed 2 **782 s**, seed 3 **746 s** (Round 6 at 692 / 596 / 560 s).
- **dist** (`scripts/build-game.sh` on `a0c43f3`, committed in `c7976c3`):
  `dist/Assassins-Creed-IV-Black-Flag-AssassinsKegBlackTap-W9-2026-10-17-Claude-Opus-5.5.html`,
  13.5 MB (13,452,628 bytes; the wasm is 33.8 MB, 10.0 MB gzipped), one file:
  `<title>Assassin's Keg — Black Tap</title>`, the description and theme-color metas, an
  inline SVG keg-tap favicon, the wasm and glue inlined (no other loads).
- **Browser** (`node scripts/browser_check.mjs dist/…html out/browser`, Chromium 1194, WebGPU on
  SwiftShader, `file://`): **10/10 PASS** — desktop boots to the title; 11 s idle → attract
  (DEMO PLAY); a key in attract → the title; no console errors; settings saved to localStorage
  (`blacktap.settings`); after a reload the app finds settings and progress; phone boots into
  attract; a tap on the game stays in attract; tap ☰ → the minimal overlay; no console errors.
  SwiftShader drew 0.05 fps here (the gate was running beside it), so the script waits on
  wall-clock frames and now allows 3 minutes for a page load; the exit on the same frame is the
  front-end test's job (`any_input_leaves_attract_on_the_same_update_and_is_consumed`).
  Screenshots: `out/browser/desktop_title.png` (the title, the build ID, the browser's sound
  hint), `desktop_attract.png` (DEMO PLAY over the Second Round broadside, "PRESS ANY BUTTON"),
  `desktop_back_to_title.png`, `phone_attract.png` (only ☰ over the demo), `phone_menu.png`
  (Sound, Quality, About, Close). Looked at all five: no engine overlays, no placeholder text.

### §14 evidence map

| Box | Evidence |
|---|---|
| A1 Title, ID, naming | README header; HTML `<title>` and file name (above); About screen (`games/blacktap/credits.toml`, `crates/blacktap/tests/data.rs::front_end_info_is_complete` checks name, tagline and `AssassinsKegBlackTap-W9`); PR title "Assassin's Keg: Black Tap [AssassinsKegBlackTap-W9]" |
| A2 README | `README.md`: Source Information (model and effort from `get_session`, Phase 0 entry), how to play, controls, building and testing, features, credits, documents |
| A3 Engine analysis | `docs/ENGINE_ANALYSIS.md`: used, not used, built (ranked, files in `ENGINE_UPSTREAM.md`), source read, wrong docs and bugs, the one change (the `PlayFrame` data contract), `FEEDBACK.md` row |
| A4 Content guide | `docs/CONTENT_GUIDE.md`: every §16.3 kind, each example applied, checked with the tools and reverted (Performance entry) |
| A5 dist HTML | this entry: 1 file, 13.5 MB (≤ 25 MB), `file://` in Chromium, desktop and phone screenshots |
| A6 Final message | the session's closing message (§16.4: built, how to play, Source Information, engine analysis, limits, PR) |
| B1 Vendored, upstream list | Phase 0 entry (`79061e4` = shardfall `0098196`); `ENGINE_UPSTREAM.md` |
| B2 Registration, crates | `pav_core::games::register` (blacktap registers at runtime: `data.rs::every_scene_builds`, `pav play scene=blacktap/...`); `crates/blacktap`, `crates/pav_kit`, `crates/pav_ui` |
| B3 Hook v2; starter | Phases 1–3 entry (PlayFrame reaches view, app, tools); `pav_core/tests/games.rs::the_starter_bot_wins_on_ten_seeds`, `standing_still_gets_caught`, `snapshots_rewind_and_replays_are_exact` |
| B4 Input, bindings, glyphs | `InputFrame.look/triggers` (Phases 1–3); `pav_ui/tests/data.rs::blacktap_bindings_match_the_plan`, `glyphs_follow_the_device`; `out/ui/glyphs.png`, HUD sheets for DualSense/Xbox/keyboard |
| B5 Cues and banks | `pav_audio/tests/bank.rs::sound_bank_parses_with_every_cue`, `render.rs::every_cue_is_audible`; `blacktap/tests/vfx.rs::visual_cues_have_a_look` |
| B6 Zones, bombs | `games.rs::zone_events_reach_the_games_post`, `hook_games_can_turn_the_bombs_off` (Tab entry) |
| B7 Persistence | `blacktap/tests/persist.rs`, `pav_ui/tests/data.rs::settings_round_trip`; browser: "settings saved to localStorage" (`blacktap.settings`), "after a reload the app finds settings and progress" |
| B8 Checkpoints | `games.rs::checkpoints_live_outside_the_state` |
| B9 Dev/kiosk, branding | `pav_app` `--dev`/`?dev=1` and `--kiosk`/`?kiosk=1`; `frontend.rs::kiosk_starts_in_attract_and_returns_after_a_minute`; window title, log and storage keys say Assassin's Keg (`blacktap.*` in the browser check) |
| B10 Culling, LOD, shadows, presets | Performance entry (`tour stats=true` table, `out/tour/seam_lod60.png`); `pav_view/tests/quality.rs`, `atmos.rs::the_far_plane_reaches_the_horizon` |
| C1 Ocean, buoyancy, swimming | `atmos.rs::the_gpu_ocean_moves_like_the_simulation`; `naval.rs::ships_ride_the_waves`; `traversal.rs::swimmer_rides_the_waves`, `swimmer_dives_and_resurfaces` |
| C2 Atmosphere | `atmos.rs::the_atmosphere_reaches_the_scene`, `a_setting_sun_lights_from_above_the_horizon_and_lightning_flashes`, `sea_and_sky_render`; `vfx.rs::lightning_strikes_on_a_schedule_in_heavy_rain_only`; storm finale capture (`out/vfx/storm_escape.png`) |
| C3 Islands | `pav_core/tests/island.rs` (5); the tour sheet (`out/tour/tour.png`) |
| C4 Structures, materials | `structures.rs::every_kind_builds_with_flags_and_walkable_roofs`, `the_yard_has_every_kind_and_lines_rest_on_roofs`; 26 core materials (store test) |
| C5 Tab I layout | Phases 2–5 entry; `data.rs::level_check_passes` (every mission's markers, dialog lines and routes resolve) and `pav level_check` on `blacktap/round/6` clean; the full level by the bot |
| C6 2.5D nav | `pav_core/tests/nav25.rs` (9); guards and the bot path with it (Tab entry) |
| D1–D7 Sea | Rounds 2–3 by the bot × 5 seeds (gunboats, Restraint, boarding, fort, mortar); `naval.rs` (`beam_reach_is_fastest_and_irons_slowest`, `ships_ground_on_shallows`, `weapon_by_bearing`), `ballistics.rs` (2); `determinism.rs::sea_battle_is_exact`, `boarding_is_exact`; Drydock `sea_pads`, `boarding_the_hulk_with_dummies_about`; attract segments log brace, telegraph, disabled, boarding_won |
| E1–E2 Traversal, perches | `traversal.rs` (16 + swimming); Drydock `traversal_and_combat_pads`; Rounds 4 and 6 (survey, Leap of Spirits, dive) |
| E3 Combat, tools | `combat.rs` (tokens, counters, the assassination matrix, falls, pistol); Drydock pads; attract logs counter, finisher, nightcap_dart |
| E4 Perception, heat | `perception.rs` (3); `determinism.rs::stealth_section_is_exact`; Round 5 × 5 seeds |
| E5 Brains, crowds | Phases 2–5 entry; Round 5–6 crowds; `pav perception` |
| E6 Gull Sight | x-ray silhouettes (Phases 1–3); `gull_palette` follows Settings → Accessibility → Colour-blind; `vfx.rs::gull_sight_pulses_a_ring` |
| F1 Six Rounds | `rounds.rs` × 5 seeds each; `full_level.rs` × 3 |
| F2 Collectibles, free roam | `data.rs::the_tab_holds_every_collectible`; survey reveals on the map (Tab entry); free roam convoys, contract, tavern; Replay a Round and Continue/New Game (`frontend.rs::new_game_continue_and_quit`, `chapters_load_their_scene`) |
| F3 Difficulties | `data.rs::three_difficulties` |
| F4 Drydock | `blacktap/tests/drydock.rs` (8) |
| G1 Characters, art | Tab entry (gear); Performance entry (art checklist on `out/tour/tour.png`) |
| G2 VFX | VFX entry, `vfx.rs` (8) |
| G3 Audio, haptics | `pav_audio` suites (abc 15, bank 5, dsp 7, render 12: every song, state, cue and ambience layer renders); 6 shanties + title theme; `vfx.rs::rumble_lives_for_one_tick` |
| G4 10-foot UI | `pav_ui/tests/raster.rs::every_screen_rasterises`, `spot_checks_at_other_sizes`; `frontend.rs::focus_graphs_reach_every_item`, `back_always_returns`; `out/ui/*-720.png`, `*-1080.png`, `*-2160.png` |
| H1 Attract | `frontend.rs::idle_on_the_title_starts_attract_mode`, `any_input_leaves_attract_on_the_same_update_and_is_consumed`, `after_the_last_segment_a_card_then_the_next_seed`, `an_hour_of_attract_mode_does_not_grow`; browser desktop checks |
| H2 30-min attract | `pav_tools/tests/attract.rs::attract_thirty_minutes_no_stalls` (= `pav attract minutes=30`; in `--full`), passed on `a0c43f3`; the detailed run in the Tab entry: 30 segments, 5 seed sets, 0 stalls (`out/attract30.log`) |
| H3 Mobile | `frontend.rs::mobile_stays_in_attract_and_touch_does_not_exit`, `mobile_menu_opens_from_the_button`; browser phone checks and screenshots |
| H4 Kiosk | `frontend.rs::kiosk_starts_in_attract_and_returns_after_a_minute`; `--kiosk` / `?kiosk=1` |
| I1 `check.sh` | this entry: the quick half of the `--full` run on `a0c43f3`, green |
| I2 `check.sh --full` | this entry: all green (full) on `a0c43f3` |
| I3 Determinism | `determinism.rs` (3), Drydock `a_run_is_exact` |
| I4 Performance | Performance entry (budgets table) |
| I5 Release build | browser: no console errors on desktop or phone; screenshots show no engine overlays (developer tools only with `--dev`); no placeholder text in `games/blacktap` or the UI strings |

---

## 2026-10-17 — The VFX list, ambient life, haptics

**Built** (agent, merged `6dd7900`; `crates/blacktap/src/vfx.rs`, `games/blacktap/fx.toml`, 50 cues)
- Naval: muzzle flash, flame, sparks and wind-drifted smoke from every gun port (`cannon_fire`,
  `chain_fire`, `swivel_fire`, `muzzle_smoke`), batteries' volleys; cannonball streaks and mortar
  glows; big/small splashes; hull splinters; deck fire (flames, downwind smoke, heat haze,
  crackle); sinking bubbles then floating debris (`Sea::wrecks`); powder-keg explosion with
  debris; mortar launch on the emplacement and impacts; telegraph rings and glowing gun ports.
- On foot: steel sparks (`sword_clash`, `sword_hit`, `counter`); pistol flash and puff; dart
  trails; a billowing Smoke Keg cloud; sand and dust footfalls chosen by the ground's material.
- Water and weather: bow spray and wake; rain streaks, sea rings and splashes round the player;
  lightning on a seeded schedule (sky flash, forked bolt, light, crack, thunder, rumble);
  waterspouts (a rotating column, spray and mist, haze).
- Ambient life (pure functions of time, seed, camera and level — never sim state): gull flocks
  (follow-the-leader boids round the coasts, Gull Rock, the harbour and the Black Tap), jungle
  leaf fall, dusk fireflies over grass, torches with flickering lights on the fort's walls,
  bastions, gate, harbour and doors, the lighthouse lamp; a `dusk` preset.
- Moments: the survey swirl with gulls sweeping the perch, the Leap of Spirits' gold trail and
  feathers, hay and water landings, collectible sparkles, the Gull Sight pulse ring.
- Engine: `DrawItem::Emitter` and `DrawItem::Distortion`; the game's wind reaches cue particles.
- **Haptics**: rumble cues live one tick in `FrameEffects.rumble`; the app plays them while the
  game is played and Vibration is on — `gilrs::ff` natively, the Gamepad API's
  `vibrationActuator.playEffect("dual-rumble")` in the browser. Broadsides, hits, rams, shells
  near the ship, hard landings, assassinations and thunder rumble.

**Verified**
- `cargo test -p blacktap --test vfx`: 8 passed — `drawing_never_changes_the_simulation`,
  `a_burning_ship_draws_flames_smoke_and_haze`, `gulls_wheel_over_the_coast_and_the_ship`,
  `dusk_lights_the_torches_and_wakes_the_fireflies`,
  `lightning_strikes_on_a_schedule_in_heavy_rain_only`, `gull_sight_pulses_a_ring`,
  `visual_cues_have_a_look` (every visual cue has an FX entry), `rumble_lives_for_one_tick`.
- Captures looked at: `out/vfx/r2_battle_fire.png`, `out/vfx/storm_escape.png` (gull flock,
  waterspouts, spray), `out/vfx/title_gulls.png` (wake and bow spray); the agent's 33 captures
  were tuned until each effect read (broadsides, splinters, deck fire, sinking and wreckage,
  mortar launch, lightning, waterspout, gulls, survey, leap, hay landing, darts, Smoke Keg,
  pistol, sword sparks, footfalls, sparkles, Gull Sight ring, fort and town at dusk).
- clippy `-D warnings` native and wasm32 for the touched crates.

---

## 2026-10-17 — Performance budgets, quality presets, LOD, looks; content guide; tools

**Built**
- Render/perf (agent, merged `eb2298d`): hook-game quality presets **Low / Medium / High**
  (Settings → Display → Quality; `pav_view/src/quality.rs`): Low = 0.5 MP render scale, no GI /
  sun shafts / haze, half ocean grid, 50 % vegetation, 1024 shadow map; Medium = 1 MP, 2048,
  75 % plants (the browser default); High = full, 4096. **Two terrain LODs** (half-resolution
  meshes with skirts past 160 m: the island vista 536k → 178k triangles, no seams in
  `out/tour/seam_lod60.png`), **camera-fitted shadows**, far plane 1,800 m from the atmosphere,
  distance classes on every static and puppet detail, plants thinned with distance plus a far
  forest, screen-size culling, static batching; looks **Painted Seas**, **Memory Mist**,
  **Storm** (Settings → Display → Visual Style; `out/tour/looks.png`); `history_seconds` = 10.
- `docs/CONTENT_GUIDE.md` (agent, `4704845`): every content kind with a worked example that was
  applied, checked with the tools and reverted. Its findings were fixed: Swift Rigging (+12 %
  sail speed), guard barks and the town crier, bark cooldowns, the results' collectible total,
  the map legend, the `r6_drye` hint, a duplicate marker, `level_check` on a broken geometry
  file, `ray` before the first step.
- `pav`: the game's commands fold into one advertised tool, `gcmd`, and still answer by name
  (`pav ship`, `pav level_check`, `pav fighters`...); the store index regenerated.

**Verified** (`tour stats=true`, High, 1920×1080; `out/tour/tour_stats_1080.jsonl`)

| Viewpoint | Instances after culling | Triangles | Ocean vertices | Particles |
|---|---|---|---|---|
| Helm at sea (R2) | 1,402 | 468k | 80,513 | 530 |
| Town street (R5 crowd) | **2,296** | 403k | 80,513 | 530 |
| Rooftop over town | **2,461** | 329k | 80,513 | 530 |
| Fort courtyard | 733 | 114k | 80,513 | 530 |
| Jungle | 2,914 (1,710 plants) | 796k | 80,513 | 530 |
| Storm finale | 1,485 | 512k | 80,513 | 672 |

- Budgets (§9.18): ≤ 2,500 instances at High in town — street 2,296, rooftop 2,461 (Medium
  2,104 / 2,292, Low 1,654 / 1,745); ocean ≤ 120k vertices — 80,513 (Medium 45,793, Low
  20,801); particles ≤ 20k — at most 2,676 slots. Sim ≥ 240 ticks/s in the dev build:
  `pav bench` blacktap 23,235, round/5 938, freeroam 1,249, round/6 (slowest, ~120 NPCs, the
  fort) **389 ticks/s**. 60 fps on an RTX 3060 Ti can't be measured here (no GPU: lavapipe and
  SwiftShader); the presets and these counts are the proxy.
- Art checklist (`out/tour/tour.png`: the six viewpoints, ships, characters, the island from
  the sea) — ships pass; buildings pass (the barracks' back wall is plain); terrain passes after
  the fort plateau became packed earth; sky passes (sun, clouds, storm with rain and lightning);
  ocean passes (swell, glints, shallows, surf, storm foam).
- `cargo test -p pav_view --test quality`, `-p pav_tools` (all suites, after the store reindex
  and the tools/list budget), clippy `-D warnings` on all nine crates.

**Decisions**
- `tools/list` budget 48,000 → 51,500 chars: the kit tools (`ui`, `attract`, `tour`, `ray`,
  `ocean`, `gcmd`) after folding eleven tools into six; recorded in the test's comment.

---

## 2026-10-17 — The whole Tab by the bot on 3 seeds; map, nav25, Drydock, gear

**Built**
- **Map chart** (`crates/blacktap/src/map.rs`): coastlines and two hill contours traced from the
  heightfields (`pav_core::island::contours`, marching squares + Douglas–Peucker), roads,
  building footprints and place names (`[[map_label]]`); live icons for the player, ships,
  flotsam, objectives, the fort, the tavern, lookouts (surveyed or not) and the collectibles a
  survey revealed. The map opens zoomed ×2 on the player.
- **nav25** (agent, merged `6918de9`): a layered walkable grid (streets, roofs, wall walks) with
  A*, flow fields, ladder links and gates. Guards path with it when investigating, searching,
  running to the bell and returning to post; fighters, the bot's melee and the bot's walking
  go round walls with cached flow fields (`crates/blacktap/src/paths.rs`, `steer`).
- **Drydock** (agent, merged `6224296`): `blacktap/drydock`, every station of §9.19 with signs,
  guides and pads; 8 tests (`crates/blacktap/tests/drydock.rs`).
- **Gear** (agent, merged `fcc07dd`): tricorne, bicorne, bandana, straw hat, beaked hood; coats,
  hair, stripes, the Tap bracer, holsters; pistol, musket, cutlass; look variants per archetype
  worn by crowds, guards, boarders and our crew.
- Engine fixes: roads ramp out of plateaus (no 3 m step at Dryport's edge); terrain chunk mesh
  keys are injective (`pav_core::terrain::render_key`: chunks drew each other's meshes);
  broadside guns train ±12° toward a lead point; `safe_heading` heads for deep water when
  already in the shallows; the `ray` tool reports its range on a miss; `pav fighters`.
- Level fixes found by the bot and `level_check` (now reports structures standing on roads):
  the camp fence and watchtower off the fort road, the road bypasses the smugglers' hut;
  Round 6's route leaves Dryport round the waterfront row; a checkpoint when the Restraint duel
  starts; the bot lets go of walls its route doesn't climb, runs off ledges it is stuck on,
  steps onto the battlement perch before raising the flag.
- HUD: marker health bars stack under the icon; compass letters give way to marks.

**Verified**
- `cargo test -p blacktap --test full_level -- --ignored` (bot, Round 1 → TAB COMPLETE):
  seed 1 **788 s**, seed 2 **772 s**, seed 3 **788 s** — 3 passed.
- `cargo test -p blacktap --test rounds -- --ignored` (each Round from its own start, 5 seeds):
  R1 24–26 s, R2 93–148 s, R3 149–230 s, R4 50 s, R5 201 s, R6 144 s — 6 passed (30 runs).
- `cargo test -p pav_core --test games`: 6 passed, incl. `zone_events_reach_the_games_post` and
  `hook_games_can_turn_the_bombs_off`. `cargo test -p pav_core --test nav25`: 9 passed.
  `cargo test -p blacktap` quick suites (data, determinism ×3, drydock ×8, persist, rounds R1).
- `cargo test -p pav_tools --test attract -- --ignored` (= `pav attract minutes=30`, headless
  front end + game + bot, fake clock): **30 segments, 5 seed sets (11–15 … 51–55) and the start
  of a sixth loop, 0 stalls, 0 load errors, every segment ≥ 3 mechanics** — e.g. Rule the Waves
  seed 15: board, boarding_won, brace, counter, disabled, finisher, telegraph; Last Call:
  gull_sight, leap_of_spirits, take_helm, waterspout. Log: `out/attract30.log`.
- `cargo test -p blacktap --test data`: 5 passed, incl. `the_tab_holds_every_collectible`
  (4 sheets, 5 bottles, 8 chests, 3 Keg Taps, 6 flotsam) and `three_difficulties`
  (Landlubber 0.6 < Sailor 1.0 < Captain 1.3).
- `pav level_check` on `blacktap/round/6`: ok, no problems. Captures looked at:
  `out/ui/pause_map_live-1080.png` (the chart), `out/ui/hud_fix-1080.png` (markers).

**Decisions**
- The bot uses flow fields (a pure function of the level and the goal, cached) rather than
  per-bot paths, so it stays a stateless function of the game and replays stay exact.
- Ledge safety stays for walking; the bot runs only when stuck.

---

## 2026-10-17 — Phases 2–5: Tab I world, all six Rounds played by the bot, attract

**Built**
- Tab I geometry (`games/blacktap/tab1_world.toml`, generated by `pav_core::island` /
  `structures` / `vegetation` from the world-gen agent, merged `1079106`): Isla Templanza with
  Dryport (≈22 buildings, chapel, plaza, stocks, hay carts, hall, tavern, warehouse, quay, pier,
  moles, laundry lines), Fort Abstinence on the cliff-top headland (walls, four bastions, gate,
  keep against the north wall, barracks, west and north batteries, mortar tower), jungle
  (ruins, watchtower, camps, stalk grass), Gull Rock lighthouse, Hook Key. Cached per process,
  placed per scene (`crates/blacktap/src/island.rs`). Rules' markers alias structure markers
  (`[marker_from]` in `tab1.toml`).
- Traversal (agent, merged `a9b6b6f`): free-run, vaults, wall/pole climbing with corners, mantle,
  back-eject, ledge safety, jump assist, beams, dives; `TraversalState`; 16 tests.
- Land rules (`crates/blacktap/src/stealth.rs`): brains (posts, patrols, escorts, gossip,
  wanderers, the courier, Drye), sight with raycasts + hearing + concealment (grass, hay, crowds),
  states and alerts, bodies, heat/posters, bells and reinforcements, tools (darts, Smoke Keg,
  Bung Line), pistols and quick-shot, pickpocket, the stocks, the smugglers' tunnel, Last Words,
  the Tap flag, perches/survey/Leap of Spirits (`traverse.rs`), free-roam contract.
- `pav` tools: `ui`, `attract`, `ship`, `mission`, `perception`, `ocean`, `level_check`, `tour`,
  `markers`, `ray`; `capture ui=true`; `player` shows the traversal state. Game commands go
  through the new `Game::command` hook.
- FX bank (`pav_view::cue_fx`, `games/blacktap/fx.toml`): 45 cues → particles, flashes,
  shockwaves, water dents; audio v2 (agent, merged `97f0f25`): bank, sequencer, 6 shanties +
  title theme + state music, ambience.

**Verified**
- `cargo test -p blacktap --test rounds -- --ignored round_N_five_seeds` (bot, efficient):
  R1 24–26 s, R2 132–345 s, R3 250–605 s, R4 50 s, R5 91 s, all 5 seeds each.
- `cargo test -p blacktap --test determinism`: snapshot + replay, rewind and from-start replay
  exact in a sea battle (R2), a boarding (R2@board) and a stealth section (R5): 3 passed.
- `pav attract minutes=6 step=0.5`: 7 segments, 0 stalls, every segment ≥ 3 mechanics
  (e.g. Shadow of the Keg: finisher, free_molasses, gull_sight, nightcap_dart).
- Captures looked at: `out/tab1_over.png`, `out/tab1_town.png`, `out/tab1_fort.png`,
  `out/tab1_plaza.png`, `out/chapel_e.png`, `out/r2_hud3.png` (HUD over a broadside).
- Browser (`node scripts/browser_check.mjs dist/…html`, SwiftShader 0.09 fps): boots to the
  title, 11 s idle → attract, a key → title, phone boots into attract, a tap stays in attract,
  no console errors; the ☰ tap failed (touch never reached the front end) — fixed in the app,
  to re-verify with the next dist build.

**Decisions**
- The chapel's Crow's Perch counts from the belfry floor under its plank (the plank sits on the
  belfry roof, which a climber can't reach); the keep roof doubles as the battlement Leap of
  Spirits into the sea, so the finale flows flag → leap → swim → helm.
- Drye paces the courtyard with two escorts instead of standing on an unreachable balcony.

---

## 2026-10-17 — Phases 1–3 in progress: hook v2, kit, sea, renderer, UI kit

**Built**
- Hook v2 (`pav_core::play`): `PlayFrame` {camera hint, `UiModel`, `DrawList`, `Atmosphere`,
  `AudioState`, `FrameEffects`} reaches `pav_view` (draw list, camera, atmosphere), `pav_app`
  (front end, HUD, audio) and `pav_tools`. Runtime game registry (`games::register`), ocean
  (`pav_core::ocean`: 6 Gerstner slots, presets, seabed), checkpoints outside `SimState`,
  persistence `Store` (native file + localStorage), `InputFrame.look/triggers`,
  `Character.scripted` (game-placed poses), `Weapon::None`.
- `pav_kit`: camera director, demo, mission graphs, dialog, ballistics, naval (sailing, captains,
  batteries), combat (vitals, tokens, counters, assassinations, pistols, tools), perception +
  heat, cinematics, shipyard (lofted hulls, rigging, billowing sails with the emblem).
- `blacktap`: Tab I markers/routes, R1–R6 mission graphs, sea module (helm, AI ships, forts,
  mortar, flotsam, kegs), boarding (swing, deck arena, surrender, plunder), bot.
- Renderer (agent C, merged `cc2c918`): sea + sky passes (GPU Gerstner identical to the sim's),
  clouds, rain, lightning, ray fog, distance culling classes, Gull Sight x-ray silhouettes.
  `pav_view::atmos::apply` is now called after the basic atmosphere; hook games set
  `cull_small/vegetation/structure = 120/180/600 m` (`ViewSettings`, tunable).
- `pav_ui` (agent B, merged `b0ca4c9`): theme + OFL fonts, data bindings, DualSense/Xbox/keyboard
  glyphs, settings v2, front-end state machine (16 modes incl. attract, kiosk, mobile menu),
  HUD from `UiModel`, CPU rasteriser. 45 tests pass (`cargo test -p pav_ui`).

**Verified**
- `./target/debug/pav play scene=blacktap/round/1 bot=true seeds=1 ticks=36000` → R1 complete
  (24.5 s, optional done). Round 2 → complete in 147 s (gunboats sunk, Restraint disabled,
  boarded, plunder) and flows into R3. R3 after the battery rebalance: mortar down by ~280 s.
- Render agent contact sheet of the six atmosphere presets
  (`cargo run -p pav_view --example sea_sky`): looked at it — sun glints, clouds, storm rain.

**Open**
- R3 batteries still slow for the bot; R4–R6 need traversal (agent running), stealth, nav.
- `pav_app` play path waits on the audio v2 API (agent A).

---

## 2026-10-17 — Phase 0: bootstrap

**Executor (confirmed with `get_session`, claude-code-remote MCP):** `session_context.model` =
`claude-opus-5-5`, `external_metadata.last_served_model` = `claude-opus-5-5`, `effort_level` =
`xhigh`. Recorded in the README's Source Information.

**Built**
- Vendored shardfall @ `0098196` at the repository root (commit `79061e4`, 1,359 files, 87 MB,
  `pavilion-lite/` left out); engine README → `docs/ENGINE_README.md`.
- `scripts/check.sh` (the gate, §15.1), `scripts/setup-game.sh` (wasm32 target, wasm-bindgen
  0.2.129, Playwright), the session hook calls it; `ENGINE_UPSTREAM.md`; this log.

**Installs** (all scripted in `scripts/setup-game.sh`, called from `.claude/hooks/session-start.sh`):
`rustup target add wasm32-unknown-unknown` (already present); wasm-bindgen-cli 0.2.129 (already
at `/usr/local/bin` in this image; the script installs it with cargo when missing); Playwright
1.56.1 (global npm, already present; Chromium 1194 at `/opt/pw-browsers`).

**Verified**
- `cargo build --locked -p pav_tools --bin pav`: 2 m 07 s (build cache copied from the planning
  checkout).
- `./target/debug/pav play scene=starter bot=true seeds=3` → `wins 3/3`.
- `cargo test --locked -p pav_core --test games` → 4 passed.
- `./target/debug/pav capture scene=starter ticks=60 width=640 height=360 out=out/p0_starter.png`
  → 927 ms on lavapipe; looked at it: the starter arena renders correctly.

**Decisions**
- Copied the planning checkout's `target/` (same commit, same toolchain) to skip a cold build.
