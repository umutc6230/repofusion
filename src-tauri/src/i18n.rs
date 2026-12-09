//! Kullaniciya giden backend metinleri icin TR/EN secimi. Dil, arayuzden `set_ui_lang` ile gelir.
use std::sync::atomic::{AtomicBool, Ordering};

static IS_EN: AtomicBool = AtomicBool::new(false);

pub fn set_en(en: bool) {
    IS_EN.store(en, Ordering::Relaxed);
}

pub fn is_en() -> bool {
    IS_EN.load(Ordering::Relaxed)
}

/// `tl!("Türkçe {}", "English {}", arg)`: arayuz diline gore bicimlenmis `String`.
macro_rules! tl {
    ($tr:tt, $en:tt $(, $a:expr)* $(,)?) => {
        if $crate::i18n::is_en() { format!($en $(, $a)*) } else { format!($tr $(, $a)*) }
    };
}
