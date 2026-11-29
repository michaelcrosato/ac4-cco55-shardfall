# Engine upstream

This repository vendors the **Pavilion** engine from **shardfall**:

- Source: https://github.com/michaelcrosato/shardfall
- **Base: `d199a74`** (2026-11-19, #107), workspace version 0.1.0.
  - It was merged on 2026-11-28 (`docs/UPDATE_PLAN.md`, Stage 2) with a merge commit, but PR #8
    was squash-merged into `main` (`3f82c89`, the owner's call, 2026-11-29), so `d199a74` is not
    an ancestor of `main`: `main` holds its files, not its history.
  - The next sync grafts first, as Stage 2 did: `git replace --graft 3f82c89 e8754b8 d199a74`
    (our squash, given shardfall's base as a second parent), then `git fetch up && git merge
    up/main`, then `git replace -d 3f82c89`. Without the graft git sees no common base.
- First vendored at `0098196` ("Co-op plan on hold (#74)"):
  - the file set was `git ls-files -- . ':!:pavilion-lite'`, imported unchanged;
  - the engine README is `docs/ENGINE_README.md`;
  - the import commit `79061e4` was squashed into PR #1 (`514fc6f`). That is why the sync
    grafted `514fc6f` onto `0098196` for its merge (a local `git replace`, since removed).
- To compare with upstream: `git remote add up https://github.com/michaelcrosato/shardfall &&
  git fetch up`, then `git diff d199a74 HEAD -- crates/pav_* scripts web` (ignore
  `crates/blacktap`).

## The sync with `d199a74` (2026-11-28)

Upstream's 34 PRs since `0098196` came in by merge.

**Kept from our side, for games on the hook:**
- A hub session runs Shardfall's round (`pav_app::round`, `pav_core::arpg`) only when the page
  starts on Shardfall, never for a game on the hook (`App::new`, `hook_game`).
- `capture` draws a hook game's HUD only with `ui=true`, through `pav_front`; Shardfall's scenes
  draw their egui UI by default (`tools.rs`).
- The start scene is the first game with a front end, else upstream's splash and plaza
  (`settings.rs`).
- A game's own camera keeps its view, with no height or front cut (`pav_view::build`).
- `pack_single_html.py --icon` gives the page its own icon, else upstream's emblem.
- `build-web.sh --no-lines` leaves out the line book and fonts.

**Where upstream now overlaps our changes:**
- Two crates for the controller-first UI: upstream's `pav_ui` (Shardfall's UI, glyphs, padnav,
  headless) and our `pav_front` (the front-end kit).
- Two rumble paths: upstream's `pav_app::pad_fx`, for Shardfall's events and 52in1, and our
  `pav_app::rumble`, for hook games' `FrameEffects`.
- Two settings stores: upstream's `save::Prefs` and our `pav_front` settings v2.
- Two UI tools: upstream's `ui` and our `front`.

Folding each pair into one is a later job.

**For shardfall (found by Codex on #8, in its code as merged):**
- `coop.rs`:
  - a non-primary player's `sim.viewer` isn't rebound after travel rebuilds the party;
  - one-shot presses and queued commands are lost when a frame runs zero ticks;
  - the primary player's departure from a hub-run shared world isn't handled.
- `arpg/party.rs`: party members' inputs aren't in the rewind input stream.
- `arpg/mod.rs`: delayed power damage (orbit hits, echoes) doesn't resolve the owning party hero,
  so it deals 0.

Black Tap runs none of this.

Every local change to the engine is listed below, grouped by crate, so it can be sent upstream or
re-applied on a newer engine. "Engine" means every crate except `crates/blacktap` (the game) and
everything outside `games/blacktap/`. The two new crates (`pav_kit`, `pav_front`) are
game-agnostic. `pav_front` was called `pav_ui` until 2026-11-28; it was renamed because
shardfall later added a different crate named `pav_ui`.

## New engine crates

| Crate | What it is | Files |
|---|---|---|
| `pav_kit` | Game kit on the hook: `mission` (graphs of steps with conditions, actions, optional objectives, checkpoints, `forced` steps), `dialog` (lines, barks, subtitles; each queued line keeps its `Source` in the bank, and `subtitles_with` shows them translated), `ballistics` (shots, gravity, water and ground impacts, `elevation_for`), `naval` (sailing with wind and sails, rudder, grounding, collisions, damage, fire, disabling, sinking, repair, brace; AI captains; batteries and mortar; broadside guns that train ±12° toward an aim), `combat` (vitals, attack tokens, tells, counters, assassinations, pistols, tools), `perception` (sight cones with raycasts, hearing, concealment, awareness states, heat), `cinematic`, `camera` (orbit camera with contexts, director cuts), `demo` (showcase personality and watchdog for attract), `shipyard` (lofted hulls, rigging, billowing sails with an emblem). | `crates/pav_kit/src/*.rs` (unit tests inside) |
| `pav_front` | 10-foot, controller-first UI kit: theme and OFL fonts, glyphs (DualSense, Xbox, keyboard and mouse), data bindings, settings v2 (controls, camera, audio, display, accessibility, gameplay), the front-end state machine (title, menus, chapters, settings, credits, confirm, attract and its card, pause with map/objectives/settings, mobile menu and about, kiosk), the HUD drawn from `UiModel`, the world map, and a CPU rasteriser for headless captures. Its own line book (`lines.toml`, `front.*` ids, `lines::add_to`; 2026-11-28), the hub's scripts through `theme::set_script_fonts`, and right-to-left screens mirrored (`rtl.rs`). | `crates/pav_front/src/**`, `crates/pav_front/tests/*`, `assets/fonts/PirataOne`, `assets/fonts/AlegreyaSans` (OFL, with licences) |
| `pav_front::touch` (2026-11-29) | Touch play for phones, an add-on the pad, keyboard and mouse never see: a game's `[touch]` layout in its bindings (`TouchConfig`: an assist bit no device binds, the action held at the stick's rim, the confirm, skip and map actions, main and small buttons per context `foot`/`ship`); `Touch` (each finger one role: floating stick, look drag, button, pop-up; flicks; tapped choices step to and confirm), `Layout` sized from the shorter side (portrait 9:16 and landscape 16:9), drawing. The HUD keeps clear (`HudEnv::touch`, `TouchInsets`), records what can be tapped or flicked (`hud::touch_targets`), and `without_dismissed` filters flicked items; game prompts become pop-ups, gesture prompts hints. Screens on narrow (portrait) displays: tiles in a 2-wide grid, results' choices in a column and its panel stacked, the objective wrapped, the pause card under the menu. `pixels_per_point`: the shorter side is 1080 points. A phone's tap leaves attract for the title, opens the title's menu and counts as activity; after a tap the hint bars hide and the title says "Tap to start". | `crates/pav_front/src/touch.rs`, `hud.rs`, `bindings.rs`, `frontend/{mod,draw}.rs`, `lib.rs`, `lines.toml` |

## `pav_core`

| Change | Files |
|---|---|
| **Hook v2**: `PlayFrame` {camera hint, `UiModel`, `DrawList`, `Atmosphere`, `AudioState`, `FrameEffects` with rumble} produced by `Game::frame`; `Game::front_end`, `tunables`, `progress`/`restore`, `command` (game-specific tool commands via `Sim::game_command`); runtime game registration (`games::register`). | `src/play.rs`, `src/games/mod.rs`, `src/frame.rs`, `src/lib.rs` |
| `SimEvent::Cue { cue, pos, gain, pitch }` (game sounds and effects by name, resolved by data banks). | `src/frame.rs` |
| Zone events run before the game's `post` (they were lost to games); test `zone_events_reach_the_games_post`. | `src/sim.rs`, `tests/games.rs` |
| `Weapon::None` so the fire buttons don't throw bombs or shoot for hook games; test `hook_games_can_turn_the_bombs_off`. | `src/character.rs`, `tests/games.rs` |
| `InputFrame.look` (camera delta) and `triggers` (analog L2/R2), serde-defaulted; button names for all 32 bits. | `src/input.rs` |
| Checkpoints outside `SimState` (`Sim::request_checkpoint`, save/load), persistence `Store` API (native file; localStorage in the app). | `src/sim.rs`, `src/persist.rs` |
| `Character.scripted` (game-placed poses: leaps, cinematics). | `src/character.rs` |
| Ghosts: `Sim::set_ghost` makes a character's capsule a sensor (`Character.ghost`, kept through sleep and snapshots), so bodies on the ground stop walling in doorways and pinning fighters; test `ghosts_let_the_living_walk_through`. | `src/sim.rs`, `src/character.rs`, `src/world.rs`, `tests/movement.rs` |
| Ocean: Gerstner waves (6 slots, presets), CPU height/normal/velocity identical to the GPU; seabed; swimming in waves. | `src/ocean.rs`, `src/character.rs`, `src/world.rs` |
| **Islands**: heightfields from outlines with beaches, shelves, peaks, cliffs, noise, plateaus and graded roads (roads ramp out of plateaus), terrain patches, materials, climbable cells, seabed; `contours` (marching squares) for maps; `LevelDef`/`build_level`. | `src/island.rs`, `tests/island.rs` |
| **Structures**: 27 generator kinds (houses, fort walls, bastions, gates, keep, batteries, towers, chapel, pier, laundry lines, palisades, huts, ruins...), markers, areas (hide, soft, perch), block flags (climbable, roof, pole, beam). | `src/structures.rs`, `tests/structures.rs`, `src/yard.toml` |
| **Vegetation**: palms, jungle, rocks, stalk grass scattered by rules around footprints. | `src/vegetation.rs` |
| **Traversal**: free-run, wall and pole climbing with corners, mantle, back-eject, ledge safety, jump assist, beams, leaps; `TraversalState`; `SimEvent::Land`. | `src/traversal.rs`, `src/character.rs`, `tests/traversal.rs` |
| **nav25**: layered walkable grid (streets, roofs, wall walks), A* with string-pulling, flow fields, ladder links, gates, weighted paths. | `src/nav25.rs`, `tests/nav25.rs` |
| `terrain::render_key`: an injective render-mesh key per terrain chunk (the view's FNV key collided and chunks drew each other's meshes). | `src/terrain.rs` |
| Puppet gear: `tricorne`, `bicorne`, `bandana`, `straw_hat`, `beaked_hood` helms; trim, coat skirts, hair, stripes, belt strap, bracer, holsters; `pistol`, `musket`, `cutlass` weapons; `bulk`. Additive (old looks unchanged). | `src/puppet.rs`, `anim/moves.toml` (`aim`, `aim_musket`) |
| `Sim::raycast_block` (hit plus the static block hit). | `src/world.rs` |
| `Mesh.cull` category for draw-list meshes. | `src/play.rs` |
| `DrawItem::Emitter { key, def, pos, drift }` (particle emitters that live while the game draws them; `drift` leans smoke downwind) and `DrawItem::Distortion` (heat haze, spray). | `src/play.rs` |
| Lines for hook games: building a scene makes its game's line book the one in use (`lines::use_scene_book`: a hook game's `Entry.lines`, else Shardfall's), keeping the language and control labels, so `capture`, tests and tools show the scene's game's words; a no-op when that book is already in use (the app's `lang::init`). | `src/lines.rs`, `src/scenes.rs` |
| A game's line book: `games::Entry.with_lines(book)`; `lines::add_kit_lines` (a UI kit's lines added to whatever book is in use, the game's winning) and `full_book`. | `src/games/mod.rs`, `src/lines.rs` |
| 52in1 sessions for hook games (2026-11-29): `games::Entry.with_session(fn() -> SessionInfo)` (`parallel(seed) -> scene`, `minutes`, `moments`), `MomentDef { id, verb, seconds, goal_en, scene, lasts }` with the protocol's checks (`MOMENT_VERBS`, 3–60 s, at least five or none), `session_seed(seed, label)`; `Game::session_status` (progress, label, finished) and `Game::moment_outcome`, decided in game state and carried in `PlayFrame.session`, through `DynGame`/`GameBox` and `Sim::session_status`/`moment_outcome`. Other games are unaffected (all default to `None`). | `src/games/mod.rs`, `src/play.rs` |

## `pav_view` and `pav_render`

| Change | Files |
|---|---|
| Play frames reach the view: game camera, draw list (prims, meshes, lines, decals, lights, sails, rigging), highlights and Gull Sight x-ray, atmosphere. | `pav_view/src/build.rs`, `src/play_view.rs`, `src/atmos.rs` |
| Sea and sky passes: GPU Gerstner ocean matching the CPU, foam, shallows from the seabed, sky with sun and clouds, rain, lightning, ray fog; far plane from the atmosphere. | `pav_render/src/sea.rs`, `src/shaders/sea.wgsl`, `src/renderer.rs`, `src/scene.rs` |
| Frustum culling and distance culling classes (small 120 m, vegetation 180 m, structures 600 m; tunable). | `pav_render/src/cull.rs`, `pav_view/src/build.rs` |
| FX bank: cue names → particle bursts, shockwaves, water dents, flashes from data (`fx.toml`). | `pav_view/src/cue_fx.rs`, `src/fx.rs`, `pav_render/src/fx.rs` |
| Terrain chunk meshes keyed by `pav_core::terrain::render_key`. | `pav_view/src/build.rs` |
| Draw-list emitters and distortions tracked by key; the game's wind reaches cue particles; `fx.toml` particle layers take `wind`, `drag`, `gravity`, `floor`. | `pav_view/src/play_view.rs`, `src/build.rs`, `src/cue_fx.rs` |
| **Performance and quality** (PLAN §9.18): hook-game quality presets Low/Medium/High (`view.quality`: render scale, shadow map size `Sun::shadow_map` and reach, ocean grid, plant share, terrain LOD, effects); half-resolution terrain LOD past 160 m with skirts; camera-fitted sun shadows; distance classes on statics and puppet details; plants thinned with distance plus a sparse far forest; screen-size culling (`Scene::cull_pixels`); static batching of plain pieces per region; per-class render stats (`capture stats`, `tour stats=true`). | `pav_render/src/{renderer,scene,cull}.rs`, `pav_view/src/{quality,batch,build,atmos}.rs`, `pav_view/tests/quality.rs` |
| Looks *Painted Seas* (low-radius Kuwahara on the environment, characters crisp), *Memory Mist*, *Storm*; a look's grade stacks on the game's atmosphere; Settings → Display → Visual Style. | `pav_view/src/looks.toml`, `pav_view/src/atmos.rs`, `pav_front/src/settings.rs`, `pav_app/src/app/play.rs` |

## `pav_audio`

| Change | Files |
|---|---|
| Audio v2: data sound bank (cues → layered synth voices), mixer with pools, buses, reverb and a limiter; an ABC-notation sequencer for shanties with a crew choir; music states; ambience layers; voice blips (babble); offline rendering for tests. | `src/bank.rs`, `src/mixer.rs`, `src/abc.rs`, `src/music.rs`, `src/ambience.rs`, `src/voice.rs`, `src/dsp.rs`, `src/instruments.rs`, `src/render.rs`, `tests/*` |

## `pav_app`

| Change | Files |
|---|---|
| **Haptics**: each tick's `FrameEffects.rumble` cues are collected once by the sim host and played while the game is being played (not menus, pause or attract) when Vibration is on: `gilrs::ff` natively (low → strong motor, high → weak), the Gamepad API's `vibrationActuator.playEffect("dual-rumble")` in the browser (called through `js_sys::Reflect`; web-sys `Navigator` feature). | `src/rumble.rs`, `src/simhost.rs`, `src/app/play.rs`, `Cargo.toml` |
| Hook games get a front end (`pav_front`), settings pushed to the game, HUD, audio v2, cue FX, touch (taps reach the front end; the phone ☰), Continue/New Game with saved progress, checkpoint saves, localStorage persistence on the web, developer/kiosk gating, Assassin's Keg branding when it is the start scene. | `src/app.rs`, `src/app/play.rs`, `src/settings.rs`, `src/simhost.rs`, `src/store.rs`, `src/main.rs` |
| 52in1 for hook games (2026-11-28): every save, prefs, looks and language key starts with the start game's key (`save::set_game`/`prefix`: Black Tap writes `blacktap_*`, never Shardfall's keys on the hub's shared origin; natively its first start reads `shardfall_prefs.json` once); `lang::init` uses that game's book plus `pav_front`'s lines and gives the kit its script fonts (`give_kit_fonts`); a lost GPU device stops drawing and is reported once (`Gfx::lost`, `AIHub.fail()`, an error box) instead of panicking; the PS button maps to nothing and Create+Options together mean nothing in hook games; 52in1's music and effects volumes multiply the game's buses; error boxes name the game. | `src/save.rs`, `src/look_ui.rs`, `src/platform.rs`, `src/lang.rs`, `src/gfx.rs`, `src/app.rs`, `src/main.rs`, `src/app/play.rs` |
| The hook-game session driver (2026-11-29, `session::HookRound`): in a hub page whose start scene is a hook game with `with_session`, `connect()` with the page's modes, the seeded round scene built and held, `ready()`, a 3-2-1 countdown, progress about once a second, one result (`{time}`, `{score}` at time-up, `{won, time}` for a moment), nothing after `end`, ticked between frames too (`ControlFlow::WaitUntil`, 50 ms); low quality on CPU adapters. In a session the front end stays in play mode (no title, menus, pause, attract, kiosk or quit) and saves are neither read nor written; `connect()` returning null goes back to the title. Shardfall's `round.rs` path still runs only when the start scene is not a hook game. | `src/session.rs`, `src/app.rs`, `src/app/play.rs`, `src/main.rs` |
| Touch play (2026-11-29): the window's touches go to `pav_front::touch` (in play) or are taps (menus: a click where the finger landed, once it lifts without travelling); `data-touch` on the page says whether its controls show, where their pause button is and the stick; its stick, look, buttons and the game's assist bit reach the `InputFrame`, flicks dismiss HUD items in play and are Back in menus, its controls are drawn over the HUD. In play a tap is no longer a mouse click (it pressed the mouse's attack). The UI scales by the shorter side. | `src/app/play.rs` |

## `pav_tools`

| Change | Files |
|---|---|
| Kit tools: `front` (named `ui` until 2026-11-28; any front-end screen or the HUD to PNG at any size and glyph family), `attract` (headless attract runs with stall and exit checks), `tour` (contact sheet, `stats=true`), `ray`, `ocean`, and `gcmd` — the running game's commands (`ship`, `mission`, `perception`, `fighters`, `level_check`, `markers`), which also answer by their own names; `capture ui=true family= stats=`; `player` shows the traversal state. The `tools/list` budget test is 51,500 chars (was 48,000). | `src/kit_tools.rs`, `src/tools.rs`, `src/session.rs`, `tests/attract.rs`, `tests/asset_errors.rs` |
| Store index regenerated for the new core materials and props (`pav assets reindex=store`). | `store/STORE.tsv` |
| `lines game=KEY` (a hook game's book), `front lang=` and `capture lang=` (any language, test languages included, with the kit's script fonts). | `src/tools.rs`, `src/kit_tools.rs` |
| `front touch=true` (screen=hud): touch play's controls over the HUD, with their layout in the reply (2026-11-29). | `src/tools.rs`, `src/kit_tools.rs` |

## Scripts and web

| Change | Files |
|---|---|
| `scripts/check.sh` (the gate) and `--full`; `scripts/setup-game.sh` (wasm32 target, wasm-bindgen-cli, Playwright), called by the session hook. | `scripts/check.sh`, `scripts/setup-game.sh`, `.claude/hooks/session-start.sh` |
| `scripts/build-game.sh`: the single-file game HTML into `dist/`; `scripts/browser_check.mjs`: headless Chromium checks (desktop and phone emulation, attract, ☰, console errors, screenshots). | `scripts/build-game.sh`, `scripts/browser_check.mjs`, `scripts/build-web.sh`, `scripts/pack_single_html.py` |
| The session hook survives the toolchain race: it waits (at most 3 min) while another rustup runs (the MCP server's `cargo run` installs the pinned toolchain at session start; two rustups at once left it without cargo), checks the toolchain without installing (`RUSTUP_AUTO_INSTALL=0`) and reinstalls it if broken. `scripts/smoke-windows.sh` creates `/run/user/<uid>`: Wine 9.0 aborts at start without it ("free(): invalid pointer"). | `.claude/hooks/session-start.sh`, `scripts/smoke-windows.sh` |
| 52in1 packages for any game: `build-hub.sh`/`hub-package.sh --game blacktap` (Black Tap's hub file `games/blacktap/web/hub.json`, scene, icon, book; covers from native captures, `hub_covers_native.sh`; a 25 MiB check; `HANDOFF.txt`); `pack_single_html.py`: a hub file with `"session": 0` makes a catalogue-only page, `hub:source`/`hub:series`, moments 3–60 s; `build-web.sh --lines-game KEY`. | `scripts/build-hub.sh`, `scripts/hub-package.sh`, `scripts/hub_covers_native.sh`, `scripts/pack_single_html.py`, `scripts/build-web.sh` |
| `hub-package.sh --sessions` (through `build-hub.sh` to `pack_single_html.py --sessions`): the `hub:session 1` page with the session client and tags, for a run of the hub's harness before the hub file says `"session": 1`; `hub_check.py --gpu` (a visible browser on the machine's GPU) and `--channel chrome\|msedge`, the default (SwiftShader) unchanged. | `scripts/hub-package.sh`, `scripts/build-hub.sh`, `scripts/pack_single_html.py`, `scripts/hub_check.py` |
| `browser_check.mjs` (2026-11-29): Chrome's compositor on lavapipe's Vulkan (`--use-vulkan=native --use-angle=vulkan --disable-vulkan-surface`, `VK_ICD_FILENAMES`), where Chrome 158 keeps a WebGPU device alive (10/10 again); the phone checks follow the new flow, in landscape and portrait, and touch play in a game on both (two fingers, the pause button, a swipe back; `--touch-only` runs that alone). | `scripts/browser_check.mjs` |
