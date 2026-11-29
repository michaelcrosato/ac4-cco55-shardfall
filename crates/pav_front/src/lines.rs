//! The kit's line book (`crates/pav_front/lines.toml`): every word the front end, settings, HUD
//! frame and map draw, under `front.` ids, read with `pav_core::t!`. A game using the kit adds
//! them to its own book with [`add_to`] (`pav_core::lines::add_kit_lines`).

use std::sync::atomic::{AtomicBool, Ordering};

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

static READY: AtomicBool = AtomicBool::new(false);

/// Makes sure the kit's lines are in the book in use (the kit's `t!` calls it): a host that
/// never added them, such as the kit's own tests, gets them now, in the language it had.
pub fn ensure() {
    if READY.load(Ordering::Acquire) {
        return;
    }
    if !pav_core::lines::book().lines.contains_key("front.menu.settings") {
        let lang = pav_core::lines::language();
        pav_core::lines::add_kit_lines(add_to);
        pav_core::lines::set_language(&lang);
    }
    READY.store(true, Ordering::Release);
}

/// A number with one decimal (`{:.1}`) written for the language in use: its digits, grouping
/// and decimal mark (`12.5`, `12,5`, `١٢٫٥`). Test languages write it as the book's own.
pub fn one_decimal(v: f32) -> String {
    use pav_core::lines::{TEST_LANGUAGES, format_int, format_number, language, own_language};
    let s = format!("{v:.1}");
    let lang = language();
    let lang = if TEST_LANGUAGES.contains(&lang.as_str()) { own_language() } else { lang };
    let (neg, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.as_str()),
    };
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, "0"));
    let mark = format_number(&lang, 0.5).chars().nth(1).unwrap_or('.');
    let whole = format_int(&lang, whole.parse().unwrap_or(0));
    let frac: String = frac.chars().map(|c| format_int(&lang, c.to_digit(10).unwrap_or(0) as i64)).collect();
    format!("{}{whole}{mark}{frac}", if neg { "-" } else { "" })
}
