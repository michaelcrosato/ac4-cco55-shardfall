//! The game's own front end in the window: when the start scene is a game with a front end
//! (`Entry::front_end`) and the app is not in developer mode (`--dev`, `?dev=1`), the window
//! runs this path instead of the engine demo's: title, menus, settings and pause from
//! `pav_front::frontend`, attract mode (the sim host's autopilot plays the game's bot), the HUD
//! from the game's `UiModel`, the game's camera, its music and ambience, and its bindings
//! (`bindings.toml`) for keyboard, mouse and gamepad.

use std::collections::BTreeSet;

use glam::{Vec2, Vec3};
use pav_core::play::{CameraHint, FrontEndInfo, PlayFrame};
use pav_core::{InputFrame, Sim};
use pav_front::bindings::{Bindings, PadButton};
use pav_front::frontend::{Command, FrontEnd, Mode, Platform};
use pav_front::glyph::GlyphFamily;
use pav_front::input::{Nav, UiInput as UiIn};
use pav_front::settings::Settings as UiSettings;
use pav_front::theme::Theme;
use web_time::Instant;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};

use super::App;
use crate::input::key_from_name;

/// Which device the player last used (prompts show its glyphs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dev {
    Keyboard,
    Pad,
    Touch,
}

/// The front end's state in the window.
pub(crate) struct PlayApp {
    fe: FrontEnd,
    info: FrontEndInfo,
    theme: Theme,
    bindings: Bindings,
    store: crate::store::AppStore,
    save_key: String,
    /// The game's last camera: the move stick turns relative to it.
    last_hint: Option<CameraHint>,
    dev: Dev,
    family: GlyphFamily,
    /// Keys down now, and keys and buttons pressed since the last frame.
    keys: BTreeSet<KeyCode>,
    key_taps: Vec<KeyCode>,
    mouse: BTreeSet<u8>,
    mouse_taps: Vec<u8>,
    wheel: f32,
    /// Mouse movement since the last frame (px), and the point "any input" measures from.
    mouse_delta: Vec2,
    cursor: Vec2,
    any_anchor: Option<Vec2>,
    touch_any: bool,
    /// This frame's clicks came from a finger (they don't count as "any input" on phones).
    touch_tapped: bool,
    /// Pad buttons held last frame, the stick direction held for menu repeat and its timer.
    pad_prev: BTreeSet<PadButton>,
    stick_dir: Option<Nav>,
    stick_timer: f32,
    prev_held: u32,
    audio_locked: bool,
    banks_loaded: bool,
    mobile: bool,
    started: bool,
    last: Instant,
    /// Seconds since the scene in the sim was requested (the title fades in after a cut).
    since_load: f32,
    /// Remembered progress (game JSON).
    progress: Option<serde_json::Value>,
    /// Raw mouse motion (pointer locked) since the last frame, and whether the pointer is ours.
    mouse_raw: Vec2,
    grabbed: bool,
    theme_installed: bool,
    /// The mode last published to the page / log (browser checks read it).
    published: String,
    /// The ☰ button's centre last published (CSS px), once drawn.
    published_menu: Option<(i32, i32)>,
    /// Wall-clock seconds since the last frame, uncapped (idle timers count real time even
    /// when frames are slow, as on SwiftShader).
    wall_dt: f32,
    /// What the game's cues look like (`fx.toml`).
    fx_bank: Option<std::sync::Arc<pav_view::cue_fx::FxBank>>,
    /// The next scene load is a Continue (the game's progress names the scene).
    continue_next: bool,
    /// The controller's rumble (the game's `FrameEffects::rumble`, when Vibration is on).
    rumble: crate::rumble::Rumble,
    /// In a 52in1 session (`crate::session`): the front end stays on its play screen (the HUD
    /// only) and never runs its title, menus, pause, attract or kiosk; the session loads the
    /// round's scene and nothing is saved.
    session: bool,
    /// What the platform allows (a front end made afresh when a session never comes).
    platform: Platform,
    /// Touch play (`pav_front::touch`): the game's `[touch]` layout, and this frame's touches
    /// as they came (finger, phase, pixels), handled in `frame_play`.
    touch: Option<pav_front::touch::Touch>,
    touch_events: Vec<(u64, pav_front::touch::Phase, Vec2)>,
    /// Touch play's controls showed last frame (the HUD kept above them).
    touch_shown: bool,
    /// What `publish_touch` last told the page.
    published_touch: String,
    /// Fingers down outside play: where each landed (a tap clicks there when it lifts).
    tap_from: std::collections::BTreeMap<u64, Vec2>,
}

/// `MobileMenu` → `mobile_menu`.
fn snake(mode: Mode) -> String {
    let mut out = String::new();
    for (i, c) in format!("{mode:?}").chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Tells the page (and the log) which saves were found at start: `data-store` lists
/// `settings` and `progress` (the browser check reads it after a reload).
fn publish_store(settings: bool, progress: bool) {
    let found: Vec<&str> = [("settings", settings), ("progress", progress)].iter().filter(|f| f.1).map(|f| f.0).collect();
    log::info!("store: found [{}]", found.join(","));
    #[cfg(target_arch = "wasm32")]
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.set_attribute("data-store", &found.join(","));
    }
}

/// Tells the page (and the log) which screen the front end shows.
fn publish_mode(name: &str, menu_button: Option<(f32, f32)>) {
    log::info!("frontend: {name}");
    #[cfg(target_arch = "wasm32")]
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.set_attribute("data-frontend", name);
        if let Some((x, y)) = menu_button {
            let _ = body.set_attribute("data-menu-x", &format!("{x:.0}"));
            let _ = body.set_attribute("data-menu-y", &format!("{y:.0}"));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = menu_button;
}

/// Tells the page (and the log) about touch play: whether its controls show, the pause button's
/// centre (CSS px) and the move stick, as "x,y" in hundredths (the browser checks read them).
fn publish_touch(state: &str) {
    log::debug!("touch: {state}");
    #[cfg(target_arch = "wasm32")]
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.set_attribute("data-touch", state);
    }
}

const NAV_KEYS: &[(KeyCode, Nav)] = &[
    (KeyCode::ArrowUp, Nav::Up),
    (KeyCode::KeyW, Nav::Up),
    (KeyCode::ArrowDown, Nav::Down),
    (KeyCode::KeyS, Nav::Down),
    (KeyCode::ArrowLeft, Nav::Left),
    (KeyCode::KeyA, Nav::Left),
    (KeyCode::ArrowRight, Nav::Right),
    (KeyCode::KeyD, Nav::Right),
    (KeyCode::Enter, Nav::Confirm),
    (KeyCode::Space, Nav::Confirm),
    (KeyCode::NumpadEnter, Nav::Confirm),
    (KeyCode::Backspace, Nav::Back),
    (KeyCode::KeyQ, Nav::TabPrev),
    (KeyCode::KeyE, Nav::TabNext),
    (KeyCode::Tab, Nav::Context),
    (KeyCode::KeyM, Nav::Map),
];

fn mouse_code(b: MouseButton) -> u8 {
    match b {
        MouseButton::Left => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
        _ => 3,
    }
}

fn mouse_name(n: &str) -> Option<u8> {
    match n {
        "Left" => Some(0),
        "Right" => Some(1),
        "Middle" => Some(2),
        _ => None,
    }
}

fn gilrs_button(b: PadButton) -> Option<gilrs::Button> {
    use gilrs::Button as G;
    Some(match b {
        PadButton::South => G::South,
        PadButton::East => G::East,
        PadButton::North => G::North,
        PadButton::West => G::West,
        PadButton::LeftTrigger => G::LeftTrigger,
        PadButton::RightTrigger => G::RightTrigger,
        PadButton::LeftTrigger2 => G::LeftTrigger2,
        PadButton::RightTrigger2 => G::RightTrigger2,
        PadButton::LeftThumb => G::LeftThumb,
        PadButton::RightThumb => G::RightThumb,
        PadButton::DPadUp => G::DPadUp,
        PadButton::DPadDown => G::DPadDown,
        PadButton::DPadLeft => G::DPadLeft,
        PadButton::DPadRight => G::DPadRight,
        PadButton::Start => G::Start,
        PadButton::Select => G::Select,
        // The PS button (gilrs's Mode, the standard mapping's 16) belongs to the system and to
        // 52in1's bar: it maps to nothing. The touchpad isn't in the standard mapping.
        PadButton::Touchpad => return None,
    })
}

/// The player's 52in1 music and effects volumes (1, 1 outside the hub).
fn hub_volumes(hub: Option<&crate::hub::Settings>) -> (f32, f32) {
    hub.map_or((1.0, 1.0), |h| (h.music.clamp(0.0, 1.0), h.effects.clamp(0.0, 1.0)))
}

/// Create and Options held together open 52in1's bar: that pair means nothing to the game.
fn drop_hub_chord(held: &mut BTreeSet<PadButton>) {
    if held.contains(&PadButton::Select) && held.contains(&PadButton::Start) {
        held.remove(&PadButton::Select);
        held.remove(&PadButton::Start);
    }
}

const ALL_PAD: [PadButton; 17] = [
    PadButton::South,
    PadButton::East,
    PadButton::North,
    PadButton::West,
    PadButton::LeftTrigger,
    PadButton::RightTrigger,
    PadButton::LeftTrigger2,
    PadButton::RightTrigger2,
    PadButton::LeftThumb,
    PadButton::RightThumb,
    PadButton::DPadUp,
    PadButton::DPadDown,
    PadButton::DPadLeft,
    PadButton::DPadRight,
    PadButton::Start,
    PadButton::Select,
    PadButton::Touchpad,
];

/// One frame of the gamepad.
#[derive(Default)]
struct PadNow {
    held: BTreeSet<PadButton>,
    left: Vec2,
    right: Vec2,
    triggers: [f32; 2],
    name: Option<String>,
    any: bool,
}

fn deadzone(v: Vec2, dz: f32) -> Vec2 {
    let l = v.length();
    if l < dz { Vec2::ZERO } else { v / l * ((l - dz) / (1.0 - dz)).min(1.0) }
}

impl PlayApp {
    /// The front end for the start scene's game, unless in developer mode or the scene has none.
    /// In a 52in1 session (`session`) it shows the game's HUD and nothing else.
    pub(crate) fn for_scene(scene: &str, dev: bool, kiosk: bool, session: bool) -> Option<Self> {
        if dev {
            return None;
        }
        let key = scene.split('/').next().unwrap_or(scene);
        let info = (pav_core::games::find(key)?.front_end?)();
        let theme = Theme::from_toml(&info.theme).unwrap_or_else(|e| {
            log::warn!("ui theme: {e:#}");
            Theme::default()
        });
        let bindings = Bindings::from_toml(&info.bindings).unwrap_or_else(|e| {
            log::warn!("bindings: {e:#}");
            Bindings::default()
        });
        let mut store = crate::store::AppStore;
        let save_key = if info.save_key.is_empty() { key.to_string() } else { info.save_key.clone() };
        use pav_core::persist::Store;
        let stored = store.get(&format!("{save_key}_settings"));
        let (settings, err) = match &stored {
            Some(text) => UiSettings::load(text),
            None => (UiSettings::default(), None),
        };
        if let Some(e) = err {
            log::warn!("settings were reset: {e}");
        }
        // First run: keep the defaults, so later runs (and the page) find a save.
        if stored.is_none() {
            if let Ok(text) = serde_json::to_string(&settings) {
                store.set(&format!("{save_key}_settings"), &text);
            }
        }
        let progress: Option<serde_json::Value> =
            store.get(&format!("{save_key}_progress")).and_then(|t| serde_json::from_str(&t).ok());
        publish_store(stored.is_some(), progress.is_some());
        let mobile = crate::platform::touch_screen();
        let platform = Platform { mobile, kiosk, can_quit: cfg!(not(target_arch = "wasm32")) };
        let bindings_touch = pav_front::touch::Touch::from_bindings(&bindings);
        let mut fe = FrontEnd::new(info.clone(), settings, platform, progress.is_some());
        if session {
            // Straight to the play screen: no title, and no first scene of its own to load.
            fe.show(Mode::Play);
        }
        let fx_bank = info.banks.iter().find(|(n, _)| n == "fx").and_then(|(_, t)| match pav_view::cue_fx::FxBank::parse(t) {
            Ok(b) => Some(std::sync::Arc::new(b)),
            Err(e) => {
                log::warn!("fx bank: {e}");
                None
            }
        });
        Some(Self {
            fe,
            info,
            theme,
            bindings,
            store,
            save_key,
            last_hint: None,
            dev: if mobile { Dev::Touch } else { Dev::Keyboard },
            family: GlyphFamily::Keyboard,
            keys: BTreeSet::new(),
            key_taps: Vec::new(),
            mouse: BTreeSet::new(),
            mouse_taps: Vec::new(),
            wheel: 0.0,
            mouse_delta: Vec2::ZERO,
            cursor: Vec2::ZERO,
            any_anchor: None,
            touch_any: false,
            touch_tapped: false,
            pad_prev: BTreeSet::new(),
            stick_dir: None,
            stick_timer: 0.0,
            prev_held: 0,
            audio_locked: cfg!(target_arch = "wasm32"),
            banks_loaded: false,
            mobile,
            started: false,
            last: Instant::now(),
            since_load: 0.0,
            progress,
            mouse_raw: Vec2::ZERO,
            grabbed: false,
            theme_installed: false,
            published: String::new(),
            published_menu: None,
            wall_dt: 0.0,
            fx_bank,
            continue_next: false,
            rumble: Default::default(),
            session,
            platform,
            touch: bindings_touch,
            touch_events: Vec::new(),
            touch_shown: false,
            published_touch: String::new(),
            tap_from: Default::default(),
        })
    }

    /// The hub turned out not to be there (`connect()` gave null): the game plays as it does on
    /// its own, from its title.
    pub(crate) fn leave_session(&mut self) {
        if self.session {
            self.session = false;
            self.fe = FrontEnd::new(self.info.clone(), self.fe.settings().clone(), self.platform, self.progress.is_some());
        }
    }

    /// Raw mouse motion (device events): turns the camera while the pointer is locked.
    pub(crate) fn mouse_motion(&mut self, d: Vec2) {
        if self.grabbed {
            self.mouse_raw += d;
        }
    }

    /// The scene the window starts in (the title backdrop, or attract on phones and kiosks). In
    /// a session nothing heavy: the round's scene comes once the hub says who plays.
    pub(crate) fn start_scene(&self) -> String {
        if self.session { "empty".into() } else { self.info.title_scene.clone() }
    }

    pub(crate) fn window_title(&self) -> String {
        format!("{} — {}", self.info.title, self.info.tagline)
    }

    fn save_settings(&mut self) {
        use pav_core::persist::Store;
        if let Ok(text) = serde_json::to_string(self.fe.settings()) {
            self.store.set(&format!("{}_settings", self.save_key), &text);
        }
    }

    fn save_progress(&mut self, p: &serde_json::Value) {
        use pav_core::persist::Store;
        if self.progress.as_ref() == Some(p) {
            return;
        }
        self.progress = Some(p.clone());
        self.fe.set_has_progress(true);
        self.store.set(&format!("{}_progress", self.save_key), &p.to_string());
    }

    /// The payload a freshly built game scene gets (`Game::restore`).
    fn restore_payload(&self, demo: bool) -> serde_json::Value {
        serde_json::json!({
            "settings": self.fe.settings(),
            "progress": self.progress.clone().unwrap_or(serde_json::Value::Null),
            "demo": demo,
        })
    }
}

impl App {
    /// Window events while the game's front end runs. Returns true when handled.
    pub(super) fn play_window_event(&mut self, el: &ActiveEventLoop, event: &WindowEvent) -> bool {
        let Some(p) = self.play.as_mut() else { return false };
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                #[cfg(target_arch = "wasm32")]
                {
                    p.audio_locked = false;
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if !event.repeat {
                                p.key_taps.push(code);
                            }
                            p.keys.insert(code);
                            p.dev = Dev::Keyboard;
                        }
                        ElementState::Released => {
                            p.keys.remove(&code);
                        }
                    }
                }
                #[cfg(target_arch = "wasm32")]
                self.resume_audio();
                true
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let c = mouse_code(*button);
                match state {
                    ElementState::Pressed => {
                        p.mouse_taps.push(c);
                        p.mouse.insert(c);
                        if !p.mobile {
                            p.dev = Dev::Keyboard;
                        }
                    }
                    ElementState::Released => {
                        p.mouse.remove(&c);
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    p.audio_locked = false;
                    self.resume_audio();
                }
                false // egui also gets clicks (menus)
            }
            WindowEvent::MouseWheel { delta, .. } => {
                p.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(d) => d.y as f32 / 40.0,
                };
                false
            }
            WindowEvent::CursorMoved { position, .. } => {
                let pos = Vec2::new(position.x as f32, position.y as f32);
                p.mouse_delta += pos - p.cursor;
                p.cursor = pos;
                false
            }
            WindowEvent::Touch(t) => {
                p.touch_any = true;
                p.dev = Dev::Touch;
                let at = Vec2::new(t.location.x as f32, t.location.y as f32);
                use pav_front::touch::Phase;
                let phase = match t.phase {
                    winit::event::TouchPhase::Started => Phase::Start,
                    winit::event::TouchPhase::Moved => Phase::Move,
                    winit::event::TouchPhase::Ended => Phase::End,
                    winit::event::TouchPhase::Cancelled => Phase::Cancel,
                };
                p.touch_events.push((t.id, phase, at));
                log::debug!("touch {} {phase:?} {:.0},{:.0}", t.id, at.x, at.y);
                // Outside play a tap is a click where the finger landed (the ☰ button, menus),
                // once it lifts without travelling (a swipe is Back, not a click; how long it
                // stayed down doesn't matter: a slow frame can hold a quick tap's lift back); in
                // play the touch controls take it (a click there would be the mouse's attack).
                let playing = p.fe.game_input() && p.touch.is_some();
                match phase {
                    Phase::Start => {
                        p.tap_from.insert(t.id, at);
                    }
                    Phase::End => {
                        if let Some(from) = p.tap_from.remove(&t.id) {
                            let still = (at - from).length()
                                < 24.0 * self.gfx.as_ref().map(|g| g.window.scale_factor() as f32).unwrap_or(1.0);
                            if !playing && still {
                                p.cursor = from;
                                p.any_anchor = Some(from);
                                p.mouse_taps.push(0);
                                p.touch_tapped = true;
                            }
                        }
                    }
                    Phase::Cancel => {
                        p.tap_from.remove(&t.id);
                    }
                    Phase::Move => {}
                }
                #[cfg(target_arch = "wasm32")]
                {
                    p.audio_locked = false;
                    self.resume_audio();
                }
                false
            }
            WindowEvent::CloseRequested => {
                el.exit();
                true
            }
            _ => false,
        }
    }

    fn play_load(&mut self, scene: &str, seed: u64, autopilot: bool) {
        let Some(host) = &self.host else { return };
        let Some(p) = self.play.as_mut() else { return };
        let continued = std::mem::take(&mut p.continue_next)
            .then(|| p.progress.as_ref().and_then(|v| v.get("continue_scene")).and_then(|s| s.as_str()).map(String::from))
            .flatten();
        let scene = continued.as_deref().unwrap_or(scene);
        let payload = p.restore_payload(autopilot);
        let scene_name = scene.to_string();
        host.exec(move |sim| match Sim::new(&scene_name, seed) {
            Ok(mut fresh) => {
                if let Some(g) = fresh.state.play.as_mut() {
                    g.restore(&payload);
                }
                *sim = fresh;
            }
            Err(e) => log::error!("could not load scene '{scene_name}': {e:#}"),
        });
        host.set_control(|c| {
            c.autopilot = autopilot;
            c.paused = false;
            c.rewinding = false;
        });
        *host.shared.input.lock().unwrap() = InputFrame::default();
        self.builder = pav_view::ViewBuilder::new();
        self.builder.fx_bank = p.fx_bank.clone();
        if let Some(g) = &mut self.gfx {
            g.renderer.clear_particles();
        }
        p.since_load = 0.0;
        p.last_hint = None;
        self.scene_name = scene.to_string();
        p.fe.on_scene_loaded();
    }

    /// A session's round (`crate::session`): its scene from its seed, with the player's
    /// settings (subtitles, colour-blind palette...) but no saved progress, held still until the
    /// start. A scene that can't be built means the game can't play this round: `fail()`.
    fn play_session_load(&mut self, scene: &str, seed: u64) {
        let Some(host) = &self.host else { return };
        let Some(p) = self.play.as_mut() else { return };
        let payload = serde_json::json!({ "settings": p.fe.settings(), "progress": serde_json::Value::Null, "demo": false });
        let scene_name = scene.to_string();
        host.exec(move |sim| match Sim::new(&scene_name, seed) {
            Ok(mut fresh) => {
                if let Some(g) = fresh.state.play.as_mut() {
                    g.restore(&payload);
                }
                *sim = fresh;
            }
            Err(e) => {
                log::error!("could not load the session's scene '{scene_name}': {e:#}");
                crate::hub::fail(&format!("could not build the round ({scene_name}): {e:#}"));
            }
        });
        host.set_control(|c| {
            c.autopilot = false;
            c.paused = true;
            c.rewinding = false;
        });
        *host.shared.input.lock().unwrap() = InputFrame::default();
        self.builder = pav_view::ViewBuilder::new();
        self.builder.fx_bank = p.fx_bank.clone();
        if let Some(g) = &mut self.gfx {
            g.renderer.clear_particles();
        }
        p.since_load = 0.0;
        p.last_hint = None;
        self.scene_name = scene.to_string();
    }

    /// A 52in1 session on a hook game (`crate::session`), each frame and, in the browser,
    /// every 50 ms between frames: the hub's events, the round's scene, the hold, the reports.
    /// Returns whether the player may steer (always outside a session).
    pub(super) fn tick_session(&mut self) -> bool {
        let Some(host) = &self.host else { return true };
        let Some(r) = self.session.as_mut() else { return true };
        if r.info.is_none() && !crate::hub::waiting() && !crate::hub::active() {
            // No hub answered after all: play on as the game does on its own.
            log::info!("no 52in1 session after all: the game plays on its own");
            self.session = None;
            if let Some(p) = self.play.as_mut() {
                p.leave_session();
            }
            return true;
        }
        let now = Instant::now();
        let dt = self.session_at.map_or(0.0, |t| (now - t).as_secs_f32()).min(0.25);
        self.session_at = Some(now);
        host.pump();
        let (_, curr, _, _) = host.frames();
        let standing = curr.play.as_ref().and_then(|p| p.session.clone());
        let out = r.update(crate::session::HubIn::read(r.info.is_none()), standing.as_ref(), dt);
        for c in &out.calls {
            c.send();
        }
        if let Some((scene, seed)) = &out.build {
            self.play_session_load(scene, *seed);
            if self.session.as_mut().is_some_and(|r| r.built()) {
                crate::session::Call::Ready.send();
            }
        }
        if let Some(host) = &self.host {
            host.set_control(|c| c.paused = out.hold);
        }
        if out.silent {
            if let Some(a) = &self.audio {
                a.set_master(0.0);
            }
        }
        out.input
    }

    /// Reads the first gamepad.
    fn play_pad(&mut self) -> PadNow {
        let mut now = PadNow::default();
        let Some(g) = &mut self.input.gilrs else { return now };
        while let Some(ev) = g.next_event() {
            if let gilrs::EventType::ButtonPressed(b, _) = ev.event
                && b != gilrs::Button::Mode
            {
                now.any = true;
            }
        }
        if let Some((_, gp)) = g.gamepads().next() {
            now.name = Some(gp.name().to_string());
            for b in ALL_PAD {
                if let Some(gb) = gilrs_button(b) {
                    let pressed = if matches!(b, PadButton::LeftTrigger2 | PadButton::RightTrigger2) {
                        gp.button_data(gb).map(|d| d.value()).unwrap_or(0.0) > 0.35
                    } else {
                        gp.is_pressed(gb)
                    };
                    if pressed {
                        now.held.insert(b);
                    }
                }
            }
            drop_hub_chord(&mut now.held);
            use gilrs::Axis;
            now.left = deadzone(Vec2::new(gp.value(Axis::LeftStickX), gp.value(Axis::LeftStickY)), 0.18);
            now.right = deadzone(Vec2::new(gp.value(Axis::RightStickX), gp.value(Axis::RightStickY)), 0.2);
            let t = |b| gp.button_data(b).map(|d| d.value()).unwrap_or(0.0);
            now.triggers = [t(gilrs::Button::LeftTrigger2), t(gilrs::Button::RightTrigger2)];
            if !now.held.is_empty()
                || now.left.length() > 0.35
                || now.right.length() > 0.35
                || now.triggers.iter().any(|&v| v > 0.2)
            {
                now.any = true;
            }
        }
        now
    }

    /// One frame of the game's front end.
    pub(super) fn frame_play(&mut self) {
        if self.gfx.is_none() || self.host.is_none() {
            return;
        }
        // A 52in1 session: the hub's round runs every frame, whether or not the player steers.
        let session_input = self.tick_session();
        let in_session = self.session.is_some();
        if self.session.as_ref().is_some_and(|r| r.idle()) {
            // Before the start the hub's card covers the game: the frame is only cleared (a
            // browser that sees nothing drawn may stop asking for frames), leaving the machine to
            // copies still loading (the hub's test runs up to four on one); the first heavy draw
            // waits for the countdown.
            if let Some(p) = self.play.as_mut() {
                p.last = Instant::now();
            }
            if let Some(g) = &mut self.gfx {
                g.clear_frame();
            }
            return;
        }
        let silent = self.session.as_ref().is_some_and(|r| r.ended());
        let countdown = self.session.as_ref().and_then(|r| r.countdown());
        // A session on a software GPU (the hub's test runs up to four copies on SwiftShader):
        // the lightest drawing, so every copy keeps up with the round. Real GPUs draw as chosen.
        let software = in_session
            && self.gfx.as_ref().is_some_and(|g| g.adapter.get_info().device_type == pav_render::wgpu::DeviceType::Cpu);
        let now = Instant::now();
        let dt = {
            let p = self.play.as_mut().unwrap();
            let wall = (now - p.last).as_secs_f32();
            p.wall_dt = wall.min(2.0);
            p.last = now;
            wall.min(0.1)
        };
        let pad = self.play_pad();
        let p = self.play.as_mut().unwrap();
        if !p.started {
            p.started = true;
            let scene = p.start_scene();
            let title = p.window_title();
            if let Some(g) = &self.gfx {
                g.window.set_title(&title);
            }
            // Phones and kiosks start in attract: the front end asks for its first segment.
            let _ = scene;
        }
        p.since_load += dt;

        // ---- devices → the front end's input
        if pad.any {
            p.dev = Dev::Pad;
            p.family = pad.name.as_deref().map(pav_front::glyph::family_from_pad_name).unwrap_or(GlyphFamily::Xbox);
        }
        let mut ui = UiIn { stick: pad.left, ..Default::default() };
        for &code in &p.key_taps {
            if code == KeyCode::Escape {
                // The front end acts on the first that changes the screen (pause or back).
                ui.nav.extend([Nav::Back, Nav::Start]);
            } else if let Some((_, n)) = NAV_KEYS.iter().find(|(k, _)| *k == code) {
                ui.nav.push(*n);
            }
        }
        let pad_taps: Vec<PadButton> = pad.held.difference(&p.pad_prev).copied().collect();
        for b in &pad_taps {
            ui.nav.push(match b {
                PadButton::DPadUp => Nav::Up,
                PadButton::DPadDown => Nav::Down,
                PadButton::DPadLeft => Nav::Left,
                PadButton::DPadRight => Nav::Right,
                PadButton::South => Nav::Confirm,
                PadButton::East => Nav::Back,
                PadButton::LeftTrigger => Nav::TabPrev,
                PadButton::RightTrigger => Nav::TabNext,
                PadButton::North => Nav::Context,
                PadButton::Start => Nav::Start,
                PadButton::Select | PadButton::Touchpad => Nav::Map,
                _ => continue,
            });
        }
        // The left stick moves the focus too, repeating after 350 ms then every 90 ms.
        let stick = pad.left;
        let dir = if stick.length() < 0.5 {
            None
        } else if stick.x.abs() > stick.y.abs() {
            Some(if stick.x > 0.0 { Nav::Right } else { Nav::Left })
        } else {
            Some(if stick.y > 0.0 { Nav::Up } else { Nav::Down })
        };
        if dir != p.stick_dir {
            p.stick_dir = dir;
            p.stick_timer = 0.35;
            if let Some(d) = dir {
                ui.nav.push(d);
            }
        } else if let Some(d) = dir {
            p.stick_timer -= dt;
            if p.stick_timer <= 0.0 {
                p.stick_timer = 0.09;
                ui.nav.push(d);
            }
        }
        let moved = match p.any_anchor {
            Some(a) => (p.cursor - a).length() > 8.0,
            None => {
                p.any_anchor = Some(p.cursor);
                false
            }
        };
        if moved {
            p.any_anchor = Some(p.cursor);
        }
        ui.any = !p.key_taps.is_empty()
            || (!p.mouse_taps.is_empty() && !(p.touch_tapped && p.mobile))
            || p.wheel != 0.0
            || moved
            || pad.any
            || (p.touch_any && !p.mobile);
        ui.touch = p.dev == Dev::Touch;
        let ppp =
            self.gfx.as_ref().map(|g| pav_front::pixels_per_point(g.size().0 as f32, g.size().1 as f32)).unwrap_or(1.0).max(0.1);
        ui.pointer = Some(egui::pos2(p.cursor.x / ppp, p.cursor.y / ppp));
        ui.pointer_moved = p.mouse_delta.length() > 0.5;
        ui.click = p.mouse_taps.contains(&0);
        ui.back_click = p.mouse_taps.contains(&1);
        ui.zoom = p.wheel + (pad.triggers[1] - pad.triggers[0]);
        let forced = p.fe.settings().controls.prompts;
        ui.device = match (forced, p.dev) {
            (pav_front::settings::Prompts::PlayStation, _) => GlyphFamily::PlayStation,
            (pav_front::settings::Prompts::Xbox, _) => GlyphFamily::Xbox,
            (pav_front::settings::Prompts::Keyboard, _) => GlyphFamily::Keyboard,
            (_, Dev::Pad) => p.family,
            _ => GlyphFamily::Keyboard,
        };
        ui.audio_locked = p.audio_locked && self.audio.is_some();

        // ---- touch play: this frame's touches, against what the HUD showed last frame
        let touch_play = p.dev == Dev::Touch && p.fe.game_input() && session_input && p.touch.is_some();
        let mut touch_out = pav_front::touch::TouchOut::default();
        let (mut touch_stick, mut touch_look) = (Vec2::ZERO, Vec2::ZERO);
        if let Some(t) = p.touch.as_mut() {
            let (w, h) = self.gfx.as_ref().map(|g| g.size()).unwrap_or((1920, 1080));
            let scr = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w as f32 / ppp, h as f32 / ppp));
            let (_, curr, _, _) = self.host.as_ref().unwrap().frames();
            let ctx = match curr.play.as_deref() {
                Some(f) if touch_play => {
                    let targets = pav_front::hud::touch_targets(&self.egui_ctx);
                    pav_front::touch::TouchContext::from_ui(&f.ui, targets.choices, targets.dismiss)
                }
                // Menus: no controls; a flick is Back.
                _ => pav_front::touch::TouchContext { full: true, ..Default::default() },
            };
            t.set_context(scr, ctx);
            for (id, phase, at) in p.touch_events.drain(..) {
                t.event(id, phase, egui::pos2(at.x / ppp, at.y / ppp));
            }
            touch_out = t.take(dt);
            touch_stick = Vec2::new(touch_out.stick.x, touch_out.stick.y);
            touch_look = Vec2::new(touch_out.look.x, touch_out.look.y);
            if touch_play {
                if touch_out.pause {
                    ui.nav.push(Nav::Start);
                }
                for sw in &touch_out.swipes {
                    t.dismissed_at(sw.from);
                }
            } else if !touch_out.swipes.is_empty() && !p.fe.mode().is_attract() && p.dev == Dev::Touch {
                ui.nav.push(Nav::Back);
            }
        } else {
            p.touch_events.clear();
        }

        // ---- the front end decides
        let host = self.host.as_ref().unwrap();
        let (_, curr, _, _) = host.frames();
        // In a session the front end decides nothing (no pause, no title, no attract, no
        // quitting): the hub runs the round, and the player steers while it plays.
        let cmds = if in_session { Vec::new() } else { p.fe.update(p.wall_dt, &ui, curr.play.as_deref()) };
        let game_input = p.fe.game_input() && session_input;
        let name = snake(p.fe.mode());
        if name != p.published {
            publish_mode(&name, None);
            p.published = name;
            p.published_menu = None;
        }

        // ---- game input (only while playing)
        let mut frame = InputFrame::default();
        if game_input {
            let k = |c: KeyCode| p.keys.contains(&c) as i32 as f32;
            let kb = Vec2::new(k(KeyCode::KeyD) - k(KeyCode::KeyA), k(KeyCode::KeyW) - k(KeyCode::KeyS));
            let axis = if kb != Vec2::ZERO {
                kb.normalize()
            } else if touch_play && touch_stick != Vec2::ZERO {
                touch_stick
            } else {
                pad.left
            };
            frame.move_dir = match &p.last_hint {
                Some(h) => h.relative_move(axis),
                None => Vec2::new(axis.x, -axis.y),
            }
            .clamp_length_max(1.0);
            let s = &p.fe.settings().controls;
            let sens = s.sensitivity.clamp(0.2, 3.0);
            let inv = Vec2::new(if s.invert_x { -1.0 } else { 1.0 }, if s.invert_y { -1.0 } else { 1.0 });
            // Stick: up to 150 °/s; the sim ticks at 60 Hz.
            frame.look = pad.right * 150.0 / 60.0 * sens * inv;
            frame.triggers = pad.triggers;
            let mut held = 0u32;
            for a in &p.bindings.actions {
                let bit = 1u32 << a.bit.min(31);
                let down = a.keys.iter().filter_map(|n| key_from_name(n).or_else(|| extra_key(n))).any(|c| p.keys.contains(&c))
                    || a.pad.iter().any(|b| pad.held.contains(b))
                    || a.mouse.iter().filter_map(|n| mouse_name(n)).any(|m| p.mouse.contains(&m));
                if down {
                    held |= bit;
                }
            }
            // Touch play: its buttons, and the game's assist bit while the player plays by touch
            // (never set by a pad, keyboard or mouse).
            if touch_play {
                for a in &touch_out.held {
                    if let Some(bit) = p.bindings.bit(a) {
                        held |= 1 << bit.min(31);
                    }
                }
                if let Some(bit) = p.touch.as_ref().and_then(|t| t.config().assist_bit) {
                    held |= 1 << bit.min(31);
                }
            }
            let mut pressed = held & !p.prev_held;
            if touch_play {
                for a in &touch_out.pressed {
                    if let Some(bit) = p.bindings.bit(a) {
                        pressed |= 1 << bit.min(31);
                    }
                }
            }
            for a in &p.bindings.actions {
                let bit = 1u32 << a.bit.min(31);
                if a.keys.iter().filter_map(|n| key_from_name(n).or_else(|| extra_key(n))).any(|c| p.key_taps.contains(&c))
                    || a.mouse.iter().filter_map(|n| mouse_name(n)).any(|m| p.mouse_taps.contains(&m))
                {
                    pressed |= bit;
                }
            }
            p.prev_held = held;
            frame.held = held | pressed;
            frame.pressed = pressed;
            // Mouse look (pointer locked): 0.15 °/px, delivered once (an impulse, not a rate).
            let impulse = p.mouse_raw * 0.15 * sens * inv * Vec2::new(1.0, -1.0);
            if p.grabbed && impulse != Vec2::ZERO {
                *host.shared.look_impulse.lock().unwrap() += impulse;
            }
            // A drag on the touch screen looks the same way (an impulse too).
            if touch_play && touch_look != Vec2::ZERO {
                *host.shared.look_impulse.lock().unwrap() += touch_look * sens * inv;
            }
        } else {
            p.prev_held = 0;
        }
        p.mouse_raw = Vec2::ZERO;
        // Lock the pointer for mouse look while playing with keyboard and mouse (in the
        // browser only on a click: pointer lock needs a user gesture).
        let want = game_input && p.dev == Dev::Keyboard && !p.mobile;
        let may = !cfg!(target_arch = "wasm32") || !p.mouse_taps.is_empty() || !want;
        if want != p.grabbed && may {
            if let Some(g) = &self.gfx {
                let mode = if want { winit::window::CursorGrabMode::Locked } else { winit::window::CursorGrabMode::None };
                let ok = g.window.set_cursor_grab(mode).is_ok()
                    || (want && g.window.set_cursor_grab(winit::window::CursorGrabMode::Confined).is_ok());
                g.window.set_cursor_visible(!want);
                p.grabbed = want && ok;
            }
        }
        {
            let mut i = host.shared.input.lock().unwrap();
            let pressed = i.pressed | frame.pressed;
            *i = frame;
            i.pressed = pressed;
        }
        p.key_taps.clear();
        p.mouse_taps.clear();
        p.wheel = 0.0;
        p.mouse_delta = Vec2::ZERO;
        p.touch_any = false;
        p.touch_tapped = false;
        p.pad_prev = pad.held;

        // ---- commands
        for c in cmds {
            self.play_command(c);
        }

        // ---- the simulation, the picture
        let host = self.host.as_ref().unwrap();
        host.pump();
        let (prev, curr, curr_at, tick_wall) = host.frames();
        let alpha = ((now - curr_at).as_secs_f32() / tick_wall.max(1e-4)).clamp(0.0, 1.0);
        let p = self.play.as_mut().unwrap();
        // ---- rumble: while playing (not in menus or attract), when Vibration is on
        let cues: Vec<_> = std::mem::take(&mut *host.shared.rumble.lock().unwrap());
        if game_input && p.fe.settings().controls.vibration {
            p.rumble.play(self.input.gilrs.as_mut(), &cues);
        } else {
            p.rumble.stop();
        }
        if let Some(h) = curr.play.as_ref().and_then(|f| f.camera) {
            p.last_hint = Some(h);
            self.rig.snap(h.target);
        } else {
            self.rig.update(curr.focus, dt);
        }
        if let Some(g) = &curr.play {
            if let Some(req) = &g.ui.request {
                if *req == pav_core::play::UiRequest::Save && !in_session {
                    if let Some(prog) = host.query(|sim| sim.play().and_then(|g| g.progress())).flatten() {
                        p.save_progress(&prog);
                    }
                }
            }
        }
        let (w, h) = self.gfx.as_ref().unwrap().size();
        let aspect = w as f32 / h.max(1) as f32;
        let mut view = self.view.clone();
        let display = &p.fe.settings().display;
        // The chosen look (Painted Seas, Memory Mist, Storm) over the game's own picture.
        if let Some(l) = display.style.look_name().and_then(pav_view::look::look_preset) {
            pav_view::look::Look::from_preset(l).apply(&mut view);
        }
        // The quality preset: the view lowers effects, shadows, ocean, plants and terrain
        // detail (`pav_view::quality`); the scaler sets the resolution (Low 0.5 MP, Medium 1 MP).
        let (quality, preset) = match display.quality {
            _ if software => (crate::quality::Quality::Low, pav_view::quality::QualityChoice::Low),
            pav_front::settings::Quality::Low => (crate::quality::Quality::Low, pav_view::quality::QualityChoice::Low),
            pav_front::settings::Quality::Medium => (crate::quality::Quality::Medium, pav_view::quality::QualityChoice::Medium),
            pav_front::settings::Quality::High => (crate::quality::Quality::High, pav_view::quality::QualityChoice::High),
        };
        view.quality = preset;
        self.builder.now = self.started.elapsed().as_secs_f64();
        let events: Vec<_> = std::mem::take(&mut *host.shared.events.lock().unwrap());
        self.builder.add_events(&events);
        let focus = prev.focus.lerp(curr.focus, alpha);
        let scene = self.builder.build(&prev, &curr, alpha, &self.rig, aspect, &view, focus);

        // ---- sound
        // In 52in1 the player's own volumes multiply the game's: music the music, effects every
        // other sound (Catalogue v1, "Sound and vibration"). Their master volume is the hub's.
        if crate::hub::settings_changed() {
            self.hub_settings = crate::hub::settings();
        }
        let (hub_music, hub_effects) = hub_volumes(self.hub_settings.as_ref());
        if let Some(a) = &self.audio {
            if !p.banks_loaded {
                p.banks_loaded = true;
                load_banks(a, &p.info);
            }
            let s = p.fe.settings().audio.clone();
            // A session's round has ended: its sound stops.
            a.set_bus(pav_audio::Bus::Master, if silent { 0.0 } else { s.master });
            a.set_bus(pav_audio::Bus::Music, s.music * hub_music);
            a.set_bus(pav_audio::Bus::Sfx, s.sfx * hub_effects);
            a.set_bus(pav_audio::Bus::Ambience, s.ambience * hub_effects);
            a.set_bus(pav_audio::Bus::Voice, s.voice * hub_effects);
            a.set_bus(pav_audio::Bus::Ui, s.ui * hub_effects);
            let target = p.last_hint.map(|h| h.target).unwrap_or(curr.focus);
            let right = p.last_hint.map(|h| {
                let f = h.forward_xz();
                Vec3::new(-f.y, 0.0, f.x)
            });
            let l = pav_audio::Listener { pos: target, right: right.unwrap_or(Vec3::X) };
            if let Some(g) = &curr.play {
                a.apply(&g.audio, &l);
            }
            for e in &events {
                match e {
                    pav_core::frame::SimEvent::Cue { cue, .. } if cue.starts_with("voice_") => {
                        a.voice_blip(&cue["voice_".len()..])
                    }
                    _ => a.play_event(e, &l, 1.0),
                }
            }
        }

        // ---- UI
        let gfx = self.gfx.as_mut().unwrap();
        let state = self.egui_state.as_mut().unwrap();
        let native = gfx.window.scale_factor() as f32;
        self.egui_ctx.set_zoom_factor(ppp / native.max(0.1));
        let raw = state.take(&gfx.window);
        let p = self.play.as_mut().unwrap();
        let proj = pav_front::Projector {
            view_proj: scene.camera.proj * scene.camera.view,
            size: egui::vec2(w as f32 / ppp, h as f32 / ppp),
        };
        let settings = p.fe.settings().clone();
        let touch_insets = if touch_play { p.touch.as_ref().and_then(|t| t.insets()) } else { None };
        p.touch_shown = touch_insets.is_some();
        let env = pav_front::hud::HudEnv {
            theme: &p.theme,
            bindings: &p.bindings,
            family: ui.device,
            settings: &settings,
            proj,
            time: self.started.elapsed().as_secs_f32(),
            touch: touch_insets,
        };
        // What the player flicked away stays away while it shows.
        let flicked;
        let play_frame: Option<&PlayFrame> = match (curr.play.as_deref(), p.touch.as_ref()) {
            (Some(f), Some(t)) if touch_play && !t.dismissed().is_empty() => {
                flicked = PlayFrame { ui: pav_front::hud::without_dismissed(&f.ui, t.dismissed()), ..f.clone() };
                Some(&flicked)
            }
            (f, _) => f,
        };
        let touch_draw = if touch_play { p.touch.as_ref() } else { None };
        let clock = self.started.elapsed().as_secs_f32();
        let fe = &mut p.fe;
        let theme = p.theme.clone();
        if !p.theme_installed {
            p.theme_installed = true;
            crate::lang::give_kit_fonts();
            pav_front::theme::install(&self.egui_ctx, &theme);
        }
        let out = self.egui_ctx.run_ui(raw, |ui| {
            fe.draw(ui.ctx(), play_frame, &env);
            if let Some(t) = touch_draw {
                t.draw(&pav_front::hud::painter(ui.ctx()), &theme, clock);
            }
            if let Some(n) = countdown {
                session_countdown(ui.ctx(), n, &theme);
            }
        });
        state.platform_output(&gfx.window, out.platform_output);
        let ppp_out = out.pixels_per_point;
        // The ☰ button where it was just drawn, in CSS px (points × pixels per point ÷ the
        // window's scale factor), for the page and the browser checks.
        let css = ppp_out / gfx.window.scale_factor() as f32;
        let menu = fe.menu_button().map(|c| ((c.x * css).round() as i32, (c.y * css).round() as i32));
        if menu.is_some() && menu != p.published_menu {
            publish_mode(&p.published, menu.map(|(x, y)| (x as f32, y as f32)));
            p.published_menu = menu;
        }
        // Touch play for the page: "on pauseX,pauseY stickX,stickY" (CSS px; hundredths), or "off".
        let touch_state = match (p.touch_shown, p.touch.as_ref().and_then(|t| t.layout())) {
            (true, Some(l)) => {
                let pause =
                    l.controls.iter().find(|(_, c, _)| *c == pav_front::touch::Control::Pause).map(|(r, _, _)| r.center());
                let (px, py) = pause.map(|c| ((c.x * css).round() as i32, (c.y * css).round() as i32)).unwrap_or((0, 0));
                format!("on {px},{py} {:.0},{:.0}", touch_stick.x * 100.0, touch_stick.y * 100.0)
            }
            _ => "off".to_string(),
        };
        if touch_state != p.published_touch {
            publish_touch(&touch_state);
            p.published_touch = touch_state;
        }
        let prims = self.egui_ctx.tessellate(out.shapes, ppp_out);
        let mut textures = out.textures_delta;
        let (mut render_scale, mut lights) =
            self.scaler.update(quality, self.touch_screen, p.wall_dt * 1000.0, gfx.size(), gfx.window.scale_factor() as f32);
        if software {
            let pixels = (gfx.size().0 as f32 * gfx.size().1 as f32).max(1.0);
            render_scale = render_scale.min((0.12e6 / pixels).sqrt()).max(0.2);
            lights = 0;
        }
        gfx.renderer.render_scale = render_scale;
        gfx.renderer.max_shadow_lights = lights;
        gfx.draw(&scene, Some((&prims, &mut textures, ppp_out)));
        if self.boot_done_at.is_none() {
            self.boot_done_at = Some(Instant::now());
            log::info!("boot complete in {:.0} ms", crate::boot::diag().start.elapsed().as_secs_f64() * 1000.0);
        }
    }

    fn play_command(&mut self, c: Command) {
        match c {
            Command::LoadScene { scene, seed, autopilot } => self.play_load(&scene, seed, autopilot),
            Command::SetPaused(on) => {
                if let Some(h) = &self.host {
                    h.set_control(|c| c.paused = on);
                }
            }
            Command::RestartCheckpoint => {
                if let Some(h) = &self.host {
                    h.exec(|sim| {
                        sim.checkpoint_load();
                    });
                    h.set_control(|c| c.paused = false);
                }
            }
            Command::Quit => self.quit = true,
            Command::SaveSettings => {
                if let Some(p) = self.play.as_mut() {
                    p.save_settings();
                }
            }
            Command::SettingsChanged => {
                // Volumes, quality and look apply each frame from the front end's settings;
                // the game's own options (difficulty, assists, colour-blind palette) now.
                if let (Some(h), Some(p)) = (&self.host, self.play.as_ref()) {
                    let payload = serde_json::json!({ "settings": p.fe.settings() });
                    h.exec(move |sim| {
                        if let Some(g) = sim.state.play.as_mut() {
                            g.restore(&payload);
                        }
                    });
                }
            }
            Command::Sound(name) => {
                if let Some(a) = &self.audio {
                    a.ui(&name);
                }
            }
            Command::UnlockAudio => {
                #[cfg(target_arch = "wasm32")]
                self.resume_audio();
                if let Some(p) = self.play.as_mut() {
                    p.audio_locked = false;
                }
            }
            Command::ToggleSound(on) => {
                if let Some(p) = self.play.as_mut() {
                    p.fe.settings_mut().audio.master = if on { 0.8 } else { 0.0 };
                    p.save_settings();
                }
            }
            Command::StartGame => {
                // The next scene the front end loads is a Continue: the game says where to.
                if let Some(p) = self.play.as_mut() {
                    p.continue_next = true;
                }
            }
            Command::NewGame => {
                use pav_core::persist::Store;
                if let Some(p) = self.play.as_mut() {
                    p.progress = None;
                    p.store.remove(&format!("{}_progress", p.save_key));
                    p.fe.set_has_progress(false);
                }
            }
        }
    }
}

/// A session's countdown to play (3, 2, 1), big in the middle of the screen: numbers only.
fn session_countdown(ctx: &egui::Context, n: i64, theme: &Theme) {
    let scr = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("session")));
    let text = pav_core::lines::format_int(&pav_core::lines::language(), n);
    let font = egui::FontId::proportional((scr.height() * 0.16).clamp(48.0, 180.0));
    let at = scr.center();
    p.text(at + egui::vec2(3.0, 3.0), egui::Align2::CENTER_CENTER, &text, font.clone(), egui::Color32::from_black_alpha(170));
    p.text(at, egui::Align2::CENTER_CENTER, &text, font, theme.gold);
}

/// Keys the engine's name table lacks.
fn extra_key(n: &str) -> Option<KeyCode> {
    Some(match n {
        "Escape" => KeyCode::Escape,
        "Backspace" => KeyCode::Backspace,
        _ => return None,
    })
}

fn load_banks(a: &pav_audio::AudioOut, info: &FrontEndInfo) {
    for (name, text) in &info.banks {
        if text.is_empty() {
            continue;
        }
        let r = match name.as_str() {
            "sounds" => a.load_bank(text),
            "ambience" => a.load_ambience(text),
            "music" => a.load_music(text, &info.songs),
            _ => Ok(()),
        };
        if let Err(e) = r {
            log::warn!("audio bank '{name}': {e:#}");
        }
    }
}

#[cfg(test)]
mod hub_buttons_tests {
    use super::*;

    #[test]
    fn the_hubs_buttons_mean_nothing_to_the_game() {
        // The PS button is the system's and 52in1's.
        assert_eq!(gilrs_button(PadButton::Touchpad), None);
        assert!(ALL_PAD.iter().filter_map(|b| gilrs_button(*b)).all(|g| g != gilrs::Button::Mode));
        // Create + Options together: neither the map nor pause.
        let mut held: BTreeSet<PadButton> = [PadButton::Select, PadButton::Start, PadButton::South].into_iter().collect();
        drop_hub_chord(&mut held);
        assert_eq!(held.into_iter().collect::<Vec<_>>(), vec![PadButton::South]);
        // Either alone still works.
        let mut alone: BTreeSet<PadButton> = [PadButton::Start].into_iter().collect();
        drop_hub_chord(&mut alone);
        assert!(alone.contains(&PadButton::Start));
    }

    #[test]
    fn the_hubs_volumes_scale_the_games() {
        assert_eq!(hub_volumes(None), (1.0, 1.0));
        let h: crate::hub::Settings = serde_json::from_str(r#"{"music":0.5,"effects":0.25,"vibration":1.0}"#).unwrap();
        assert_eq!(hub_volumes(Some(&h)), (0.5, 0.25));
    }
}
