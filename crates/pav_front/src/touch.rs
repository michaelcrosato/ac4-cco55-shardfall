//! Touch play for phones and tablets: an add-on beside the pad, keyboard and mouse, which never
//! see it. The app feeds it the screen's touches ([`Touch::event`]) and, each frame, what the HUD
//! shows ([`Touch::set_context`]); it gives back a move stick, camera look, the actions held and
//! pressed, flicks and the pause button ([`Touch::take`]), and draws its controls
//! ([`Touch::draw`]).
//!
//! - **Multitouch:** every finger has one role, kept until it lifts: the floating move stick
//!   (left side, where the thumb lands), a button, a pop-up, or camera look (a drag anywhere
//!   else). Thumbs move, look and press at once.
//! - **Context pop-ups:** the game's prompts (`UiModel::prompts`, "Take the helm") become
//!   buttons above the main ones while they apply; a cinematic gets a hold-to-skip button, the
//!   map a close button, and the game's choices (tiles, results) are tapped where they are: a
//!   tap on another choice moves to it, a tap on the chosen one confirms.
//! - **Swipes dismiss:** a swipe that starts on a toast, a subtitle, a banner or the
//!   objective dismisses it ([`TouchOut::swipes`] and [`Touch::dismissed_at`]); in a menu the
//!   app takes a flick as Back.
//! - **Assists** (the game's to define): while the player plays by touch the app holds the
//!   game's `assist_bit`, so the simulation can automate what touch makes awkward (and replays
//!   keep it). Pushing the stick to its rim holds the `run` action.
//!
//! Sizes come from the screen's shorter side (about 68 mm on a phone), so the controls keep their
//! physical size in portrait (9:16) and landscape (16:9). Everything is in the UI's points.

use std::collections::{BTreeMap, BTreeSet};

use egui::{Align2, Color32, Painter, Pos2, Rect, Stroke, Vec2, pos2, vec2};
use pav_core::play::{HudItem, Overlay, UiModel};
use serde::Deserialize;

use crate::paint;
use crate::theme::{Theme, alpha};

/// A game's touch layout: `[touch]` in its bindings file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TouchConfig {
    /// The button bit held while the player plays by touch (the game's assists read it).
    #[serde(default)]
    pub assist_bit: Option<u32>,
    /// The action held while the move stick is pushed to its rim (on foot: at the helm the
    /// stick sets the sails).
    #[serde(default)]
    pub run: Option<String>,
    /// The action that confirms one of the game's choices (tiles, results).
    #[serde(default)]
    pub confirm: Option<String>,
    /// The action a cinematic's skip holds.
    #[serde(default)]
    pub skip: Option<String>,
    /// The action that opens and closes the map.
    #[serde(default)]
    pub map: Option<String>,
    /// The main buttons, by context: the first set whose `when` applies.
    #[serde(default)]
    pub set: Vec<ButtonSet>,
}

/// The main buttons for one context.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ButtonSet {
    /// "ship" (the HUD shows the ship: at the helm) or "foot" (anything else).
    pub when: String,
    /// The first is the big one; up to four more sit around it.
    pub button: Vec<ButtonDef>,
    /// Up to three small ones along the top, beside pause and the map (what is pressed now
    /// and then: a ration, a sense).
    #[serde(default)]
    pub minor: Vec<ButtonDef>,
}

/// One main button.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ButtonDef {
    /// The binding it presses ("attack").
    pub action: String,
    /// Its word in English; the game's book translates it as `touch.<word>` (lower case,
    /// spaces as underscores).
    pub label: String,
    /// A tap turns it on and the next one off (crouch); otherwise it is held while touched.
    #[serde(default)]
    pub toggle: bool,
}

impl ButtonDef {
    /// The id of its word in the game's book.
    pub fn label_id(&self) -> String {
        let slug: String =
            self.label.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
        format!("touch.{slug}")
    }

    /// Its word, in the language in use.
    pub fn word(&self) -> String {
        pav_core::lines::or_original(&self.label_id(), &self.label)
    }
}

/// A touch's phase (winit's, without its types).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Start,
    Move,
    End,
    Cancel,
}

/// A quick swipe that ended this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swipe {
    /// Where the finger landed.
    pub from: Pos2,
    /// Its direction (unit).
    pub dir: Vec2,
}

/// What the touch screen asks for this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TouchOut {
    /// The move stick, as a pad's left stick (x right, y up), length ≤ 1.
    pub stick: Vec2,
    /// Camera look this frame, degrees (x yaw right, y pitch up), at sensitivity 1.
    pub look: Vec2,
    /// Actions held now.
    pub held: Vec<String>,
    /// Actions pressed since the last frame (never lost, even for the shortest tap).
    pub pressed: Vec<String>,
    /// Flicks that ended this frame.
    pub swipes: Vec<Swipe>,
    /// The pause button was tapped.
    pub pause: bool,
}

/// What is on screen, for the layout: the HUD's items the controls work with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TouchContext {
    /// The player is at the helm (the HUD shows the ship).
    pub ship: bool,
    /// The game's prompts: (action, word, hold).
    pub prompts: Vec<(String, String, bool)>,
    /// A cinematic plays (hold to skip).
    pub cinematic: bool,
    /// The map is open.
    pub map: bool,
    /// The game's choices on screen (tiles, results) and the chosen one.
    pub choices: Vec<Rect>,
    pub focus: usize,
    /// A full-screen overlay is up: no main buttons, no stick.
    pub full: bool,
    /// What a flick dismisses, as the HUD drew it: (key, rectangle).
    pub dismiss: Vec<(String, Rect)>,
    /// Prompts that name no button ("Raise the sails": a push of the stick), shown as words
    /// above the stick (filled by [`Touch::set_context`]).
    pub hints: Vec<String>,
}

impl TouchContext {
    /// The context from the game's UI model and the HUD's rectangles (see [`crate::hud::touch_targets`]).
    pub fn from_ui(ui: &UiModel, choices: Vec<Rect>, dismiss: Vec<(String, Rect)>) -> Self {
        let ship = ui.hud.iter().any(|h| matches!(h, HudItem::Ship { .. }));
        let (cinematic, map, full, focus) = match &ui.overlay {
            Some(Overlay::Cinematic { .. }) => (true, false, false, 0),
            Some(Overlay::Map { .. }) => (false, true, true, 0),
            Some(Overlay::Tiles { focus, .. }) => (false, false, true, *focus),
            Some(Overlay::Results(r)) => (false, false, true, r.focus),
            _ => (false, false, false, 0),
        };
        let prompts = if full || cinematic {
            Vec::new()
        } else {
            ui.prompts.iter().take(3).map(|p| (p.action.clone(), p.label.clone(), p.hold)).collect()
        };
        Self { ship, prompts, cinematic, map, choices, focus, full, dismiss, hints: Vec::new() }
    }
}

/// What a control on screen does.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    /// One of the main buttons (index into the set).
    Main(usize),
    /// One of the small buttons along the top (index into the set's `minor`).
    Minor(usize),
    /// A pop-up for one of the game's prompts (index).
    Popup(usize),
    /// Hold to skip the cinematic.
    Skip,
    /// Close the map.
    CloseMap,
    /// Open the map.
    Map,
    Pause,
}

/// Where the controls sit on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub screen: Rect,
    pub portrait: bool,
    /// Points per "millimetre": the shorter side over 68.
    pub unit: f32,
    /// A finger landing here takes the move stick.
    pub stick_zone: Rect,
    /// Where the idle stick is drawn, and its reach.
    pub stick_home: Pos2,
    pub stick_radius: f32,
    /// Every control: its rectangle (circles fill theirs), what it does, round or a pill.
    pub controls: Vec<(Rect, Control, bool)>,
    /// The HUD keeps above this line (the controls' band).
    pub band_top: f32,
    /// The top row (pause, the map, the small buttons): from this x to the screen's right edge,
    /// down to `row_bottom`.
    pub row_left: f32,
    pub row_bottom: f32,
}

impl Layout {
    /// The layout for a screen, the main buttons in use and the context.
    pub fn new(screen: Rect, mains: usize, minors: usize, ctx: &TouchContext) -> Self {
        let portrait = screen.height() > screen.width();
        let unit = screen.width().min(screen.height()) / 68.0;
        let u = unit;
        let margin = 4.0 * u;
        let big = 14.0 * u;
        let small = 10.0 * u;
        let corner = 8.5 * u;
        let stick_radius = 10.5 * u;
        let bottom = screen.bottom() - margin - if portrait { 3.0 * u } else { 0.0 };
        let mut controls = Vec::new();
        // Pause, top right; the map beside it.
        let pause = Rect::from_center_size(
            pos2(screen.right() - margin - corner * 0.5, screen.top() + margin + corner * 0.5),
            Vec2::splat(corner),
        );
        controls.push((pause, Control::Pause, true));
        let show_mains = !ctx.full && !ctx.cinematic;
        let step = -(corner + 2.5 * u);
        if !ctx.full {
            controls.push((pause.translate(vec2(step, 0.0)), Control::Map, true));
        }
        let stick_radius_ = stick_radius;
        let stick_home_y = bottom - stick_radius_ - 2.0 * u;
        if !ctx.full && !ctx.cinematic {
            for i in 0..minors.min(3) {
                // Landscape: along the top row. Portrait: the row has no room beside the health,
                // so they stack above the stick, in the left thumb's reach.
                let r = if portrait {
                    let c = pos2(
                        screen.left() + margin + corner * 0.5 + u,
                        stick_home_y - stick_radius_ - 3.0 * u - corner * 0.5 - i as f32 * (corner + 2.5 * u),
                    );
                    Rect::from_center_size(c, Vec2::splat(corner))
                } else {
                    pause.translate(vec2(step * (i + 2) as f32, 0.0))
                };
                controls.push((r, Control::Minor(i), true));
            }
        }
        // The main cluster, bottom right: the big button, the others on an arc above and left.
        let main_c = pos2(screen.right() - margin - big * 0.5, bottom - big * 0.5);
        let mut cluster_top = main_c.y - big * 0.5;
        if show_mains && mains > 0 {
            controls.push((Rect::from_center_size(main_c, Vec2::splat(big)), Control::Main(0), true));
            let n = (mains - 1).min(4);
            // Two rings: left of and above the big button, then between them further out.
            let inner = big * 0.5 + small * 0.5 + 2.2 * u;
            let outer = 24.0 * u;
            let spots: &[(f32, f32)] = match n {
                1 => &[(180.0, inner)],
                2 => &[(180.0, inner), (270.0, inner)],
                3 => &[(180.0, inner), (270.0, inner), (235.0, outer)],
                _ => &[(180.0, inner), (270.0, inner), (215.0, outer), (255.0, outer)],
            };
            for (i, (deg, reach)) in spots.iter().enumerate() {
                let a = deg.to_radians();
                let c = main_c + vec2(a.cos(), a.sin()) * *reach;
                let r = Rect::from_center_size(c, Vec2::splat(small));
                cluster_top = cluster_top.min(r.top());
                controls.push((r, Control::Main(i + 1), true));
            }
        }
        // Pop-ups: pills stacked upward, right-aligned: above the cluster in portrait, beside
        // it (to its left) in landscape, where there is no height to spare.
        let pill = vec2(if portrait { 34.0 } else { 30.0 } * u, 8.5 * u);
        let cluster_left = controls
            .iter()
            .filter(|(_, c, _)| matches!(c, Control::Main(_)))
            .map(|(r, _, _)| r.left())
            .fold(main_c.x - big * 0.5, f32::min);
        let (pill_right, mut y) =
            if portrait { (screen.right() - margin, cluster_top - 3.0 * u) } else { (cluster_left - 3.0 * u, bottom) };
        if ctx.cinematic {
            let r = Rect::from_min_size(pos2(screen.right() - margin - pill.x, bottom - pill.y), pill);
            controls.push((r, Control::Skip, false));
        } else if ctx.map {
            let r = Rect::from_min_size(pos2(screen.right() - margin - pill.x, bottom - pill.y), pill);
            controls.push((r, Control::CloseMap, false));
        } else if show_mains {
            for i in 0..ctx.prompts.len().min(3) {
                let r = Rect::from_min_size(pos2(pill_right - pill.x, y - pill.y), pill);
                controls.push((r, Control::Popup(i), false));
                y = r.top() - 2.0 * u;
            }
        }
        let stick_home = pos2(screen.left() + margin + stick_radius + 2.0 * u, stick_home_y);
        let stick_zone = Rect::from_min_max(
            pos2(screen.left(), screen.top() + screen.height() * if portrait { 0.45 } else { 0.3 }),
            pos2(screen.left() + screen.width() * if portrait { 0.5 } else { 0.42 }, screen.bottom()),
        );
        // The HUD keeps above the stick and the pop-ups, and in portrait above the buttons too
        // (in landscape they are at the right edge, where the HUD draws nothing low down).
        let pills_top = controls
            .iter()
            .filter(|(_, c, _)| matches!(c, Control::Popup(_) | Control::Skip | Control::CloseMap))
            .map(|(r, _, _)| r.top())
            .fold(screen.bottom(), f32::min);
        let mut band_top = pills_top - 2.0 * u;
        if show_mains {
            band_top = band_top.min(stick_home.y - stick_radius - 3.0 * u);
            if portrait {
                band_top = band_top.min(cluster_top - 2.0 * u);
                let minors_top = controls
                    .iter()
                    .filter(|(_, c, _)| matches!(c, Control::Minor(_)))
                    .map(|(r, _, _)| r.top())
                    .fold(screen.bottom(), f32::min);
                band_top = band_top.min(minors_top - 2.0 * u);
            }
        }
        let row: Vec<Rect> = controls
            .iter()
            .filter(|(r, c, _)| matches!(c, Control::Pause | Control::Map | Control::Minor(_)) && r.top() < pause.bottom())
            .map(|(r, _, _)| *r)
            .collect();
        let row_left = row.iter().map(|r| r.left()).fold(screen.right(), f32::min) - 2.0 * u;
        let row_bottom = row.iter().map(|r| r.bottom()).fold(screen.top(), f32::max) + 1.5 * u;
        Self { screen, portrait, unit, stick_zone, stick_home, stick_radius, controls, band_top, row_left, row_bottom }
    }

    /// The control under a point (the first, topmost).
    pub fn hit(&self, at: Pos2) -> Option<&Control> {
        let slop = self.unit * 1.2;
        self.controls
            .iter()
            .find(
                |(r, _, round)| {
                    if *round { at.distance(r.center()) <= r.width() * 0.5 + slop } else { r.expand(slop).contains(at) }
                },
            )
            .map(|(_, c, _)| c)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Role {
    /// The floating move stick, centred where the thumb landed.
    Stick { origin: Pos2 },
    /// Camera look.
    Look,
    /// Holds an action while down.
    Hold(String),
    /// Landed on something a flick dismisses (or a choice): no look.
    Still,
    /// Nothing to do (a pause tap, a map toggle, a toggle button).
    Done,
}

#[derive(Clone, Debug)]
struct Finger {
    role: Role,
    start: Pos2,
    pos: Pos2,
}

/// Touch play's state: fingers, toggles and what they asked for since the last frame.
#[derive(Clone, Debug, Default)]
pub struct Touch {
    config: TouchConfig,
    /// The game's action names (a prompt naming anything else is a hint, not a button).
    actions: Vec<String>,
    fingers: BTreeMap<u64, Finger>,
    toggled: BTreeSet<String>,
    pressed: Vec<String>,
    look: Vec2,
    swipes: Vec<Swipe>,
    pause: bool,
    ctx: TouchContext,
    layout: Option<Layout>,
    /// Choices still to step through before the tapped one (+ = right), a step's half and its
    /// timer, and whether to confirm once there.
    steps: u32,
    step_on: bool,
    step_t: f32,
    /// Dismissed items' keys, until they leave the screen.
    dismissed: BTreeSet<String>,
}

impl Touch {
    pub fn new(config: TouchConfig) -> Self {
        Self { config, ..Default::default() }
    }

    /// Touch play for a game's bindings, if they have a `[touch]` layout.
    pub fn from_bindings(b: &crate::bindings::Bindings) -> Option<Self> {
        let config = b.touch.clone()?;
        Some(Self { config, actions: b.actions.iter().map(|a| a.name.clone()).collect(), ..Default::default() })
    }

    pub fn config(&self) -> &TouchConfig {
        &self.config
    }

    /// The main buttons for the context.
    pub fn mains(&self) -> &[ButtonDef] {
        self.set().map(|s| s.button.as_slice()).unwrap_or(&[])
    }

    /// The small buttons for the context.
    pub fn minors(&self) -> &[ButtonDef] {
        self.set().map(|s| s.minor.as_slice()).unwrap_or(&[])
    }

    fn set(&self) -> Option<&ButtonSet> {
        let want = if self.ctx.ship { "ship" } else { "foot" };
        self.config.set.iter().find(|s| s.when == want).or(self.config.set.iter().find(|s| s.when == "foot"))
    }

    /// What is on screen this frame; call before the frame's events are handled.
    pub fn set_context(&mut self, screen: Rect, mut ctx: TouchContext) {
        // A prompt for a gesture rather than a button is a hint (when the actions are known).
        if !self.actions.is_empty() {
            let (buttons, gestures): (Vec<_>, Vec<_>) =
                ctx.prompts.drain(..).partition(|(a, _, _)| self.actions.iter().any(|n| n.eq_ignore_ascii_case(a)));
            ctx.prompts = buttons;
            ctx.hints.extend(gestures.into_iter().map(|(_, w, _)| w));
        }
        // A dismissed item stays dismissed while it is on screen.
        let keys: BTreeSet<&String> = ctx.dismiss.iter().map(|(k, _)| k).collect();
        self.dismissed.retain(|k| keys.contains(k));
        self.ctx = ctx;
        let (mains, minors) = (self.mains().len(), self.minors().len());
        self.layout = Some(Layout::new(screen, mains, minors, &self.ctx));
    }

    /// The layout in use (after [`Self::set_context`]).
    pub fn layout(&self) -> Option<&Layout> {
        self.layout.as_ref()
    }

    /// Where the HUD keeps clear of the controls (for [`crate::hud::HudEnv::touch`]).
    pub fn insets(&self) -> Option<crate::hud::TouchInsets> {
        self.layout.as_ref().map(|l| crate::hud::TouchInsets {
            bottom: l.band_top,
            row_left: l.row_left,
            row_bottom: l.row_bottom,
        })
    }

    /// Items the player flicked away (keys from [`TouchContext::dismiss`]).
    pub fn dismissed(&self) -> &BTreeSet<String> {
        &self.dismissed
    }

    /// Dismisses what a flick from `at` started on, if anything; its key.
    pub fn dismissed_at(&mut self, at: Pos2) -> Option<String> {
        let key = self.ctx.dismiss.iter().find(|(_, r)| r.expand(self.unit()).contains(at)).map(|(k, _)| k.clone())?;
        self.dismissed.insert(key.clone());
        Some(key)
    }

    fn unit(&self) -> f32 {
        self.layout.as_ref().map(|l| l.unit).unwrap_or(10.0)
    }

    /// Any finger down.
    pub fn active(&self) -> bool {
        !self.fingers.is_empty()
    }

    /// A touch: `id` names the finger, `pos` is in points.
    pub fn event(&mut self, id: u64, phase: Phase, pos: Pos2) {
        match phase {
            Phase::Start => {
                let role = self.land(pos);
                self.fingers.insert(id, Finger { role, start: pos, pos });
            }
            Phase::Move => {
                if let Some(f) = self.fingers.get_mut(&id) {
                    if f.role == Role::Look {
                        self.look += pos - f.pos;
                    }
                    f.pos = pos;
                    if let Role::Stick { origin } = &mut f.role {
                        // Past the rim the stick follows the thumb.
                        let r = self.layout.as_ref().map(|l| l.stick_radius).unwrap_or(100.0);
                        let d = pos - *origin;
                        if d.length() > r {
                            *origin = pos - d.normalized() * r;
                        }
                    }
                }
            }
            Phase::End | Phase::Cancel => {
                if let Some(f) = self.fingers.remove(&id) {
                    // A swipe: a finger that travelled far before it lifted, at any speed (the
                    // app may see a quick one's lift a slow frame late).
                    let d = pos - f.start;
                    let far = d.length() >= 9.0 * self.unit();
                    if phase == Phase::End && far && matches!(f.role, Role::Look | Role::Still) {
                        self.swipes.push(Swipe { from: f.start, dir: d.normalized() });
                    }
                }
            }
        }
    }

    /// What a finger landing at `at` takes.
    fn land(&mut self, at: Pos2) -> Role {
        let Some(layout) = self.layout.clone() else { return Role::Look };
        if let Some(c) = layout.hit(at) {
            let c = c.clone();
            return match &c {
                Control::Main(_) | Control::Minor(_) => {
                    let b = match &c {
                        Control::Main(i) => self.mains().get(*i).cloned(),
                        Control::Minor(i) => self.minors().get(*i).cloned(),
                        _ => None,
                    };
                    let Some(b) = b else { return Role::Done };
                    if b.toggle {
                        if !self.toggled.remove(&b.action) {
                            self.toggled.insert(b.action.clone());
                            self.pressed.push(b.action);
                        }
                        Role::Done
                    } else {
                        self.pressed.push(b.action.clone());
                        Role::Hold(b.action)
                    }
                }
                Control::Popup(i) => match self.ctx.prompts.get(*i).cloned() {
                    Some((action, _, _)) => {
                        self.pressed.push(action.clone());
                        Role::Hold(action)
                    }
                    None => Role::Done,
                },
                Control::Skip => match self.config.skip.clone() {
                    Some(a) => {
                        self.pressed.push(a.clone());
                        Role::Hold(a)
                    }
                    None => Role::Done,
                },
                Control::CloseMap | Control::Map => {
                    if let Some(a) = self.config.map.clone() {
                        self.pressed.push(a);
                    }
                    Role::Done
                }
                Control::Pause => {
                    self.pause = true;
                    Role::Done
                }
            };
        }
        // The game's choices: a tap moves to one, a tap on the chosen one confirms.
        if let Some(i) = self.ctx.choices.iter().position(|r| r.contains(at)) {
            let n = self.ctx.choices.len() as u32;
            let i = i as u32;
            let focus = (self.ctx.focus as u32).min(n.saturating_sub(1));
            if i == focus {
                if let Some(a) = self.config.confirm.clone() {
                    self.pressed.push(a);
                }
            } else {
                self.steps = (i + n - focus) % n;
                self.step_on = false;
                self.step_t = 0.0;
            }
            return Role::Done;
        }
        if self.ctx.dismiss.iter().any(|(_, r)| r.expand(layout.unit).contains(at)) {
            return Role::Still;
        }
        if !self.ctx.full && layout.stick_zone.contains(at) {
            // The stick's centre where the thumb lands, kept clear of the screen's edges.
            let r = layout.stick_radius;
            let inner = layout.screen.shrink(r + layout.unit);
            let origin = pos2(at.x.clamp(inner.left(), inner.right()), at.y.clamp(inner.top(), inner.bottom()));
            return Role::Stick { origin };
        }
        Role::Look
    }

    /// This frame's asks; `dt` in seconds. Look comes at 1.5° per unit dragged.
    pub fn take(&mut self, dt: f32) -> TouchOut {
        let unit = self.unit();
        let radius = self.layout.as_ref().map(|l| l.stick_radius).unwrap_or(100.0);
        let mut out = TouchOut::default();
        for f in self.fingers.values() {
            match &f.role {
                Role::Stick { origin } => {
                    let d = (f.pos - *origin) / radius;
                    let v = vec2(d.x, -d.y);
                    let len = v.length();
                    // A small dead zone, then the full range.
                    out.stick = if len < 0.12 { Vec2::ZERO } else { v.normalized() * ((len - 0.12) / 0.88).min(1.0) };
                }
                Role::Hold(a) => {
                    if !out.held.contains(a) {
                        out.held.push(a.clone());
                    }
                }
                _ => {}
            }
        }
        // On foot only: at the helm the stick's rim is the sails.
        if let (Some(run), false) = (&self.config.run, self.ctx.ship) {
            if out.stick.length() >= 0.95 && !out.held.contains(run) {
                out.held.push(run.clone());
            }
        }
        for a in &self.toggled {
            if !out.held.contains(a) {
                out.held.push(a.clone());
            }
        }
        // Stepping to a tapped choice: the stick flicks right and back, a twentieth of a
        // second each way (the game counts a flick per tick, so a frame alone could be missed).
        if self.steps > 0 {
            self.step_t += dt;
            out.stick = if self.step_on { vec2(1.0, 0.0) } else { Vec2::ZERO };
            if self.step_t >= 0.05 {
                self.step_t = 0.0;
                if self.step_on {
                    self.steps -= 1;
                }
                self.step_on = !self.step_on;
            }
        }
        out.pressed = std::mem::take(&mut self.pressed);
        for a in &out.pressed {
            if !out.held.contains(a) {
                out.held.push(a.clone());
            }
        }
        out.look = vec2(self.look.x, -self.look.y) * (1.5 / unit.max(0.1));
        self.look = Vec2::ZERO;
        out.swipes = std::mem::take(&mut self.swipes);
        out.pause = std::mem::take(&mut self.pause);
        out
    }

    /// Lets go of everything (the game paused, the app lost focus).
    pub fn release(&mut self) {
        self.fingers.clear();
        self.pressed.clear();
        self.look = Vec2::ZERO;
        self.steps = 0;
    }

    /// Draws the controls (`time` in seconds, for the pop-ups' pulse).
    pub fn draw(&self, p: &Painter, theme: &Theme, time: f32) {
        let Some(l) = &self.layout else { return };
        let u = l.unit;
        let held: BTreeSet<&str> = self
            .fingers
            .values()
            .filter_map(|f| match &f.role {
                Role::Hold(a) => Some(a.as_str()),
                _ => None,
            })
            .chain(self.toggled.iter().map(|s| s.as_str()))
            .collect();
        // The move stick: where the thumb holds it, else at home, faint.
        if !self.ctx.full && !self.ctx.cinematic {
            let stick = self.fingers.values().find_map(|f| match &f.role {
                Role::Stick { origin } => Some((*origin, f.pos)),
                _ => None,
            });
            let (c, knob, a) = match stick {
                Some((o, at)) => {
                    let d = at - o;
                    (o, o + if d.length() > l.stick_radius { d.normalized() * l.stick_radius } else { d }, 1.0)
                }
                None => (l.stick_home, l.stick_home, 0.55),
            };
            p.circle_filled(c, l.stick_radius, alpha(theme.ink, 0.28 * a));
            p.circle_stroke(c, l.stick_radius, Stroke::new(0.35 * u, alpha(theme.parchment_light, 0.45 * a)));
            p.circle_filled(knob, l.stick_radius * 0.42, alpha(theme.parchment_light, 0.55 * a));
        }
        let mains = self.mains();
        let minors = self.minors();
        let font = |s: f32| theme.bold(s);
        for (r, c, round) in &l.controls {
            let (word, action, accent): (String, Option<&str>, bool) = match c {
                Control::Main(i) => match mains.get(*i) {
                    Some(b) => (b.word(), Some(b.action.as_str()), *i == 0),
                    None => continue,
                },
                Control::Minor(i) => match minors.get(*i) {
                    Some(b) => (b.word(), Some(b.action.as_str()), false),
                    None => continue,
                },
                Control::Popup(i) => match self.ctx.prompts.get(*i) {
                    Some((a, w, _)) => (w.clone(), Some(a.as_str()), true),
                    None => continue,
                },
                Control::Skip => (t!("front.touch.skip"), self.config.skip.as_deref(), true),
                Control::CloseMap => (t!("front.touch.close"), None, true),
                Control::Map => (String::new(), None, false),
                Control::Pause => (String::new(), None, false),
            };
            let down = action.is_some_and(|a| held.contains(a));
            let fill = if down {
                alpha(theme.amber, 0.85)
            } else if accent {
                alpha(theme.ink, 0.62)
            } else {
                alpha(theme.ink, 0.45)
            };
            let edge = if accent { theme.amber_bright } else { theme.parchment_light };
            if *round {
                let rad = r.width() * 0.5;
                p.circle_filled(r.center(), rad, fill);
                p.circle_stroke(r.center(), rad, Stroke::new(0.35 * u, alpha(edge, 0.8)));
                match c {
                    Control::Pause => paint::hamburger(p, r.shrink(r.width() * 0.28), theme.parchment_light),
                    Control::Map => map_glyph(p, r.shrink(r.width() * 0.27), theme.parchment_light, u),
                    _ => {
                        let size = (rad * 0.42).min(fit_text(p, &word, rad * 1.7, theme, rad * 0.42));
                        p.text(r.center(), Align2::CENTER_CENTER, &word, font(size), theme.parchment_light);
                    }
                }
            } else {
                // A pop-up: a pill with the action's word, pulsing gently to say it is new.
                let pulse = 0.5 + 0.5 * (time * 3.0).sin();
                p.rect_filled(*r, r.height() * 0.5, fill);
                p.rect_stroke(
                    *r,
                    r.height() * 0.5,
                    Stroke::new(0.3 * u + 0.25 * u * pulse, alpha(edge, 0.9)),
                    egui::StrokeKind::Inside,
                );
                let size = (r.height() * 0.42).min(fit_text(p, &word, r.width() - 3.0 * u, theme, r.height() * 0.42));
                p.text(r.center(), Align2::CENTER_CENTER, &word, font(size), theme.parchment_light);
            }
        }
        // Hints (a push of the stick): above the stick in landscape, centred above the
        // controls in portrait (the small buttons stand over the stick there).
        if !self.ctx.full && !self.ctx.cinematic {
            let (mut at, align) = if l.portrait {
                (pos2(l.screen.center().x, l.band_top - 1.0 * u), Align2::CENTER_BOTTOM)
            } else {
                (pos2(l.stick_home.x - l.stick_radius, l.stick_home.y - l.stick_radius - 3.0 * u), Align2::LEFT_BOTTOM)
            };
            for h in self.ctx.hints.iter().take(2) {
                paint::text_shadowed(p, at, align, h, theme.bold(3.2 * u), theme.parchment_light, 0.9);
                at.y -= 4.2 * u;
            }
        }
        // Each finger's spot, faint.
        for f in self.fingers.values() {
            if matches!(f.role, Role::Look | Role::Still) {
                p.circle_stroke(f.pos, 3.5 * u, Stroke::new(0.3 * u, alpha(Color32::WHITE, 0.25)));
            }
        }
    }
}

/// The text size at which `s` fits `width` (at most `max`).
fn fit_text(p: &Painter, s: &str, width: f32, theme: &Theme, max: f32) -> f32 {
    let w = paint::text_size(p, s, theme.bold(max)).x;
    if w <= width || w <= 0.0 { max } else { (max * width / w).max(max * 0.45) }
}

/// A folded map.
fn map_glyph(p: &Painter, r: Rect, color: Color32, u: f32) {
    let w = r.width() / 3.0;
    let pts = [
        r.left_top() + vec2(0.0, 0.1 * r.height()),
        r.left_top() + vec2(w, 0.0),
        r.left_top() + vec2(2.0 * w, 0.1 * r.height()),
        r.right_top(),
        r.right_bottom() - vec2(0.0, 0.1 * r.height()),
        r.left_bottom() + vec2(2.0 * w, 0.0),
        r.left_bottom() + vec2(w, -0.1 * r.height()),
        r.left_bottom(),
    ];
    let stroke = Stroke::new(0.35 * u, color);
    p.add(egui::Shape::closed_line(pts.to_vec(), stroke));
    p.line_segment([pts[1], pts[6]], stroke);
    p.line_segment([pts[2], pts[5]], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> TouchConfig {
        TouchConfig {
            assist_bit: Some(21),
            run: Some("sprint".into()),
            confirm: Some("jump".into()),
            skip: Some("drop".into()),
            map: Some("map".into()),
            set: vec![
                ButtonSet {
                    when: "foot".into(),
                    button: vec![
                        ButtonDef { action: "attack".into(), label: "Attack".into(), toggle: false },
                        ButtonDef { action: "jump".into(), label: "Jump".into(), toggle: false },
                        ButtonDef { action: "crouch".into(), label: "Sneak".into(), toggle: true },
                    ],
                    minor: vec![ButtonDef { action: "heal".into(), label: "Grog".into(), toggle: false }],
                },
                ButtonSet {
                    when: "ship".into(),
                    button: vec![ButtonDef { action: "fire".into(), label: "Fire".into(), toggle: false }],
                    minor: Vec::new(),
                },
            ],
        }
    }

    fn landscape() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))
    }

    fn portrait() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(1080.0, 1920.0))
    }

    fn ready(screen: Rect) -> Touch {
        let mut t = Touch::new(config());
        t.set_context(screen, TouchContext::default());
        t
    }

    fn centre_of(t: &Touch, c: &Control) -> Pos2 {
        t.layout().unwrap().controls.iter().find(|(_, k, _)| k == c).unwrap().0.center()
    }

    #[test]
    fn controls_fit_the_screen_and_never_overlap_in_either_orientation() {
        for screen in [landscape(), portrait()] {
            let ctx = TouchContext {
                prompts: vec![("interact".into(), "Take the helm".into(), true), ("jump".into(), "Board".into(), false)],
                ..Default::default()
            };
            let l = Layout::new(screen, 5, 3, &ctx);
            for (i, (a, _, ra)) in l.controls.iter().enumerate() {
                assert!(screen.contains_rect(*a), "{a:?} leaves {screen:?}");
                for (b, _, rb) in &l.controls[i + 1..] {
                    // Circles by their centres; a pill and anything by its rectangle.
                    let apart = if *ra && *rb {
                        a.center().distance(b.center()) >= (a.width() + b.width()) * 0.5
                    } else {
                        !a.intersects(*b)
                    };
                    assert!(apart, "{a:?} overlaps {b:?} on {screen:?}");
                }
            }
            // The main button is a thumb's size: about 14 mm on the shorter side's 68.
            let big = l.controls.iter().find(|(_, c, _)| *c == Control::Main(0)).unwrap().0;
            assert!((big.width() / l.unit - 14.0).abs() < 0.01);
            assert!(l.band_top < screen.bottom() && l.band_top > screen.center().y - screen.height() * 0.2);
        }
    }

    #[test]
    fn a_thumb_on_the_left_steers_and_a_finger_on_the_right_looks_at_the_same_time() {
        let mut t = ready(landscape());
        t.event(1, Phase::Start, pos2(300.0, 800.0));
        t.event(2, Phase::Start, pos2(1300.0, 400.0));
        let r = t.layout().unwrap().stick_radius;
        t.event(1, Phase::Move, pos2(300.0 + r, 800.0));
        t.event(2, Phase::Move, pos2(1400.0, 400.0));
        let out = t.take(1.0 / 60.0);
        assert!(out.stick.x > 0.99 && out.stick.y.abs() < 1e-3, "{:?}", out.stick);
        assert!(out.look.x > 0.0 && out.look.y.abs() < 1e-3, "{:?}", out.look);
        // At the rim the run is held.
        assert!(out.held.contains(&"sprint".to_string()));
        // Look is an impulse: nothing more until the finger moves again.
        assert_eq!(t.take(1.0 / 60.0).look, Vec2::ZERO);
    }

    #[test]
    fn a_button_is_pressed_once_and_held_while_touched_and_a_toggle_flips() {
        let mut t = ready(portrait());
        let attack = centre_of(&t, &Control::Main(0));
        t.event(7, Phase::Start, attack);
        let a = t.take(0.016);
        assert_eq!(a.pressed, vec!["attack".to_string()]);
        assert!(a.held.contains(&"attack".to_string()));
        let b = t.take(0.016);
        assert!(b.pressed.is_empty() && b.held.contains(&"attack".to_string()));
        t.event(7, Phase::End, attack);
        assert!(t.take(0.016).held.is_empty());
        // A tap shorter than a frame still presses.
        t.event(8, Phase::Start, attack);
        t.event(8, Phase::End, attack);
        assert_eq!(t.take(0.016).pressed, vec!["attack".to_string()]);
        let sneak = centre_of(&t, &Control::Main(2));
        t.event(9, Phase::Start, sneak);
        t.event(9, Phase::End, sneak);
        assert!(t.take(0.016).held.contains(&"crouch".to_string()));
        assert!(t.take(0.016).held.contains(&"crouch".to_string()));
        t.event(10, Phase::Start, sneak);
        t.event(10, Phase::End, sneak);
        assert!(!t.take(0.016).held.contains(&"crouch".to_string()));
    }

    #[test]
    fn prompts_pop_up_as_buttons_and_hold_their_action() {
        let mut t = Touch::new(config());
        let ctx = TouchContext { prompts: vec![("interact".into(), "Leave the helm".into(), true)], ..Default::default() };
        t.set_context(landscape(), ctx);
        let at = centre_of(&t, &Control::Popup(0));
        t.event(1, Phase::Start, at);
        let out = t.take(0.016);
        assert_eq!(out.pressed, vec!["interact".to_string()]);
        assert!(t.take(0.016).held.contains(&"interact".to_string()));
    }

    #[test]
    fn the_ship_has_its_own_buttons() {
        let mut t = Touch::new(config());
        t.set_context(landscape(), TouchContext { ship: true, ..Default::default() });
        assert_eq!(t.mains()[0].action, "fire");
        t.set_context(landscape(), TouchContext::default());
        assert_eq!(t.mains()[0].action, "attack");
    }

    #[test]
    fn a_swipe_on_a_toast_dismisses_it_and_a_short_drag_does_not() {
        let mut t = Touch::new(config());
        let toast = Rect::from_min_size(pos2(1400.0, 200.0), vec2(400.0, 60.0));
        let ctx = TouchContext { dismiss: vec![("toast:Saved".into(), toast)], ..Default::default() };
        t.set_context(landscape(), ctx.clone());
        t.event(1, Phase::Start, pos2(1500.0, 230.0));
        t.event(1, Phase::Move, pos2(1800.0, 230.0));
        t.event(1, Phase::End, pos2(1800.0, 230.0));
        let out = t.take(0.016);
        assert_eq!(out.swipes.len(), 1);
        // A finger on a toast doesn't turn the camera.
        assert_eq!(out.look, Vec2::ZERO);
        assert_eq!(t.dismissed_at(out.swipes[0].from).as_deref(), Some("toast:Saved"));
        assert!(t.dismissed().contains("toast:Saved"));
        // It stays dismissed while it shows, and is forgotten once it is gone.
        t.set_context(landscape(), ctx);
        assert!(t.dismissed().contains("toast:Saved"));
        t.set_context(landscape(), TouchContext::default());
        assert!(t.dismissed().is_empty());
        // Short: not a swipe; slow and long: a swipe all the same (a late lift).
        t.event(2, Phase::Start, pos2(1500.0, 230.0));
        t.event(2, Phase::End, pos2(1560.0, 230.0));
        assert!(t.take(0.016).swipes.is_empty());
        t.event(3, Phase::Start, pos2(1500.0, 230.0));
        t.event(3, Phase::End, pos2(1800.0, 230.0));
        assert_eq!(t.take(0.016).swipes.len(), 1);
        // A cancelled finger (the browser took it) is no swipe.
        t.event(4, Phase::Start, pos2(1500.0, 230.0));
        t.event(4, Phase::Cancel, pos2(1800.0, 230.0));
        assert!(t.take(0.016).swipes.is_empty());
    }

    #[test]
    fn tapping_a_choice_steps_to_it_and_tapping_the_chosen_one_confirms() {
        let mut t = Touch::new(config());
        let tiles: Vec<Rect> =
            (0..3).map(|i| Rect::from_min_size(pos2(300.0 + 450.0 * i as f32, 400.0), vec2(400.0, 300.0))).collect();
        t.set_context(landscape(), TouchContext { choices: tiles.clone(), focus: 0, full: true, ..Default::default() });
        t.event(1, Phase::Start, tiles[2].center());
        t.event(1, Phase::End, tiles[2].center());
        // Two flicks right, each a twentieth of a second on and off.
        let mut flicks = 0;
        let mut was = false;
        for _ in 0..60 {
            let out = t.take(1.0 / 60.0);
            let on = out.stick.x > 0.6;
            if on && !was {
                flicks += 1;
            }
            was = on;
        }
        assert_eq!(flicks, 2);
        t.set_context(landscape(), TouchContext { choices: tiles.clone(), focus: 2, full: true, ..Default::default() });
        t.event(2, Phase::Start, tiles[2].center());
        assert_eq!(t.take(0.016).pressed, vec!["jump".to_string()]);
        // A full-screen overlay: no stick, no main buttons.
        assert!(!t.layout().unwrap().controls.iter().any(|(_, c, _)| matches!(c, Control::Main(_))));
    }

    #[test]
    fn a_cinematic_offers_a_hold_to_skip_and_the_map_a_close() {
        let mut t = Touch::new(config());
        t.set_context(portrait(), TouchContext { cinematic: true, ..Default::default() });
        let skip = centre_of(&t, &Control::Skip);
        t.event(1, Phase::Start, skip);
        assert!(t.take(0.016).held.contains(&"drop".to_string()));
        t.event(1, Phase::End, skip);
        t.set_context(portrait(), TouchContext { map: true, full: true, ..Default::default() });
        let close = centre_of(&t, &Control::CloseMap);
        t.event(2, Phase::Start, close);
        assert_eq!(t.take(0.016).pressed, vec!["map".to_string()]);
        let pause = centre_of(&t, &Control::Pause);
        t.event(3, Phase::Start, pause);
        assert!(t.take(0.016).pause);
    }
}
