//! A 52in1 session for a game on the hook (`pav_core::games`, `Entry::with_session`; AI Hub
//! Session Protocol v1, docs/AI_HUB.md "Games on the hook"), the app's side. Shardfall keeps its
//! own round (`crate::round`), which never runs for a game on the hook.
//!
//! - **Parallel:** every copy plays the game's parallel round (`SessionInfo::parallel`, chosen
//!   from the round's seed, so every copy plays the same one), reports its progress about once
//!   a second and, once the game says the round is finished, its time (`{time}`). At time-up a
//!   round still going reports its progress as a score.
//! - **Moments:** each load plays the moment the hub names (`info.moment`), built from the
//!   round's seed and the moment's id. The game decides in its simulation whether the player
//!   cleared it (`Game::moment_outcome`), so every copy and every replay agree; the copy reports
//!   `{won, time}` once and holds still. At time-up a moment still going is reported as it stands.
//!
//! Before the start the world holds still; from the start the game plays; after the result the
//! world holds; after `end` nothing is sent and the sound stops. [`HookRound::update`] is a pure
//! function of what the hub said and what the game reports, so native tests play a whole round
//! with no hub (`tests` below); the app makes the hub's calls ([`Call`]).

use pav_core::games::{MomentDef, SessionFrame, SessionInfo, session_seed};

use crate::hub::{self, Event, Info};
use crate::round::Phase;

/// What the hub said since the last frame.
#[derive(Default)]
pub struct HubIn {
    /// The round's info, once the hub answered `connect()` (read until it has).
    pub info: Option<Info>,
    pub events: Vec<Event>,
    /// `AIHub.time()`: milliseconds since play began (negative in the countdown).
    pub time: f64,
}

impl HubIn {
    /// Reads the page's bridge: the info while it isn't known yet, and from then on the events
    /// (until then they wait in the bridge, as for Shardfall's round).
    pub fn read(need_info: bool) -> Self {
        if need_info {
            Self { info: hub::info(), events: Vec::new(), time: hub::time() }
        } else {
            Self { info: None, events: hub::events(), time: hub::time() }
        }
    }
}

/// A call to the hub, made by the app ([`Call::send`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    /// The round can start (once, with no key press).
    Ready,
    /// Parallel: the player's standing.
    Progress(f64, String),
    /// The player's result, once.
    Result(serde_json::Value),
    /// Moments: what the page reports at time-up if the game can't answer in time.
    MomentStanding(bool),
}

impl Call {
    pub fn send(&self) {
        match self {
            Call::Ready => hub::ready(),
            Call::Progress(score, label) => hub::progress(*score, label),
            Call::Result(v) => hub::result(v),
            Call::MomentStanding(won) => hub::moment_standing(*won),
        }
    }
}

/// What the app does this frame.
#[derive(Default)]
pub struct Out {
    /// Build this scene from this seed, then call [`HookRound::built`].
    pub build: Option<(String, u64)>,
    /// Hold the world still.
    pub hold: bool,
    /// Let the player steer.
    pub input: bool,
    /// The round ended: silence.
    pub silent: bool,
    pub calls: Vec<Call>,
}

/// A session's round for a game on the hook.
pub struct HookRound {
    session: SessionInfo,
    pub info: Option<Info>,
    pub phase: Phase,
    pub end_reason: String,
    /// Moments: the moment this load plays.
    moment: Option<MomentDef>,
    built: bool,
    reported: bool,
    /// The player's round is over (finished, or the moment decided): the world holds.
    decided: bool,
    clock: f64,
    last_progress: f64,
    pub hub_time: f64,
    /// The game's standing as last seen.
    status: Option<SessionFrame>,
    /// The result reported (the log and the tests).
    pub result: Option<serde_json::Value>,
}

/// Parallel: a standing as the hub's score (higher is ahead).
fn score(progress: f32) -> f64 {
    (progress.clamp(0.0, 1.0) as f64 * 1000.0).round()
}

impl HookRound {
    pub fn new(session: SessionInfo) -> Self {
        Self {
            session,
            info: None,
            phase: Phase::Joining,
            end_reason: String::new(),
            moment: None,
            built: false,
            reported: false,
            decided: false,
            clock: 0.0,
            last_progress: -10.0,
            hub_time: f64::NEG_INFINITY,
            status: None,
            result: None,
        }
    }

    /// The round ended for good: the app stops.
    pub fn ended(&self) -> bool {
        self.phase == Phase::Ended
    }

    /// Before the start: the hub's card is over the game, so the frame is only cleared.
    pub fn idle(&self) -> bool {
        matches!(self.phase, Phase::Joining | Phase::Waiting)
    }

    /// The countdown to play: whole seconds left, while it runs.
    pub fn countdown(&self) -> Option<i64> {
        (self.phase == Phase::Countdown).then(|| (-self.hub_time / 1000.0).ceil().max(1.0) as i64)
    }

    /// The round's world is built: true the first time, when the app calls `ready()`.
    pub fn built(&mut self) -> bool {
        if self.built {
            return false;
        }
        self.built = true;
        self.phase = Phase::Waiting;
        true
    }

    fn moments(&self) -> bool {
        self.info.as_ref().is_some_and(|i| i.moments())
    }

    /// The scene and seed this round builds from the hub's info: the moment it names (the
    /// game's first if it names none it knows), else the game's parallel round.
    fn plan(&mut self, info: &Info) -> (String, u64) {
        if info.moments() {
            let m = info
                .moment
                .as_deref()
                .and_then(|id| self.session.moment(id))
                .or_else(|| {
                    log::warn!("moment '{}' is not one of this game's: playing its first", info.moment.as_deref().unwrap_or(""));
                    self.session.moments.first()
                })
                .cloned();
            if let Some(m) = m {
                let plan = (m.scene.clone(), session_seed(info.seed, &m.id));
                self.moment = Some(m);
                return plan;
            }
        }
        // Parallel (and anything else the hub deals a game that offers parallel): every copy
        // the same round from the same seed.
        let seed = session_seed(info.seed, "parallel");
        ((self.session.parallel)(seed), seed)
    }

    /// One frame: the hub's events, the clock, reports. `frame` is the game's session standing
    /// from the newest frame (None before the round's world exists).
    pub fn update(&mut self, hub: HubIn, frame: Option<&SessionFrame>, dt: f32) -> Out {
        self.clock += dt as f64;
        let mut out = Out::default();
        if self.info.is_none() {
            if let Some(info) = hub.info {
                log::info!(
                    "session round {}: {} players, mode {}, seed {}",
                    info.round,
                    info.players.len(),
                    info.mode,
                    info.seed
                );
                out.build = Some(self.plan(&info));
                self.info = Some(info);
            }
            out.hold = true;
            return out;
        }
        if let Some(f) = frame {
            self.status = Some(f.clone());
        }
        for e in hub.events {
            self.event(e, &mut out);
        }
        self.hub_time = hub.time;
        if self.phase == Phase::Countdown && self.hub_time >= 0.0 {
            self.phase = Phase::Playing;
        }
        let live = matches!(self.phase, Phase::Waiting | Phase::Countdown | Phase::Playing);
        if self.moments() {
            if live {
                out.calls.push(Call::MomentStanding(self.moment_won()));
            }
            if self.phase == Phase::Playing && self.status.as_ref().is_some_and(|s| s.moment.is_some()) {
                self.report(&mut out);
            }
        } else {
            // Progress from the moment this copy is ready (and the game has a standing) until its
            // result: the hub shows it on the scoreboard.
            let due = live && !self.reported && self.clock - self.last_progress >= 1.0;
            if let Some(s) = self.status.as_ref().filter(|_| due) {
                self.last_progress = self.clock;
                out.calls.push(Call::Progress(score(s.status.progress), s.status.label.clone()));
            }
            if self.phase == Phase::Playing && self.status.as_ref().is_some_and(|s| s.status.finished.is_some()) {
                self.report(&mut out);
            }
        }
        out.hold = self.phase != Phase::Playing || self.decided;
        out.input = self.phase == Phase::Playing && !self.decided;
        out.silent = self.phase == Phase::Ended;
        out
    }

    fn event(&mut self, e: Event, out: &mut Out) {
        match e {
            Event::Start { in_ms } => {
                log::info!("session round starts in {in_ms} ms");
                if matches!(self.phase, Phase::Joining | Phase::Waiting) {
                    self.phase = Phase::Countdown;
                }
            }
            Event::Message { .. } => {}
            Event::Leave { id, reason } => log::info!("player {id} left ({reason})"),
            Event::TimeUp { grace_ms } => {
                log::info!("time is up ({grace_ms} ms to report)");
                self.report(out);
                if self.phase != Phase::Ended {
                    self.phase = Phase::Over;
                }
            }
            Event::End { reason } => {
                log::info!("session round ended: {reason}");
                self.end_reason = reason;
                self.phase = Phase::Ended;
            }
        }
    }

    /// Moments: cleared, or would be if it ended now (a moment to last is cleared at time-up).
    fn moment_won(&self) -> bool {
        let lasts = self.moment.as_ref().is_some_and(|m| m.lasts);
        self.status.as_ref().and_then(|s| s.moment).unwrap_or(lasts)
    }

    /// This player's result, once. Parallel: the time when finished, else the progress as a
    /// score. Moments: cleared or not, and when.
    fn report(&mut self, out: &mut Out) {
        if self.reported || self.phase == Phase::Ended {
            return;
        }
        self.reported = true;
        self.decided = true;
        let time = self.hub_time.max(0.0);
        let v = if self.moments() {
            serde_json::json!({ "won": self.moment_won(), "time": time })
        } else if self.status.as_ref().is_some_and(|s| s.status.finished == Some(true)) && time > 0.0 {
            serde_json::json!({ "time": time.round() })
        } else {
            serde_json::json!({ "score": score(self.status.as_ref().map_or(0.0, |s| s.status.progress)) })
        };
        log::info!("session result: {v}");
        out.calls.push(Call::Result(v.clone()));
        self.result = Some(v);
    }
}

#[cfg(test)]
mod tests {
    //! The protocol side with a stand-in game: its standing moves on while the world runs. (The
    //! real game with its bot, and the frame carrying its standing: `crates/blacktap/tests/
    //! session.rs`. Building its scenes here would swap the line book the other tests read.)
    use super::*;
    use pav_core::games::SessionStatus;

    fn moment(id: &str, lasts: bool) -> MomentDef {
        MomentDef {
            id: id.into(),
            verb: if lasts { "survive" } else { "reach" }.into(),
            seconds: 10,
            goal_en: "Get there".into(),
            scene: format!("test/moment/{id}"),
            lasts,
        }
    }

    fn session() -> SessionInfo {
        SessionInfo {
            parallel: |seed| format!("test/session/{}", seed % 2),
            minutes: 3,
            moments: vec![moment("reach", false), moment("hold", true)],
        }
    }

    fn info(mode: &str, moment: Option<&str>, seed: u64) -> Info {
        let mut v = serde_json::json!({"me": 0, "players": [{"id": 0, "name": "A"}], "mode": mode, "round": 1, "seed": seed});
        if let Some(m) = moment {
            v["moment"] = m.into();
        }
        serde_json::from_value(v).unwrap()
    }

    /// The stand-in game. Parallel: a tenth of the round a second, finished at `finish_at`.
    /// A moment: decided at `decide_at` (seconds of play).
    struct Fake {
        finish_at: Option<f32>,
        decide_at: Option<(f32, bool)>,
    }

    impl Fake {
        fn standing(&self, t: f32) -> SessionFrame {
            let done = self.finish_at.is_some_and(|f| t >= f);
            let status = SessionStatus {
                progress: if done { 1.0 } else { (t * 0.1).min(0.9) },
                label: format!("{t:.0} s in"),
                finished: done.then_some(true),
            };
            let moment = self.decide_at.filter(|(at, _)| t >= *at).map(|(_, won)| won);
            SessionFrame { status, moment }
        }
    }

    /// One round as the app plays it: the info, the build, ready, the card, the start, then
    /// frames of 1/60 s (the game's time moves only while the world isn't held), time-up after
    /// `limit_s` of play unless a result came, and the end. Returns the round and every call.
    fn play(mode: &str, moment: Option<&str>, game: Fake, limit_s: f32) -> (HookRound, Vec<Call>) {
        let mut r = HookRound::new(session());
        let dt = 1.0 / 60.0;
        let mut calls = Vec::new();
        let out = r.update(HubIn { info: Some(info(mode, moment, 9)), ..Default::default() }, None, dt);
        assert!(out.hold && !out.input && out.build.is_some() && out.calls.is_empty());
        assert!(r.idle());
        if r.built() {
            calls.push(Call::Ready);
        }
        assert!(!r.built(), "ready once");
        let mut game_t = 0.0f32;
        let mut hub_t = -3000.0;
        let start = HubIn { events: vec![Event::Start { in_ms: 3000.0 }], time: hub_t, ..Default::default() };
        let out = r.update(start, Some(&game.standing(game_t)), dt);
        assert!(out.hold && !out.input && !r.idle(), "held in the countdown");
        assert_eq!(r.countdown(), Some(3));
        calls.extend(out.calls);
        let mut timed_up = false;
        while hub_t < limit_s as f64 * 1000.0 + 500.0 {
            hub_t += 1000.0 / 60.0;
            let mut events = Vec::new();
            if !timed_up && hub_t >= limit_s as f64 * 1000.0 {
                timed_up = true;
                events.push(Event::TimeUp { grace_ms: 5000.0 });
            }
            let out = r.update(HubIn { events, time: hub_t, ..Default::default() }, Some(&game.standing(game_t)), dt);
            calls.extend(out.calls);
            assert_eq!(out.input, !out.hold, "the player steers exactly while the world runs");
            if r.result.is_some() {
                assert!(out.hold, "the world holds after the result");
            }
            if !out.hold {
                game_t += dt;
            }
            if r.result.is_some() && hub_t > 0.0 && timed_up {
                break;
            }
        }
        let out = r.update(
            HubIn { events: vec![Event::End { reason: "finished".into() }], time: hub_t, ..Default::default() },
            None,
            dt,
        );
        assert!(out.silent && out.hold && !out.input && r.ended());
        assert!(out.calls.is_empty(), "nothing after the end: {:?}", out.calls);
        (r, calls)
    }

    fn results(calls: &[Call]) -> Vec<&serde_json::Value> {
        calls.iter().filter_map(|c| if let Call::Result(v) = c { Some(v) } else { None }).collect()
    }

    #[test]
    fn a_parallel_round_reports_progress_then_its_time_once() {
        let (r, calls) = play("parallel", None, Fake { finish_at: Some(25.0), decide_at: None }, 60.0);
        assert_eq!(calls.first(), Some(&Call::Ready));
        let progress: Vec<(f64, String)> =
            calls.iter().filter_map(|c| if let Call::Progress(s, l) = c { Some((*s, l.clone())) } else { None }).collect();
        assert!((25..=33).contains(&progress.len()), "about once a second until it is over: {}", progress.len());
        assert!(progress.windows(2).all(|w| w[1].0 >= w[0].0), "progress never goes back");
        assert!(progress.iter().all(|(s, l)| (0.0..=1000.0).contains(s) && !l.is_empty()));
        let res = results(&calls);
        assert_eq!(res.len(), 1, "one result: {calls:?}");
        let t = res[0]["time"].as_f64().expect("a time");
        assert!((24_500.0..=26_000.0).contains(&t), "the time to finish, in ms: {t}");
        assert_eq!(r.result.as_ref(), Some(res[0]));
        assert!(calls.iter().all(|c| !matches!(c, Call::MomentStanding(_))), "no moment in parallel");
    }

    #[test]
    fn a_parallel_round_still_going_at_time_up_reports_its_progress() {
        let (_, calls) = play("parallel", None, Fake { finish_at: None, decide_at: None }, 5.0);
        let res = results(&calls);
        assert_eq!(res.len(), 1, "one result: {calls:?}");
        assert!(res[0].get("time").is_none(), "{}", res[0]);
        let score = res[0]["score"].as_f64().expect("a score");
        assert!((450.0..=520.0).contains(&score), "five seconds in: {score}");
    }

    #[test]
    fn a_moment_is_reported_once_when_the_game_decides_it() {
        for won in [true, false] {
            let (_, calls) = play("moments", Some("reach"), Fake { finish_at: None, decide_at: Some((4.0, won)) }, 10.0);
            let res = results(&calls);
            assert_eq!(res.len(), 1, "one result: {calls:?}");
            assert_eq!(res[0]["won"], won);
            let t = res[0]["time"].as_f64().unwrap();
            assert!((3_900.0..=4_200.0).contains(&t), "when it was decided: {t}");
            assert!(calls.iter().any(|c| matches!(c, Call::MomentStanding(w) if *w == won)), "the page knows the standing");
            assert!(calls.iter().all(|c| !matches!(c, Call::Progress(..))), "no progress in moments");
        }
    }

    #[test]
    fn a_moment_still_going_at_time_up_is_failed_unless_it_lasts() {
        for (id, won) in [("reach", false), ("hold", true)] {
            let (_, calls) = play("moments", Some(id), Fake { finish_at: None, decide_at: None }, 10.0);
            let res = results(&calls);
            assert_eq!(res.len(), 1, "{id}: one result: {calls:?}");
            assert_eq!(res[0]["won"], won, "{id}");
        }
    }

    #[test]
    fn each_round_builds_its_scene_from_the_round_s_seed() {
        let mut r = HookRound::new(session());
        let out = r.update(HubIn { info: Some(info("moments", Some("hold"), 3)), ..Default::default() }, None, 0.1);
        assert_eq!(out.build, Some(("test/moment/hold".into(), session_seed(3, "hold"))));
        let mut r = HookRound::new(session());
        let out = r.update(HubIn { info: Some(info("moments", Some("no-such"), 3)), ..Default::default() }, None, 0.1);
        assert_eq!(out.build, Some(("test/moment/reach".into(), session_seed(3, "reach"))), "an unknown moment: the first");
        let mut r = HookRound::new(session());
        let out = r.update(HubIn { info: Some(info("parallel", None, 3)), ..Default::default() }, None, 0.1);
        let seed = session_seed(3, "parallel");
        assert_eq!(out.build, Some((format!("test/session/{}", seed % 2), seed)));
        // Before the hub answers: held, nothing built.
        let mut r = HookRound::new(session());
        let out = r.update(HubIn::default(), None, 0.1);
        assert!(out.hold && out.build.is_none() && out.calls.is_empty() && r.idle());
    }

    #[test]
    fn nothing_is_sent_after_the_end() {
        for (mode, moment) in [("parallel", None), ("moments", Some("reach"))] {
            let mut r = HookRound::new(session());
            let _ = r.update(HubIn { info: Some(info(mode, moment, 3)), ..Default::default() }, None, 0.1);
            r.built();
            let standing = SessionFrame::default();
            let end = HubIn { events: vec![Event::End { reason: "void".into() }], ..Default::default() };
            let out = r.update(end, Some(&standing), 0.1);
            assert!(out.calls.is_empty() && out.silent, "{mode}: {:?}", out.calls);
            let late = HubIn { events: vec![Event::TimeUp { grace_ms: 1.0 }], time: 5.0, ..Default::default() };
            let out = r.update(late, Some(&standing), 2.0);
            assert!(out.calls.is_empty(), "{mode}: {:?}", out.calls);
        }
    }
}
