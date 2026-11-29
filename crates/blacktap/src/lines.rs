//! Black Tap's line book (AI Hub Languages v1): `games/blacktap/lines.toml` plus lines made
//! from the other data files, so a name or a line written in data is translatable without being
//! written twice. The UI kit adds its own `front.` lines (`pav_front::lines::add_to`).
//!
//! Ids made from data (the data's own keys, so they stay put when the text changes):
//! - `speaker.<key>`: a speaker's name (dialog.toml), also in the book's `names`;
//! - `dialog.<key>`: a dialog line, noted with who says it;
//! - `bark.<key>.<n>`: a bark's n-th line (from 1);
//! - `round.<id>.title`, `round.<id>.step.<step>`, `round.<id>.optional.<id>`: missions;
//!   `round.<id>.banner.<slug>`, `round.<id>.toast.<slug>`: their banners and toasts;
//! - `game.title`, `game.tagline`, `game.chapter.<n>`: the title screen and the chapters;
//! - `demo.<n>.name`, `demo.<n>.caption`: attract mode's segments;
//! - `credits.<n>.heading`, `credits.<n>.body`: the credits;
//! - `place.<slug>`: places on the map (the shapes and map labels of tab1.toml and
//!   drydock.toml), also in `names`;
//! - `ship.<class>`: ship classes;
//! - `binding.<name>`: an action's label on the button layout page (bindings.toml).
//! - `touch.<word>`: a touch button's word on phones (bindings.toml `[touch]`).
//! - `drydock.station.<key>.name`, `.learn`, `.pad.<effect>`: the Drydock's stations.
//!
//! In code, data text is shown through [`data_line`]: the translation when there is one, else
//! the text as written. Words the game state keeps to show later (toasts, banners) are a
//! [`Said`]: line ids and blanks, made into words where they are shown, so the state is the
//! same in every language.

use pav_core::lines::{Arg, Book};
use serde::{Deserialize, Serialize};
use toml::Value;

/// The ids `book` makes from data, as patterns (`{}` is a key or a name from the data, or a
/// number from 1): every `data_line` id has one of these shapes.
pub const DATA_LINES: [&str; 22] = [
    "speaker.{}",
    "dialog.{}",
    "bark.{}.{}",
    "round.{}.title",
    "round.{}.step.{}",
    "round.{}.optional.{}",
    "round.{}.banner.{}",
    "round.{}.toast.{}",
    "game.title",
    "game.tagline",
    "game.chapter.{}",
    "demo.{}.name",
    "demo.{}.caption",
    "credits.{}.heading",
    "credits.{}.body",
    "place.{}",
    "ship.{}",
    "drydock.station.{}.name",
    "drydock.station.{}.learn",
    "drydock.station.{}.pad.{}",
    "binding.{}",
    "touch.{}",
];

/// The game's book: the hand-written lines first, then those made from data (the file wins
/// where an id is in both, `Book::add`).
pub fn book() -> Book {
    let text = crate::data("lines.toml").unwrap_or_default();
    let mut b: Book = toml::from_str(&text).unwrap_or_else(|e| {
        log::error!("games/blacktap/lines.toml: {e}");
        Book { language: "en".into(), ..Default::default() }
    });
    b.version = 1;
    add_data_lines(&mut b);
    b
}

/// A line made from data, in the language in use: the translation of `id`, else `original`.
pub fn data_line(id: &str, original: &str) -> String {
    pav_core::lines::or_original(id, original)
}

/// Words the game state keeps to show later (a toast, a banner): a line's id and its blanks,
/// never the words, so the state is the same in every language. [`Said::text`] makes the words
/// where they are shown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Said {
    /// A line of `lines.toml` with its blanks (`said!`).
    Line(String, Vec<(String, Blank)>),
    /// A line made from data: its id and the text as written ([`data_line`]).
    Data(String, String),
    /// A name shown as it is ("TS Restraint"), or nothing.
    Name(String),
}

/// A blank's value in a [`Said`] line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Blank {
    Int(i64),
    Said(Said),
}

impl Default for Said {
    fn default() -> Self {
        Said::Name(String::new())
    }
}

macro_rules! blank_from_int {
    ($($t:ty),*) => {$(impl From<$t> for Blank { fn from(v: $t) -> Self { Blank::Int(v as i64) } })*};
}
blank_from_int!(i32, i64, u8, u32, u64, usize);

impl From<Said> for Blank {
    fn from(v: Said) -> Self {
        Blank::Said(v)
    }
}

/// A [`Said`] line: `said!("toast.tagged", ship = Said::name(name))`.
#[macro_export]
macro_rules! said {
    ($id:expr) => {
        $crate::lines::Said::Line($id.to_string(), Vec::new())
    };
    ($id:expr, $($name:ident = $val:expr),+ $(,)?) => {
        $crate::lines::Said::Line($id.to_string(), vec![$((stringify!($name).to_string(), $crate::lines::Blank::from($val))),+])
    };
}

impl Said {
    /// A line made from data: its id and the text as written.
    pub fn data(id: impl Into<String>, original: impl Into<String>) -> Self {
        Said::Data(id.into(), original.into())
    }

    /// A name shown as it is.
    pub fn name(name: impl Into<String>) -> Self {
        Said::Name(name.into())
    }

    /// The words in the language in use, ready to draw.
    pub fn text(&self) -> String {
        pav_core::lines::display(self.logical())
    }

    /// The words in reading order (a blank in another line).
    pub fn logical(&self) -> String {
        match self {
            Said::Line(id, blanks) => {
                let args: Vec<(&str, Arg)> = blanks
                    .iter()
                    .map(|(k, b)| {
                        let v = match b {
                            Blank::Int(n) => Arg::Int(*n),
                            Blank::Said(s) => Arg::Text(s.logical()),
                        };
                        (k.as_str(), v)
                    })
                    .collect();
                pav_core::lines::logical(id, &args)
            }
            Said::Data(id, original) => pav_core::lines::or_original_logical(id, original),
            Said::Name(n) => n.clone(),
        }
    }
}

/// A speaker's name from dialog.toml, in the language in use (empty when unknown).
pub fn speaker_name(bank: &pav_kit::dialog::DialogBank, key: &str) -> String {
    bank.speaker.get(key).map(|s| data_line(&format!("speaker.{}", slug(key)), &s.name)).unwrap_or_default()
}

/// A dialog subtitle's words in the language in use (from its place in the bank).
pub fn dialog_text(source: &pav_kit::dialog::Source, text: &str) -> String {
    use pav_kit::dialog::Source;
    match source {
        Source::Line(id) => data_line(&format!("dialog.{}", slug(id)), text),
        Source::Bark(id, i) => data_line(&format!("bark.{}.{}", slug(id), i + 1), text),
        Source::Text => text.to_string(),
    }
}

/// A Round's title (a [`Said`]), its objective's id and an optional objective's id: the lines
/// `book` makes from `missions/r*.toml`.
pub fn round_title(def: &pav_kit::mission::MissionDef) -> Said {
    Said::data(format!("round.{}.title", slug(&def.id)), def.title.clone())
}

pub fn round_step(def: &pav_kit::mission::MissionDef, step: &pav_kit::mission::Step) -> String {
    data_line(&format!("round.{}.step.{}", slug(&def.id), slug(&step.id)), &step.objective)
}

pub fn round_optional(def: &pav_kit::mission::MissionDef, opt: &pav_kit::mission::Optional) -> Said {
    Said::data(format!("round.{}.optional.{}", slug(&def.id), slug(&opt.id)), opt.text.clone())
}

/// An id piece from a data key or a name: lowercase letters, digits and underscores.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}

fn file(path: &str) -> Option<Value> {
    let text = crate::data(path)?;
    toml::from_str(&text).map_err(|e| log::error!("games/blacktap/{path}: {e}")).ok()
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn add_name(b: &mut Book, name: &str) {
    if !b.names.iter().any(|n| n == name) {
        b.names.push(name.to_string());
    }
}

/// Every `{ banner = "..." }` and `{ toast = "..." }` action in a mission file: (kind, text).
fn mission_acts(v: &Value, out: &mut Vec<(&'static str, String)>) {
    match v {
        Value::Table(t) => {
            for kind in ["banner", "toast"] {
                if let Some(text) = t.get(kind).and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                    out.push((kind, text.to_string()));
                }
            }
            for x in t.values() {
                mission_acts(x, out);
            }
        }
        Value::Array(a) => {
            for x in a {
                mission_acts(x, out);
            }
        }
        _ => {}
    }
}

fn add_data_lines(b: &mut Book) {
    // Dialog: speakers' names and their lines.
    if let Some(d) = file("dialog.toml") {
        let mut speakers = std::collections::BTreeMap::new();
        if let Some(t) = d.get("speaker").and_then(Value::as_table) {
            for (key, s) in t {
                if let Some(name) = str_of(s, "name") {
                    b.add(format!("speaker.{}", slug(key)), name, Some("A speaker's name, over their subtitles."));
                    add_name(b, name);
                    speakers.insert(key.clone(), name.to_string());
                }
            }
        }
        if let Some(t) = d.get("line").and_then(Value::as_table) {
            for (key, l) in t {
                if let Some(text) = str_of(l, "text") {
                    let who = str_of(l, "speaker").and_then(|s| speakers.get(s)).cloned();
                    let note = match who {
                        Some(w) => format!("Said by {w}, a subtitle during play."),
                        None => "A subtitle during play.".to_string(),
                    };
                    b.add(format!("dialog.{}", slug(key)), text, Some(&note));
                }
            }
        }
        if let Some(t) = d.get("bark").and_then(Value::as_table) {
            for (key, bark) in t {
                let who = str_of(bark, "speaker").and_then(|s| speakers.get(s)).cloned();
                let note = match who {
                    Some(w) => format!("Called out by {w}: a short bark during play (one of several picked at random)."),
                    None => "A short bark during play (one of several picked at random).".to_string(),
                };
                for (n, line) in bark.get("lines").and_then(Value::as_array).into_iter().flatten().enumerate() {
                    if let Some(text) = line.as_str() {
                        b.add(format!("bark.{}.{}", slug(key), n + 1), text, Some(&note));
                    }
                }
            }
        }
    }
    // Missions: each Round's title, its objectives and its optional goals.
    for path in crate::data_files().filter(|p| p.starts_with("missions/") && p.ends_with(".toml")) {
        let Some(m) = file(path) else { continue };
        let Some(id) = str_of(&m, "id").map(slug) else { continue };
        if let Some(title) = str_of(&m, "title") {
            b.add(
                format!("round.{id}.title"),
                title,
                Some("A Round's (a mission's) title: \"First Round — Fair Winds\". Keep the \" — \": the Round's banner shows the part before it in capitals over the rest."),
            );
        }
        // Banners and toasts the Round's actions show (`{ banner = "..." }`, `{ toast = "..." }`).
        let mut acts = Vec::new();
        mission_acts(&m, &mut acts);
        for (kind, text) in acts {
            let note =
                if kind == "banner" { "A big banner across the screen (in capitals)." } else { "A short message (a toast)." };
            b.add(format!("round.{id}.{kind}.{}", slug(&text)), text, Some(note));
        }
        for step in m.get("step").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(sid), Some(obj)) = (str_of(step, "id"), str_of(step, "objective")) {
                b.add(format!("round.{id}.step.{}", slug(sid)), obj, Some("An objective in the HUD's objective panel."));
            }
        }
        for opt in m.get("optional").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(oid), Some(text)) = (str_of(opt, "id"), str_of(opt, "text")) {
                b.add(
                    format!("round.{id}.optional.{}", slug(oid)),
                    text,
                    Some("An optional objective (a challenge) in the HUD."),
                );
            }
        }
    }
    // The title screen and the chapters.
    if let Some(g) = file("game.toml") {
        if let Some(t) = str_of(&g, "title") {
            b.add("game.title", t, Some("The game's name on the title screen (a parody name: keep it)."));
            add_name(b, t);
        }
        if let Some(t) = str_of(&g, "tagline") {
            b.add("game.tagline", t, Some("The game's subtitle, the ship's name (keep it)."));
            add_name(b, t);
        }
        for (n, c) in g.get("chapter").and_then(Value::as_array).into_iter().flatten().enumerate() {
            if let Some(label) = str_of(c, "label") {
                b.add(format!("game.chapter.{}", n + 1), label, Some("A chapter (a Round) in the Chapters menu."));
            }
        }
    }
    // Attract mode's segments.
    if let Some(d) = file("demo.toml") {
        for (n, s) in d.get("segment").and_then(Value::as_array).into_iter().flatten().enumerate() {
            if let Some(name) = str_of(s, "name") {
                b.add(format!("demo.{}.name", n + 1), name, Some("An attract-mode segment's name."));
            }
            if let Some(cap) = str_of(s, "caption") {
                b.add(format!("demo.{}.caption", n + 1), cap, Some("The caption under attract mode (DEMO PLAY)."));
            }
        }
    }
    // The credits: headings and lines.
    if let Some(c) = file("credits.toml") {
        for (n, block) in c.get("block").and_then(Value::as_array).into_iter().flatten().enumerate() {
            if let Some(h) = str_of(block, "heading") {
                b.add(format!("credits.{}.heading", n + 1), h, Some("A heading in the credits."));
            }
            if let Some(body) = str_of(block, "body") {
                b.add(
                    format!("credits.{}.body", n + 1),
                    body,
                    Some("A block of the credits. Keep names, dates, codes, links and product names as written."),
                );
            }
        }
    }
    // The button layout page: each action's label (pav_front's `Action::label_id`).
    if let Some(bf) = file("bindings.toml") {
        for a in bf.get("action").and_then(Value::as_array).into_iter().flatten() {
            if let (Some(name), Some(label)) = (str_of(a, "name"), str_of(a, "label")) {
                let id: String =
                    name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
                b.add(
                    format!("binding.{id}"),
                    label,
                    Some("What a button does, on the button layout page (· separates its uses in different places)."),
                );
            }
        }
    }
    // Touch play's buttons on phones (pav_front's `touch::ButtonDef::label_id`).
    if let Some(bf) = file("bindings.toml") {
        let sets = bf.get("touch").and_then(|t| t.get("set")).and_then(Value::as_array).into_iter().flatten();
        for set in sets {
            for key in ["button", "minor"] {
                for btn in set.get(key).and_then(Value::as_array).into_iter().flatten() {
                    if let Some(label) = str_of(btn, "label") {
                        let id: String =
                            label.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
                        b.add(
                            format!("touch.{id}"),
                            label,
                            Some("A touch button's word on a phone: one short word, inside a round button."),
                        );
                        b.max.entry(format!("touch.{id}")).or_insert(9);
                    }
                }
            }
        }
    }
    // Places on the maps, and ship classes.
    for path in ["tab1.toml", "drydock.toml"] {
        let Some(t) = file(path) else { continue };
        for s in t.get("shape").and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = str_of(s, "name") {
                b.add(format!("place.{}", slug(name)), name, Some("A place's name on the map."));
                add_name(b, name);
            }
        }
        for l in t.get("map_label").and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = str_of(l, "text") {
                b.add(format!("place.{}", slug(name)), name, Some("A place's name on the map."));
                add_name(b, name);
            }
        }
        // The Drydock's stations: the guide's title and lesson, and each pad's label.
        for st in t.get("station").and_then(Value::as_array).into_iter().flatten() {
            let Some(key) = str_of(st, "key").map(slug) else { continue };
            if let Some(name) = str_of(st, "name") {
                b.add(
                    format!("drydock.station.{key}.name"),
                    name,
                    Some("A station in the Drydock (the training level): its guide's title (in capitals) and its marker at sea."),
                );
            }
            if let Some(learn) = str_of(st, "learn") {
                b.add(
                    format!("drydock.station.{key}.learn"),
                    learn,
                    Some("A Drydock station's lesson, under its name in the guide."),
                );
            }
            for pad in st.get("pads").and_then(Value::as_array).into_iter().flatten() {
                if let (Some(effect), Some(label)) = (str_of(pad, "effect"), str_of(pad, "label")) {
                    b.add(
                        format!("drydock.station.{key}.pad.{}", slug(effect)),
                        label,
                        Some("A pad in a Drydock station (the player steps on it): in the guide's list and its prompt. Short."),
                    );
                }
            }
        }
    }
    if let Some(s) = file("ships.toml")
        && let Some(classes) = s.get("class").and_then(Value::as_table)
    {
        for (key, c) in classes {
            if let Some(name) = str_of(c, "name") {
                b.add(format!("ship.{}", slug(key)), name, Some("A class of ship, on its health bar and the map."));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_has_the_data_lines_and_every_id_is_valid() {
        let b = book();
        for id in [
            "speaker.bung",
            "dialog.r1_intro",
            "bark.guard_alert.1",
            "round.r1.title",
            "round.r1.step.sails",
            "round.r3.banner.the_guns_fall_silent",
            "place.dryport",
            "drydock.station.pier.name",
            "drydock.station.pier.pad.ship_board",
            "game.title",
            "place.isla_templanza",
            "ship.brig",
        ] {
            assert!(b.lines.contains_key(id), "missing {id}");
        }
        for id in b.lines.keys() {
            assert!(pav_core::lines::valid_id(id), "bad id {id}");
        }
        assert!(b.names.iter().any(|n| n == "Old Bung"));
        assert!(!b.brief.is_empty());
    }
}
