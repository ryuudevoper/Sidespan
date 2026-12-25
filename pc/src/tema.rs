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

pub fn aplicar(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let pasta = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts");
    // A fonte do próprio Windows: nada para embutir, e o texto fica igual ao resto do sistema.
    for (nome, arquivos) in [("texto", ["segoeui.ttf", "arial.ttf"]), ("negrito", ["seguisb.ttf", "arialbd.ttf"])] {
        if let Some(b) = arquivos.iter().find_map(|a| std::fs::read(pasta.join(a)).ok()) {
            f.font_data.insert(nome.into(), FontData::from_owned(b).into());
            let familia = if nome == "texto" { FontFamily::Proportional } else { FontFamily::Name("forte".into()) };
            f.families.entry(familia).or_default().push(nome.into());
        }
    }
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
fn animacoes_ligadas() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let mut v = windows::core::BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut v as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    v.as_bool()
}
