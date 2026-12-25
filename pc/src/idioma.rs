//! Textos em português, inglês e espanhol, conforme o idioma do Windows.

use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, PartialEq)]
enum Idioma { Pt, En, Es }

fn atual() -> Idioma {
    static I: OnceLock<Idioma> = OnceLock::new();
    *I.get_or_init(|| {
        // SIDESPAN_LANG=pt|en|es força um idioma, útil para conferir traduções.
        match std::env::var("SIDESPAN_LANG").as_deref() {
            Ok("pt") => return Idioma::Pt,
            Ok("en") => return Idioma::En,
            Ok("es") => return Idioma::Es,
            _ => {}
        }
        // Os 10 bits baixos são a língua, sem o país.
        match unsafe { GetUserDefaultUILanguage() } & 0x3ff { 0x16 => Idioma::Pt, 0x0a => Idioma::Es, _ => Idioma::En }
    })
}

pub fn t(pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
    match atual() { Idioma::Pt => pt, Idioma::En => en, Idioma::Es => es }
}
