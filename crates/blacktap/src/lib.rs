//! Assassin's Keg: Black Tap `[AssassinsKegBlackTap-W9]`, the game. Call [`register`] once at
//! startup (the app, the `pav` binary, tests); then `load scene=blacktap` works everywhere.

use std::borrow::Cow;

pub mod bot;
pub mod bot_land;
pub mod commands;
pub mod content;
pub mod drydock;
pub mod foot;
pub mod game;
pub mod island;
pub mod lines;
pub mod looks;
pub mod map;
pub mod paths;
pub mod present;
pub mod rounds;
pub mod sea;
pub mod session;
pub mod stealth;
pub mod traverse;
pub mod vfx;
pub mod world;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/blacktap_data.rs"));
}

/// A data file from `games/blacktap/` by relative path ("missions/r1.toml"): the file on
/// disk when running from the repository's root (edit, then `load`), else the copy built in.
pub fn data(path: &str) -> Option<Cow<'static, str>> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(text) = std::fs::read_to_string(format!("games/blacktap/{path}")) {
        return Some(text.into());
    }
    embedded::DATA.iter().find(|(k, _)| *k == path).map(|(_, v)| Cow::Borrowed(*v))
}

/// Every embedded data file's path.
pub fn data_files() -> impl Iterator<Item = &'static str> {
    embedded::DATA.iter().map(|(k, _)| *k)
}

#[derive(serde::Deserialize, Default)]
struct BindingsFile {
    #[serde(default)]
    action: Vec<ActionName>,
}

#[derive(serde::Deserialize)]
struct ActionName {
    name: String,
    bit: u32,
}

/// Registers the game with the engine and names its buttons for the tools (idempotent).
pub fn register() {
    pav_core::games::register(
        pav_core::games::entry::<game::BlackTap>(
            "Assassin's Keg: Black Tap — sail, swim, climb and strike across the Saltwind Isles.",
            game::build,
        )
        .with_front_end(front_end)
        .with_lines(lines::book)
        .with_session(session::info),
    );
    if let Some(text) = data("bindings.toml") {
        let file: BindingsFile = toml::from_str(&text).unwrap_or_default();
        let names: Vec<(&str, u32)> =
            file.action.iter().filter(|a| a.bit < 32).map(|a| (a.name.as_str(), 1u32 << a.bit)).collect();
        pav_core::input::buttons::register_names(&names);
    }
}

/// The front end's view of the game: title, scenes, chapters, the attract playlist, credits,
/// theme, bindings and the audio banks. Its words are in the language in use (`lines`).
pub fn front_end() -> pav_core::play::FrontEndInfo {
    use lines::data_line;
    let c = content::load().unwrap_or_default();
    let text = |p: &str| data(p).map(|t| t.into_owned()).unwrap_or_default();
    let mut songs: Vec<(String, String)> = data_files()
        .filter(|p| p.starts_with("shanties/") && p.ends_with(".abc"))
        .map(|p| (p.trim_start_matches("shanties/").trim_end_matches(".abc").to_string(), text(p)))
        .collect();
    songs.sort();
    let demo = c
        .demo
        .iter()
        .enumerate()
        .map(|(i, s)| pav_core::play::DemoSegment {
            name: data_line(&format!("demo.{}.name", i + 1), &s.name),
            caption: data_line(&format!("demo.{}.caption", i + 1), &s.caption),
            ..s.clone()
        })
        .collect();
    pav_core::play::FrontEndInfo {
        title: data_line("game.title", &c.info.title),
        tagline: data_line("game.tagline", &c.info.tagline),
        id: c.info.id.clone(),
        title_scene: c.info.title_scene.clone(),
        new_game_scene: c.info.new_game_scene.clone(),
        training_scene: c.info.training_scene.clone(),
        chapters: c
            .info
            .chapter
            .iter()
            .enumerate()
            .map(|(i, ch)| (data_line(&format!("game.chapter.{}", i + 1), &ch.label), ch.scene.clone()))
            .collect(),
        demo,
        credits: c
            .credits
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (
                    data_line(&format!("credits.{}.heading", i + 1), &b.heading),
                    data_line(&format!("credits.{}.body", i + 1), &b.body),
                )
            })
            .collect(),
        theme: text("ui/theme.toml"),
        bindings: text("bindings.toml"),
        banks: ["sounds", "music", "ambience", "fx"].iter().map(|n| (n.to_string(), text(&format!("{n}.toml")))).collect(),
        songs,
        save_key: c.info.save_key.clone(),
    }
}
