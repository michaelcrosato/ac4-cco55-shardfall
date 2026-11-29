//! 52in1 sessions (AI Hub Session Protocol v1; docs/AI_HUB.md, "Games on the hook"): Black
//! Tap's parallel Rounds and its moments, from `games/blacktap/session.toml`. The app runs the
//! round around them (`pav_app::session`); everything that decides a result happens here, in the
//! simulation, so every copy and every replay agree.
//!
//! Scenes:
//! - `blacktap/session/<n>`: Round n alone, from its own start (a parallel round). When it is
//!   complete the Tab doesn't flow on: the game says it is finished, and the time is the result.
//! - `blacktap/moment/<id>`: a moment: its Round from a checkpoint (as `blacktap/round/N@step`),
//!   with a clock of its own. It is cleared when its `won` condition holds; failed when its
//!   `fail` condition holds, the Round spills (the ship sinks, the captain falls) or the time
//!   runs out. The clock runs only while the world does, so the hold before the start counts
//!   nothing.

use pav_core::games::{MomentDef, SessionInfo, SessionStatus};
use pav_core::sim::Sim;
use pav_kit::mission::Cond;
use serde::{Deserialize, Serialize};

use crate::game::BlackTap;
use crate::said;

/// `session.toml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionFile {
    /// A round's length (`hub:session-minutes`).
    pub minutes: u32,
    /// The Rounds a parallel round is drawn from.
    pub parallel: Vec<u8>,
    #[serde(default)]
    pub moment: Vec<MomentData>,
}

/// One moment in `session.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MomentData {
    pub id: String,
    pub verb: String,
    pub seconds: u32,
    /// What clears it, in English (the page's `hub:moment` tag).
    pub goal: String,
    /// The checkpoint it starts from: Round `round` at its step `step`.
    pub round: u8,
    pub step: String,
    /// Cleared when this holds (the missions' conditions: flags, counters, `game = "..."`).
    pub won: Cond,
    /// Failed when this holds (besides a spill and the time running out).
    #[serde(default)]
    pub fail: Option<Cond>,
}

impl SessionFile {
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(text)?)
    }

    pub fn moment(&self, id: &str) -> Option<&MomentData> {
        self.moment.iter().find(|m| m.id == id)
    }
}

/// Every `game = "..."` name a moment's conditions use (level_check checks them).
pub fn game_names(m: &MomentData) -> Vec<String> {
    fn walk(c: &Cond, out: &mut Vec<String>) {
        match c {
            Cond::Game(n) => out.push(n.clone()),
            Cond::All(v) | Cond::Any(v) => v.iter().for_each(|c| walk(c, out)),
            Cond::Not(c) => walk(c, out),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&m.won, &mut out);
    if let Some(f) = &m.fail {
        walk(f, &mut out);
    }
    out
}

/// The game's part in a session (`BlackTap::session`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Play {
    /// A parallel round: one Round, alone.
    Round,
    Moment(Moment),
}

/// A moment in play.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moment {
    pub id: String,
    pub seconds: f32,
    /// Seconds of play left.
    pub left: f32,
    /// Cleared (true) or failed (false), once decided: it never changes after.
    pub outcome: Option<bool>,
}

/// The game's sessions for the engine (`Entry::with_session`).
pub fn info() -> SessionInfo {
    let c = crate::content::load().unwrap_or_default();
    SessionInfo {
        parallel: parallel_scene,
        minutes: c.session.minutes,
        moments: c
            .session
            .moment
            .iter()
            .map(|m| MomentDef {
                id: m.id.clone(),
                verb: m.verb.clone(),
                seconds: m.seconds,
                goal_en: m.goal.clone(),
                scene: format!("blacktap/moment/{}", m.id),
                lasts: false,
            })
            .collect(),
    }
}

/// The parallel round's scene from its seed: one of `session.toml`'s Rounds.
pub fn parallel_scene(seed: u64) -> String {
    let c = crate::content::load().unwrap_or_default();
    let rounds = &c.session.parallel;
    let n = if rounds.is_empty() { 1 } else { rounds[(seed % rounds.len() as u64) as usize] };
    format!("blacktap/session/{n}")
}

/// One tick of a moment, after the Round's own rules: its clock and its outcome.
pub fn post(g: &mut BlackTap, sim: &Sim, dt: f32) {
    let Some(Play::Moment(m)) = &g.session else { return };
    if m.outcome.is_some() {
        return;
    }
    let c = g.content();
    let Some(data) = c.session.moment(&m.id) else { return };
    let holds = |cond: &Cond| g.mission.eval(cond, &mut |name, _| crate::rounds::eval(g, sim, name));
    let won = holds(&data.won);
    let failed = g.spilled.is_some() || data.fail.as_ref().is_some_and(holds);
    let Some(Play::Moment(m)) = &mut g.session else { return };
    m.left = (m.left - dt).max(0.0);
    m.outcome = if failed {
        Some(false)
    } else if won {
        Some(true)
    } else if m.left <= 0.0 {
        Some(false)
    } else {
        None
    };
    if let Some(won) = m.outcome {
        let (text, color) = if won { (said!("moment.cleared"), "#e2b04a") } else { (said!("moment.failed"), "#a8322d") };
        g.banner(text, Default::default(), color);
        // The world holds once the app has the result; the Round doesn't spill back meanwhile.
        g.spilled = None;
    }
}

/// The player's standing in a session's round.
pub fn status(g: &BlackTap) -> Option<SessionStatus> {
    let play = g.session.as_ref()?;
    let c = g.content();
    let def = c.missions.get(g.round as usize - 1)?;
    let steps = def.step.len().max(1);
    let done = if g.mission.complete { steps } else { g.mission.step.min(steps) };
    let finished = match play {
        Play::Round => g.mission.complete.then_some(true),
        Play::Moment(m) => m.outcome,
    };
    let label = if g.mission.complete {
        said!("session.finished")
    } else {
        said!("session.progress", round = g.round, step = done + 1, steps = steps)
    };
    Some(SessionStatus { progress: done as f32 / steps as f32, label: label.logical(), finished })
}

/// A moment's outcome, once decided.
pub fn moment_outcome(g: &BlackTap) -> Option<bool> {
    match &g.session {
        Some(Play::Moment(m)) => m.outcome,
        _ => None,
    }
}

/// The HUD's clock for a moment: the time left, as a bar.
pub fn hud(g: &BlackTap, ui: &mut pav_core::play::UiModel) {
    let Some(Play::Moment(m)) = &g.session else { return };
    let color = if m.left < 10.0 { "#a8322d" } else { "#e2b04a" };
    ui.hud.insert(
        0,
        pav_core::play::HudItem::Bar {
            label: pav_core::t!("hud.moment.time", seconds = m.left.ceil() as i64),
            frac: (m.left / m.seconds.max(0.1)).clamp(0.0, 1.0),
            color: color.into(),
        },
    );
}
