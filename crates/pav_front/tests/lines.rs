//! The kit's line book (`lines.toml`) and its code agree: every `front.` id the code shows is in
//! the book, every line of the book is shown somewhere, and the book is valid. Plus one check
//! that a right-to-left language mirrors the screens' hit boxes with what they cover.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use pav_core::lines::valid_id;
use pav_front::frontend::Mode;
use pav_front::{GlyphFamily, HudEnv, Settings, UiInput, raster};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every id in `t!("…"` and `t_rich!("…"` in the kit's source, with where it is.
fn ids_in_source() -> Vec<(String, String)> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).expect("read");
        for pat in ["t!(\"", "t_rich!(\""] {
            let mut rest = text.as_str();
            while let Some(i) = rest.find(pat) {
                let after = &rest[i + pat.len()..];
                let end = after.find('"').expect("closing quote");
                // The macro's own name: not the end of another (`format!(`, `t_rich!(`).
                let word = rest[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
                if !word {
                    out.push((after[..end].to_string(), f.display().to_string()));
                }
                rest = &after[end..];
            }
        }
    }
    out
}

#[test]
fn every_line_the_code_shows_is_in_the_book() {
    let book = pav_front::lines::kit_book();
    let used = ids_in_source();
    assert!(used.len() > 100, "found {} uses: the scan is broken", used.len());
    let missing: Vec<String> =
        used.iter().filter(|(id, _)| !book.lines.contains_key(id)).map(|(id, f)| format!("{id} ({f})")).collect();
    assert!(missing.is_empty(), "ids used in the code but not in lines.toml:\n{}", missing.join("\n"));
    let foreign: Vec<&String> = used.iter().map(|(id, _)| id).filter(|id| !id.starts_with("front.")).collect();
    assert!(foreign.is_empty(), "the kit's ids start with `front.`: {foreign:?}");
}

#[test]
fn every_line_in_the_book_is_used() {
    let book = pav_front::lines::kit_book();
    let used: BTreeSet<String> = ids_in_source().into_iter().map(|(id, _)| id).collect();
    let unused: Vec<&String> = book.lines.keys().filter(|id| !used.contains(*id)).collect();
    assert!(unused.is_empty(), "lines in lines.toml that no code shows: {unused:?}");
}

#[test]
fn the_book_is_valid() {
    let text = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lines.toml")).expect("lines.toml");
    let book: pav_core::lines::Book = toml::from_str(&text).expect("lines.toml parses");
    assert_eq!(book.language, "en");
    assert!(!book.lines.is_empty());
    for id in book.lines.keys().chain(book.notes.keys()).chain(book.max.keys()) {
        assert!(valid_id(id), "`{id}` is not a valid id (lowercase words joined by dots)");
        assert!(id.starts_with("front."), "`{id}` should start with `front.`");
    }
    for id in book.notes.keys().chain(book.max.keys()) {
        assert!(book.lines.contains_key(id), "[notes]/[max] `{id}` has no line");
    }
    for (id, line) in &book.lines {
        let pav_core::lines::Line::Text(text) = line else { continue };
        assert!(!text.trim().is_empty(), "`{id}` is empty");
        assert_eq!(text.matches('{').count(), text.matches('}').count(), "`{id}`: unbalanced braces");
        if let Some(max) = book.max.get(id) {
            let w = pav_core::lines::width(text) as u32;
            assert!(w <= *max, "`{id}` is {w} wide, over its max {max}");
        }
    }
}

/// In Arabic (the test language ar-XB) the menu sits on the right: a pointer there hovers its
/// items, as the screen shows them. (The only test here that sets the language.)
#[test]
fn right_to_left_hit_boxes_follow_the_mirrored_screen() {
    pav_core::lines::set_language("ar-XB");
    let theme = common::theme();
    let bindings = common::bindings();
    let settings = Settings::default();
    let mut fe = common::desktop(true);
    fe.show(Mode::Menu);
    let size = [960u32, 540];
    let ppp = size[1] as f32 / 1080.0;
    let pts = egui::vec2(size[0] as f32 / ppp, 1080.0);
    let _ = raster::render(
        size,
        ppp,
        |ctx| pav_front::theme::install(ctx, &theme),
        |ctx| {
            let env = HudEnv {
                theme: &theme,
                bindings: &bindings,
                family: GlyphFamily::PlayStation,
                settings: &settings,
                proj: pav_front::sample_projector(pts),
                time: 0.0,
                touch: None,
            };
            fe.draw(ctx, None, &env);
        },
    );
    let mut hovered = BTreeSet::new();
    for y in (300..1000).step_by(10) {
        let input = UiInput { pointer: Some(egui::pos2(pts.x - 300.0, y as f32)), pointer_moved: true, ..Default::default() };
        fe.update(0.016, &input, None);
        hovered.insert(fe.focus_id());
    }
    pav_core::lines::set_language("en");
    assert!(hovered.contains("menu/settings") && hovered.len() >= 4, "hovered on the right: {hovered:?}");
}
