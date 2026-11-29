//! The kit's line book (`crates/pav_front/lines.toml`): every word the front end, settings, HUD
//! frame and map draw, under `front.` ids, read with `pav_core::t!`. A game using the kit adds
//! them to its own book with [`add_to`] (`pav_core::lines::add_kit_lines`).

use pav_core::lines::Book;

const SOURCE: &str = include_str!("../lines.toml");

/// The kit's lines as a book of their own.
pub fn kit_book() -> Book {
    toml::from_str(SOURCE).unwrap_or_else(|e| {
        log::error!("pav_front/lines.toml: {e}");
        Book { language: "en".into(), ..Default::default() }
    })
}

/// Adds the kit's lines, notes, widths and names to a game's book (the game's own lines win).
pub fn add_to(book: &mut Book) {
    let kit = kit_book();
    for (id, line) in kit.lines {
        book.lines.entry(id).or_insert(line);
    }
    for (id, note) in kit.notes {
        book.notes.entry(id).or_insert(note);
    }
    for (id, max) in kit.max {
        book.max.entry(id).or_insert(max);
    }
    for name in kit.names {
        if !book.names.contains(&name) {
            book.names.push(name);
        }
    }
}
