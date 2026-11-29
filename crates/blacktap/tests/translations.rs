//! A translation added to the page (`game-translations`, AI Hub Languages v1) changes only the
//! lines it has: a missing, empty or broken line shows Black Tap's English. Its own test binary:
//! the language and the translations are process-wide.

#[test]
fn a_missing_or_broken_translation_shows_the_english() {
    blacktap::register();
    pav_core::lines::set_source(blacktap::lines::book);
    let english_timber = pav_core::t!("hud.timber");
    let english_done = pav_core::t!("hud.round_complete");
    let english_intro = blacktap::lines::data_line("dialog.r1_intro", "");
    assert_eq!(english_done, "Round complete");
    pav_core::lines::set_translations(
        r#"{"fr": {"by": "test", "lines": {"hud.timber": "Bois", "hud.round_complete": "", "dialog.r1_intro": 42}}}"#,
    );
    pav_core::lines::set_language("fr");
    assert_eq!(pav_core::t!("hud.timber"), "Bois");
    // Empty, not text, or absent: the original.
    assert_eq!(pav_core::t!("hud.round_complete"), english_done);
    assert_eq!(blacktap::lines::data_line("dialog.r1_intro", ""), english_intro);
    assert!(english_intro.starts_with("Wind's fair"));
    assert_eq!(blacktap::lines::data_line("round.r1.title", "First Round — Fair Winds"), "First Round — Fair Winds");
    // A broken block: everything shows the original.
    pav_core::lines::set_translations("{ not json");
    assert_eq!(pav_core::t!("hud.timber"), english_timber);
}
