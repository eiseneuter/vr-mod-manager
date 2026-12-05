//! Language of messages returned to the UI (German / English).
//!
//! Usage: `tr!("Datei {} nicht gefunden", "File {} not found", name)` – both texts are format strings
//! with the same placeholders. The UI sets the language via the `set_language` command; it is also
//! stored in the app config so it is right from the first message after a start.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn is_en() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn set_lang(lang: &str) {
    ENGLISH.store(lang.eq_ignore_ascii_case("en"), Ordering::Relaxed);
}

/// `tr!("deutsch {}", "english {}", args...)` -> String in the current UI language.
#[macro_export]
macro_rules! tr {
    ($de:literal, $en:literal $(,)?) => {
        if $crate::i18n::is_en() { format!($en) } else { format!($de) }
    };
    ($de:literal, $en:literal, $($arg:tt)+) => {
        if $crate::i18n::is_en() { format!($en, $($arg)+) } else { format!($de, $($arg)+) }
    };
}
