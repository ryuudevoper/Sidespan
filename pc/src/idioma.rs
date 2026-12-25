//! Textos em português, inglês e espanhol, conforme o idioma do sistema.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
enum Idioma { Pt, En, Es }

#[cfg(windows)]
fn idioma_do_sistema() -> u16 {
    // Os 10 bits baixos são a língua, sem o país.
    unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff }
}

#[cfg(target_os = "linux")]
fn idioma_do_sistema() -> u16 {
    // LANG/LC_ALL guardam algo como "pt_BR.UTF-8"; a língua são as duas primeiras letras.
    let valor = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|n| std::env::var(n).ok().filter(|v| !v.is_empty())).unwrap_or_default();
    match valor.get(..2).map(str::to_ascii_lowercase).as_deref() {
        Some("pt") => 0x16,
        Some("es") => 0x0a,
        _ => 0x09,
    }
}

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
        match idioma_do_sistema() { 0x16 => Idioma::Pt, 0x0a => Idioma::Es, _ => Idioma::En }
    })
}

pub fn t(pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
    match atual() { Idioma::Pt => pt, Idioma::En => en, Idioma::Es => es }
}
