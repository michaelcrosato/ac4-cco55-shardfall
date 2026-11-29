# Progress

The current state of this repository, kept to one page because every session reads it (Claude
Code loads it through `CLAUDE.md`). This repository is the game **Assassin's Keg: Black Tap**
(`README.md`) on the Pavilion engine, from shardfall @ `0098196`, synced to `d199a74`, extended.
Its journal is `docs/BUILD_LOG.md`, newest first; `docs/HISTORY.md` is shardfall's journal up to
the sync (search it for engine background; don't add to it).

## Where things stand (2026-11-29)
- **Shipped** (PR #1, merged 2026-10-17): one polished level, Tab I (a 1.2 km sea, three islands,
  six Rounds, free roam, 26 collectibles, three difficulties, the Drydock), a 10-foot front end
  with attract mode, a kiosk flag. Every `PLAN.md` §14 box is ticked; the evidence, box by box,
  is BUILD_LOG's "§14 evidence map".
- **Touch play on phones** (2026-11-29), portrait and landscape: a floating stick, look by drag,
  buttons per context, prompts as pop-ups, flicks dismiss, assists for touch only (auto attack,
  broadside aim, pistol lock, run at the stick's rim). `pav_front::touch`; layout in
  `games/blacktap/bindings.toml` `[touch]`; check with `pav front screen=hud touch=true`.
- **`docs/UPDATE_PLAN.md`, Stages 1–5 done** (#7, #8 squashed: the next sync grafts first,
  `ENGINE_UPSTREAM.md`): the engine at shardfall `d199a74` (our old `pav_ui` is `pav_front`);
  52in1 Catalogue v1, Languages v1 (`?lang=`, test languages, RTL) and Session Protocol v1,
  `hub:session 1` since 2026-11-29 (52in1's harness passes here, Chrome on lavapipe).
- **Verified 2026-11-29 (touch play)**: `scripts/check.sh --full` all green (800 tests; each
  Round x 5 seeds, the Tab x 3, every moment x 5, 30 min of attract); the browser check 13/13
  on `dist/`; the hub's checker 0 failures, 0 warnings. The `.exe` smokes under Wine.
- **52in1:** on the wall since 2026-11-29, credited to Claude Opus 5.5 at xhigh, nine
  languages; build 2 (touch play, game nights) replaces it. Next: `--build v3` (HUB_HANDOFF §3–4).
- **Distribution:** the single-file HTML in `dist/`, rebuilt by every PR that changes the browser
  build (`CLAUDE.md`). No Vercel. The `.exe`: `scripts/build-windows.sh`, then
  `scripts/smoke-windows.sh 40` (Wine + lavapipe: title, attract, saves, 0 errors); not committed.
- Code: the game is `crates/blacktap` (data `games/blacktap/`), the kit `crates/pav_kit` and
  `crates/pav_front`; engine changes: `ENGINE_UPSTREAM.md`; content: `docs/CONTENT_GUIDE.md`.

## Next
- **The user's:** play touch on a real phone; the hub's harness on a GPU machine (HUB_HANDOFF §2).
- **Also the user's:** play the `.exe` on real Windows; send the engine changes upstream
  (`ENGINE_UPSTREAM.md`); anything past `PLAN.md` §17.2's scope guards. More content:
  `docs/CONTENT_GUIDE.md`, `scripts/check.sh` (`--full` after Round changes), then `dist/`.

## Known limits
- No GPU here: 60 fps on the user's cards is unmeasured; instance, triangle and particle counts
  and the quality presets are the proxy (BUILD_LOG "Performance budgets"). The slowest scene,
  `blacktap/round/6`, simulates at 389 ticks/s in the dev build. The `.exe` is smoked only under
  Wine, and keeps the engine's file names (`shardfall.exe`, `.log`, `.toml`).
- The browser check proves boot, attract, the phone flows and no errors only: WebGPU runs on
  SwiftShader at under 0.1 fps, its compositor on lavapipe (Chrome 158 kept no device on
  SwiftShader's), and screenshots show a blank page. Touch play is proven natively (tests and
  `front touch=true` captures), not on a real phone. Browser audio starts after the first input.
- Some data files ignore unknown fields and some references aren't checked: CONTENT_GUIDE,
  "What no check catches". The art checklist's one note: the barracks' back wall is plain.
- PR #1 had no code review (Codex hit its usage limit).
- Engine (shardfall at `d199a74`): its pause menu is invisible to the tools (Shardfall's windows
  aren't: `pav ui`; ours aren't: `pav front`); two UI crates, rumble paths and settings stores
  side by side; translated, the HUD's tool icons fall back to a star (BUILD_LOG 2026-11-29).

## Keeping this page current
When you finish something, add a dated entry at the top of `docs/BUILD_LOG.md` (what changed,
how to verify it, the decisions), list any engine change in `ENGINE_UPSTREAM.md`, then update
the sections above. Keep this page under 60 lines: `pav_tools/tests/docs_limits.rs` fails past
that.
