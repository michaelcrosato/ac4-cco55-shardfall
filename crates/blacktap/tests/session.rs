//! 52in1 sessions (`session.rs`; docs/AI_HUB.md, "Games on the hook"): the page's hub file lists
//! the game's moments; each moment sets up the same from the same seed; the bot clears every
//! moment well inside its time and a moment left alone is not cleared; a parallel Round reports
//! its progress, finishes with the bot and doesn't flow on into the next. The long runs (every
//! moment and every parallel Round on five seeds) are `--ignored` (`scripts/check.sh --full`).

mod common;

use blacktap::game::BlackTap;
use pav_core::Sim;
use pav_core::games::{MomentDef, SessionInfo, session_seed};

fn info() -> SessionInfo {
    blacktap::register();
    (pav_core::games::find("blacktap").and_then(|e| e.session).expect("Black Tap takes part in sessions"))()
}

fn game(sim: &Sim) -> &BlackTap {
    sim.play().and_then(|g| g.get::<BlackTap>()).expect("the Black Tap game")
}

/// A moment as the app builds it: its scene from the round's seed and its id.
fn moment_sim(m: &MomentDef, round_seed: u64) -> Sim {
    common::sim(&m.scene, session_seed(round_seed, &m.id))
}

/// Plays a moment (the bot, or nothing) until it is decided or its time is out, plus a second.
/// Returns the outcome and the seconds played.
fn play_moment(m: &MomentDef, round_seed: u64, bot: bool) -> (Option<bool>, f32) {
    let mut sim = moment_sim(m, round_seed);
    let hz = sim.config.tick_rate.hz() as f32;
    let ticks = ((m.seconds as f32 + 1.0) * hz) as u32;
    for t in 0..ticks {
        if let Some(won) = sim.moment_outcome() {
            return (Some(won), t as f32 / hz);
        }
        let input = if bot { sim.bot_input() } else { Default::default() };
        sim.step(&input);
    }
    (sim.moment_outcome(), ticks as f32 / hz)
}

#[test]
fn the_hub_file_lists_the_game_s_moments() {
    let s = info();
    s.check().unwrap_or_else(|e| panic!("session.toml: {e}"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../games/blacktap/web/hub.json");
    let hub: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let listed: Vec<&str> = hub["moments"].as_array().expect("moments").iter().filter_map(|m| m.as_str()).collect();
    let tags: Vec<String> = s.moments.iter().map(|m| m.tag()).collect();
    assert_eq!(listed, tags, "games/blacktap/web/hub.json's moments are session.toml's");
    assert_eq!(hub["session_minutes"].as_u64(), Some(s.minutes as u64), "the round's minutes");
    assert_eq!(hub["session_mode"], "parallel");
    assert_eq!(hub["session_players"], "1-4");
    assert_eq!(hub["multiplayer"], serde_json::json!(["parallel 1-4", "moments 1-4"]));
    for word in ["default", "parallel", "moments"] {
        let goal = hub["goals"][word].as_str().unwrap_or_default();
        assert!(!goal.is_empty() && goal.chars().count() <= 60, "goal '{word}': {goal:?}");
    }
    assert!(hub["session_howto"].as_str().is_some_and(|h| h.chars().count() <= 80));
    // 0 until the hub's harness has passed in a real WebGPU browser (docs/AI_HUB.md, "Games on
    // the hook"); `scripts/hub-package.sh --sessions` builds the session page for that check.
    assert!(hub["session"] == 0 || hub["session"] == 1, "session: {}", hub["session"]);
    assert!(s.moments.len() >= 5, "a new game gives at least five moments");
    // Every copy picks the same parallel Round from the same seed, one of session.toml's.
    let rounds: std::collections::BTreeSet<String> = (0..64u64).map(|seed| (s.parallel)(seed)).collect();
    assert_eq!(rounds.len(), 2, "{rounds:?}");
    assert_eq!((s.parallel)(12345), (s.parallel)(12345));
}

#[test]
fn every_moment_sets_up_the_same_from_the_same_seed() {
    let s = info();
    for m in &s.moments {
        let mut a = moment_sim(m, 99);
        let mut b = moment_sim(m, 99);
        assert_eq!(a.state_hash(), b.state_hash(), "{}: set-up", m.id);
        let g = game(&a);
        let c = g.content();
        let data = c.session.moment(&m.id).unwrap();
        let def = &c.missions[data.round as usize - 1];
        assert_eq!((g.round, def.step[g.mission.step].id.as_str()), (data.round, data.step.as_str()), "{}: its checkpoint", m.id);
        assert_eq!(a.moment_outcome(), None, "{}: not decided at the start", m.id);
        let st = a.session_status().expect("a session's standing");
        assert!(st.finished.is_none() && !st.label.is_empty(), "{}: {st:?}", m.id);
        let left = a.frame().play.and_then(|p| p.session.clone());
        assert!(left.is_some_and(|f| f.moment.is_none()), "{}: the frame carries the standing", m.id);
        for _ in 0..120 {
            let i = a.bot_input();
            a.step(&i);
            let i = b.bot_input();
            b.step(&i);
        }
        assert_eq!(a.state_hash(), b.state_hash(), "{}: two seconds of play", m.id);
    }
}

#[test]
fn the_bot_clears_every_moment_well_inside_its_time() {
    let s = info();
    let mut report = Vec::new();
    for m in &s.moments {
        let (won, secs) = play_moment(m, 1, true);
        report.push(format!("{} ({} s): {won:?} in {secs:.1} s", m.id, m.seconds));
        assert_eq!(won, Some(true), "{}: the bot doesn't clear it ({secs:.1} s of {} s)", m.id, m.seconds);
        assert!(secs <= m.seconds as f32 * 0.8, "{}: cleared only at {secs:.1} s of {} s", m.id, m.seconds);
    }
    eprintln!("{}", report.join("\n"));
}

#[test]
#[ignore = "long: scripts/check.sh --full"]
fn every_moment_five_seeds_with_the_bot_and_alone() {
    let s = info();
    let mut report = Vec::new();
    for m in &s.moments {
        let mut times = Vec::new();
        for seed in [2, 3, 41, 977, 31337] {
            let (won, secs) = play_moment(m, seed, true);
            assert_eq!(won, Some(true), "{} seed {seed}: the bot doesn't clear it ({secs:.1} s of {} s)", m.id, m.seconds);
            assert!(secs <= m.seconds as f32 * 0.8, "{} seed {seed}: cleared only at {secs:.1} s of {} s", m.id, m.seconds);
            times.push(format!("{secs:.1}"));
            let (alone, _) = play_moment(m, seed, false);
            assert_ne!(alone, Some(true), "{} seed {seed}: cleared with no one playing", m.id);
            assert_eq!(alone, Some(false), "{} seed {seed}: left alone, the time runs out", m.id);
        }
        report.push(format!("{} ({} s): the bot in {} s; alone: failed", m.id, m.seconds, times.join(", ")));
    }
    eprintln!("{}", report.join("\n"));
}

#[test]
fn a_moment_left_alone_is_not_cleared() {
    // The shortest, in the quick suite; every moment on five seeds in the long one.
    let s = info();
    let m = s.moments.iter().min_by_key(|m| m.seconds).unwrap();
    let (alone, secs) = play_moment(m, 1, false);
    assert_eq!(alone, Some(false), "{}: {alone:?} after {secs:.1} s", m.id);
}

/// Plays a parallel Round with the bot until finished; checks it reports as it goes and
/// stays alone after. Returns the seconds it took.
fn play_parallel(round: u8, seed: u64, minutes: f32) -> f32 {
    let mut sim = common::sim(&format!("blacktap/session/{round}"), seed);
    let hz = sim.config.tick_rate.hz() as f32;
    let mut last = -1.0f32;
    let max = (minutes * 60.0 * hz) as u32;
    let mut t = 0;
    while t < max {
        let st = sim.session_status().expect("a parallel Round's standing");
        assert!(st.progress >= last, "Round {round} seed {seed}: progress went back ({} after {last})", st.progress);
        assert!(!st.label.is_empty());
        last = st.progress;
        if st.finished.is_some() {
            assert_eq!(st.finished, Some(true));
            assert_eq!(st.progress, 1.0);
            break;
        }
        let i = sim.bot_input();
        sim.step(&i);
        t += 1;
    }
    assert!(t < max, "Round {round} seed {seed}: not finished in {minutes} min: {}", common::status(&sim));
    // Alone: the next Round never starts.
    for _ in 0..(8.0 * hz) as u32 {
        let i = sim.bot_input();
        sim.step(&i);
    }
    assert_eq!(game(&sim).round, round, "Round {round} seed {seed}: the Tab flowed on");
    assert_eq!(sim.session_status().and_then(|s| s.finished), Some(true));
    assert_eq!(sim.moment_outcome(), None, "a parallel Round is no moment");
    t as f32 / hz
}

#[test]
fn a_parallel_round_reports_its_progress_and_finishes_alone() {
    let secs = play_parallel(1, 5, 2.0);
    eprintln!("Round 1: {secs:.1} s");
}

#[test]
#[ignore = "long: scripts/check.sh --full"]
fn every_parallel_round_finishes_well_inside_the_round_s_minutes() {
    let s = info();
    let c = blacktap::content::load().unwrap();
    let mut report = Vec::new();
    for &n in &c.session.parallel {
        let mut times = Vec::new();
        for seed in [2, 3, 41, 977, 31337] {
            // The bot plays faster than most people: it has half the round.
            times.push(format!("{:.0}", play_parallel(n, session_seed(seed, "parallel"), s.minutes as f32 / 2.0)));
        }
        report.push(format!("Round {n}: {} s", times.join(", ")));
    }
    eprintln!("{}", report.join("\n"));
}
