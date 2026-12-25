//! Cores, fontes e medidas. Tons neutros; cor só aparece para dizer um estado.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke};

pub const FUNDO: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
pub const PAINEL: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
pub const CAMPO: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
pub const ALTO: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
pub const TEXTO: Color32 = Color32::from_rgb(0xED, 0xED, 0xED);
pub const TEXTO2: Color32 = Color32::from_rgb(0xA3, 0xA3, 0xA3);
/// Azul do símbolo; usado só na marca.
pub const AZUL: Color32 = Color32::from_rgb(0x8E, 0xA3, 0xCC);
pub const VERDE: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x80);
pub const AMBAR: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
pub const VERMELHO: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);

pub fn normal(t: f32) -> FontId { FontId::new(t, FontFamily::Proportional) }
pub fn forte(t: f32) -> FontId { FontId::new(t, FontFamily::Name("forte".into())) }

#[cfg(windows)]
fn fontes_do_sistema(f: &mut FontDefinitions) {
    let pasta = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts");
    // A fonte do próprio Windows: nada para embutir, e o texto fica igual ao resto do sistema.
    for (nome, arquivos) in [("texto", ["segoeui.ttf", "arial.ttf"]), ("negrito", ["seguisb.ttf", "arialbd.ttf"])] {
        if let Some(b) = arquivos.iter().find_map(|a| std::fs::read(pasta.join(a)).ok()) {
            f.font_data.insert(nome.into(), FontData::from_owned(b).into());
            let familia = if nome == "texto" { FontFamily::Proportional } else { FontFamily::Name("forte".into()) };
            f.families.entry(familia).or_default().push(nome.into());
        }
    }
}

#[cfg(target_os = "linux")]
fn fonte_do_sistema(pedido: &str) -> Option<Vec<u8>> {
    let saida = std::process::Command::new("fc-match").args(["-f", "%{file}", pedido]).output().ok()?;
    if !saida.status.success() { return None; }
    let caminho = String::from_utf8_lossy(&saida.stdout).trim().to_string();
    if caminho.is_empty() { return None; }
    std::fs::read(caminho).ok()
}

#[cfg(target_os = "linux")]
fn fontes_do_sistema(f: &mut FontDefinitions) {
    // A fonte escolhida pelo fontconfig do sistema; se faltar, fica a fonte embutida do egui.
    let regular = fonte_do_sistema("sans");
    let negrito = fonte_do_sistema("sans:bold").or_else(|| regular.clone());
    if let Some(b) = regular {
        f.font_data.insert("texto".into(), FontData::from_owned(b).into());
        f.families.insert(FontFamily::Proportional, vec!["texto".into()]);
    }
    if let Some(b) = negrito {
        f.font_data.insert("negrito".into(), FontData::from_owned(b).into());
        f.families.insert(FontFamily::Name("forte".into()), vec!["negrito".into()]);
    }
}

pub fn aplicar(ctx: &egui::Context) {
    #[cfg(windows)]
    let mut f = FontDefinitions::empty();
    #[cfg(target_os = "linux")]
    let mut f = FontDefinitions::default();
    fontes_do_sistema(&mut f);
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    f.families.entry(FontFamily::Name("forte".into())).or_default().push("phosphor".into());
    let mono = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    f.families.insert(FontFamily::Monospace, mono);
    ctx.set_fonts(f);

    ctx.set_theme(egui::Theme::Dark);
    let anima = animacoes_ligadas();
    ctx.all_styles_mut(|s| {
        s.animation_time = if anima { 0.16 } else { 0.0 };
        s.spacing.item_spacing = egui::vec2(0.0, 0.0);
        s.interaction.selectable_labels = false;
        let v = &mut s.visuals;
        v.panel_fill = FUNDO;
        v.window_fill = PAINEL;
        v.override_text_color = Some(TEXTO);
        v.selection.stroke = Stroke::new(1.0, TEXTO);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] { w.corner_radius = CornerRadius::same(8); }
    });
}

/// Respeita "Efeitos de animação" desligado nas configurações de acessibilidade do Windows.
#[cfg(windows)]
fn animacoes_ligadas() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let mut v = windows::core::BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut v as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    v.as_bool()
}

#[cfg(target_os = "linux")]
fn animacoes_ligadas() -> bool {
    true
}
