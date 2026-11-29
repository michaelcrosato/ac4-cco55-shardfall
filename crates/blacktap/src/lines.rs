//! Black Tap's line book (AI Hub Languages v1): `games/blacktap/lines.toml` plus lines made
//! from the other data files, so a name or a line written in data is translatable without being
//! written twice. The UI kit adds its own `front.` lines (`pav_front::lines::add_to`).

use pav_core::lines::Book;

/// The game's book: the hand-written lines first, then those made from data (the file wins
/// where an id is in both, `Book::add`).
pub fn book() -> Book {
    let text = crate::data("lines.toml").unwrap_or_default();
    let mut b: Book = toml::from_str(&text).unwrap_or_else(|e| {
        log::error!("games/blacktap/lines.toml: {e}");
        Book { language: "en".into(), ..Default::default() }
    });
    b.version = 1;
    b
}
