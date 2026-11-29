//! The line book and the code agree: every line the source asks for is in the book, with its
//! blanks; every data line's id is one `lines::book` makes; and the game state is the same in
//! every language (the words are made only where they are shown).

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use blacktap::game::BlackTap;
use blacktap::lines::{DATA_LINES, book};
use pav_core::lines::{Line, valid_id};

fn sources() -> Vec<(PathBuf, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out: Vec<(PathBuf, String)> = std::fs::read_dir(&dir)
        .expect("crates/blacktap/src")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .map(|p| {
            // Comments out: their examples aren't calls.
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            let code: Vec<&str> = text.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect();
            (p, code.join("\n"))
        })
        .collect();
    out.sort();
    out
}

/// The hand-written lines (`games/blacktap/lines.toml`).
fn hand_written() -> pav_core::lines::Book {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/blacktap/lines.toml");
    toml::from_str(&std::fs::read_to_string(path).expect("lines.toml")).expect("lines.toml parses")
}

/// A string literal at the start of `s` (after blanks): its text, and the rest.
fn literal(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                if let Some((_, n)) = chars.next() {
                    out.push(n);
                }
            }
            '"' => return Some((out, &s[i + 1..])),
            c => out.push(c),
        }
    }
    None
}

/// The call's text from just after `(` to its closing `)` (strings skipped).
fn call_args(s: &str) -> &str {
    let mut depth = 1;
    let mut in_str = false;
    let mut esc = false;
    for (i, c) in s.char_indices() {
        if in_str {
            match (esc, c) {
                (true, _) => esc = false,
                (false, '\\') => esc = true,
                (false, '"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return &s[..i];
                }
            }
            _ => {}
        }
    }
    s
}

/// The `name = value` blanks given at the call's top level.
fn blanks_given(args: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut depth = 0;
    let mut in_str = false;
    let mut esc = false;
    let b = args.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if in_str {
            match (esc, c) {
                (true, _) => esc = false,
                (false, b'\\') => esc = true,
                (false, b'"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                let rest = args[i + 1..].trim_start();
                let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                let after = rest[name.len()..].trim_start();
                if !name.is_empty() && after.starts_with('=') && !after.starts_with("==") {
                    out.insert(name);
                }
            }
            _ => {}
        }
    }
    out
}

/// The `{blanks}` a line's English uses (not `{key:action}`).
fn blanks_used(line: &Line) -> BTreeSet<String> {
    let texts: Vec<&String> = match line {
        Line::Text(t) => vec![t],
        Line::Plural(m) => m.values().collect(),
    };
    let mut out = BTreeSet::new();
    for t in texts {
        let mut rest = t.as_str();
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else { break };
            let tag = &rest[open + 1..open + close];
            if !tag.contains(':') {
                out.insert(tag.to_string());
            }
            rest = &rest[open + close + 1..];
        }
    }
    out
}

/// Every call of a macro or function (`name(` not inside a longer name): (file, the text after
/// the `(`).
fn calls<'a>(src: &'a [(PathBuf, String)], name: &str) -> Vec<(String, &'a str)> {
    let mut out = Vec::new();
    for (path, text) in src {
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let start = from + at;
            from = start + name.len();
            let before = text[..start].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            // A function's own definition isn't a call.
            if text[..start].trim_end().ends_with("fn") {
                continue;
            }
            out.push((file.clone(), &text[from..]));
        }
    }
    out
}

/// Whether `id` fits `template`, whose `{...}` pieces stand for an id piece.
fn fits(template: &str, id: &str) -> bool {
    match template.find('{') {
        None => template == id,
        Some(open) => {
            let Some(close) = template[open..].find('}') else { return false };
            let (head, rest) = (&template[..open], &template[open + close + 1..]);
            let Some(tail) = id.strip_prefix(head) else { return false };
            let piece = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(tail.len());
            (1..=piece).any(|n| fits(rest, &tail[n..]))
        }
    }
}

#[test]
fn every_line_the_code_asks_for_is_in_the_book() {
    let src = sources();
    let file = hand_written();
    let mut used = BTreeSet::new();
    let mut problems = Vec::new();
    for mac in ["t!(", "said!("] {
        for (f, rest) in calls(&src, mac) {
            let Some((id, _)) = literal(rest) else {
                problems.push(format!("{f}: {mac} without a literal id: {}", rest.lines().next().unwrap_or("")));
                continue;
            };
            if id.starts_with("front.") || !valid_id(&id) {
                problems.push(format!("{f}: bad id '{id}' (lowercase words joined by dots; front. is the UI kit's)"));
            }
            match file.lines.get(&id) {
                None => problems.push(format!("{f}: '{id}' is not in games/blacktap/lines.toml [lines]")),
                Some(line) => {
                    let given = blanks_given(call_args(rest));
                    let wanted = blanks_used(line);
                    if given != wanted {
                        problems.push(format!("{f}: '{id}' is given {given:?}, its line uses {wanted:?}"));
                    }
                }
            }
            used.insert(id);
        }
    }
    for id in file.lines.keys() {
        if !used.contains(id) {
            problems.push(format!("lines.toml: '{id}' is used nowhere in crates/blacktap/src"));
        }
    }
    for id in file.notes.keys().chain(file.max.keys()) {
        if !file.lines.contains_key(id) {
            problems.push(format!("lines.toml: [notes] or [max] names '{id}', which has no line"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(used.len() > 100, "only {} lines found: is the scan broken?", used.len());
}

/// A template with each `{...}` as `{}`.
fn shape(template: &str) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else { break };
        out.push_str(&rest[..open]);
        out.push_str("{}");
        rest = &rest[open + close + 1..];
    }
    out + rest
}

#[test]
fn every_data_line_is_one_the_book_makes() {
    let src = sources();
    let mut problems = Vec::new();
    let mut seen = 0;
    // The code's data lines have the shapes `book` makes.
    for name in ["data_line(", "Said::data("] {
        for (f, rest) in calls(&src, name) {
            let arg = rest.trim_start().trim_start_matches('&');
            let template = literal(arg).or_else(|| literal(arg.strip_prefix("format!(")?)).map(|(t, _)| t);
            let Some(template) = template else {
                problems.push(format!("{f}: {name} without a literal or format! id: {}", rest.lines().next().unwrap_or("")));
                continue;
            };
            seen += 1;
            if !DATA_LINES.contains(&shape(&template).as_str()) {
                problems.push(format!("{f}: '{template}' is none of the ids book() makes from data ({DATA_LINES:?})"));
            }
        }
    }
    // And `book` makes only those shapes (DATA_LINES is the whole list).
    let file = hand_written();
    for id in book().lines.keys().filter(|id| !file.lines.contains_key(*id)) {
        if !DATA_LINES.iter().any(|p| fits(p, id)) {
            problems.push(format!("book(): '{id}' fits none of DATA_LINES"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(seen >= 15, "only {seen} data lines found: is the scan broken?");
}

#[test]
fn the_state_is_the_same_in_every_language() {
    // Round 2 with the bot, its UI made every half second: English and the accented test
    // language play out the same.
    let run = |lang: &str| {
        let mut sim = common::sim("blacktap/round/2", 3);
        pav_core::lines::set_language(lang);
        let mut shown = Vec::new();
        for t in 0..900 {
            let i = sim.bot_input();
            sim.step(&i);
            if t % 30 == 0 {
                let g = sim.play().and_then(|g| g.get::<BlackTap>()).expect("the Black Tap game");
                let ui = blacktap::present::ui(g, &sim);
                if let Some(o) = &ui.objective {
                    shown.push(o.title.clone());
                    shown.push(o.text.clone());
                }
                shown.extend(ui.markers.iter().map(|m| m.label.clone()).filter(|l| !l.is_empty()));
                shown.extend(ui.subtitles.iter().map(|s| s.text.clone()));
                shown.extend(ui.prompts.iter().map(|p| p.label.clone()));
                shown.extend(ui.banner.iter().map(|b| b.sub.clone()));
            }
        }
        (sim.state_hash(), shown)
    };
    let (en, en_words) = run("en");
    let (xa, xa_words) = run("en-XA");
    pav_core::lines::set_language("en");
    assert_eq!(en, xa, "the state differs between English and en-XA");
    assert!(en_words.iter().any(|w| w == "Sink the gunboats"), "{en_words:?}");
    // Every word shown in en-XA came from the book (accented, in brackets), but proper names.
    let faked = |w: &str| w.contains('[') || w.contains(']');
    let plain: Vec<&String> = xa_words.iter().filter(|w| !faked(w) && *w != "TS Restraint").collect();
    assert!(plain.is_empty(), "shown in en-XA as written (not from the book): {plain:?}");
    assert!(xa_words.iter().any(|w| w.starts_with("[Gúñbóát")), "{xa_words:?}");
}
