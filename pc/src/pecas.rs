//! Componentes próprios: botão, seletor em segmentos e interruptor. Todos funcionam por teclado,
//! mostram o foco e se descrevem para leitores de tela.

use eframe::egui::{self, Align2, Color32, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::adb::Dispositivo;
use crate::idioma::t;
use crate::tema::*;

fn foco(ui: &Ui, r: &Response, area: Rect, raio: f32) {
    if r.has_focus() { ui.painter().rect_stroke(area.expand(2.0), raio + 2.0, Stroke::new(2.0, TEXTO), StrokeKind::Outside); }
}

fn misturar(a: Color32, b: Color32, t: f32) -> Color32 { a.lerp_to_gamma(b, t) }

pub fn botao(ui: &mut Ui, icone: &str, texto: &str, principal: bool) -> Response {
    let g = ui.painter().layout_no_wrap(texto.into(), forte(14.0), TEXTO);
    let (area, r) = ui.allocate_exact_size(vec2(g.size().x + if icone.is_empty() { 40.0 } else { 62.0 }, 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, texto));
    let s = ui.ctx().animate_bool(r.id.with("sobre"), r.hovered());
    let (fundo, cor) = if principal { (misturar(TEXTO, Color32::WHITE, s), FUNDO) } else { (misturar(CAMPO, ALTO, s), TEXTO) };
    let area_v = if r.is_pointer_button_down_on() { area.shrink(1.0) } else { area };
    ui.painter().rect_filled(area_v, 10.0, fundo);
    if !principal { ui.painter().rect_stroke(area_v, 10.0, Stroke::new(1.0, ALTO), StrokeKind::Inside); }
    let mut x = area.left() + 20.0;
    if !icone.is_empty() {
        ui.painter().text(pos2(x, area.center().y), Align2::LEFT_CENTER, icone, normal(17.0), cor);
        x += 24.0;
    }
    ui.painter().text(pos2(x, area.center().y), Align2::LEFT_CENTER, texto, forte(14.0), cor);
    foco(ui, &r, area, 10.0);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub struct Opcao<'a, T> { pub valor: T, pub texto: &'a str, pub livre: bool }

/// Seletor de uma opção entre poucas. Devolve `true` quando muda.
pub fn segmentos<T: PartialEq + Copy>(ui: &mut Ui, titulo: &str, atual: &mut T, opcoes: &[Opcao<T>]) -> bool {
    ui.label(egui::RichText::new(titulo).font(normal(13.0)).color(TEXTO2));
    ui.add_space(7.0);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    ui.painter().rect_filled(area, 10.0, CAMPO);
    let l = (area.width() - 6.0) / opcoes.len() as f32;
    let caixa = |i: f32| Rect::from_min_size(pos2(area.left() + 3.0 + l * i, area.top() + 3.0), vec2(l, area.height() - 6.0));
    let base = ui.scope_id().with(titulo);
    if let Some(i) = opcoes.iter().position(|o| o.valor == *atual) {
        let x = ui.ctx().animate_value_with_time(base.with("x"), i as f32, ui.style().animation_time);
        ui.painter().rect(caixa(x), 8.0, ALTO, Stroke::new(1.0, Color32::from_gray(0x48)), StrokeKind::Inside);
    }
    let mut mudou = false;
    for (i, o) in opcoes.iter().enumerate() {
        let c = caixa(i as f32);
        let r = ui.interact(c, base.with(i), if o.livre { Sense::click() } else { Sense::hover() });
        let ativo = o.valor == *atual;
        r.widget_info(|| WidgetInfo::selected(Role::RadioButton, o.livre, ativo, format!("{titulo}: {}", o.texto)));
        if r.clicked() && !ativo { (*atual, mudou) = (o.valor, true); }
        let cor = if !o.livre { Color32::from_gray(0x5C) } else if ativo || r.hovered() { TEXTO } else { TEXTO2 };
        let fonte = if ativo { forte(13.0) } else { normal(13.0) };
        ui.painter().text(c.center(), Align2::CENTER_CENTER, o.texto, fonte, cor);
        foco(ui, &r, c, 8.0);
        if o.livre { r.on_hover_cursor(egui::CursorIcon::PointingHand); }
    }
    mudou
}

pub fn interruptor(ui: &mut Ui, titulo: &str, detalhe: &str, ligado: &mut bool) -> bool {
    let (area, r) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::Switch, true, *ligado, titulo));
    if r.clicked() { *ligado = !*ligado; }
    ui.painter().text(area.left_top() + vec2(0.0, 2.0), Align2::LEFT_TOP, titulo, normal(14.0), TEXTO);
    ui.painter().text(area.left_top() + vec2(0.0, 22.0), Align2::LEFT_TOP, detalhe, normal(12.5), TEXTO2);
    let t = ui.ctx().animate_bool(r.id.with("liga"), *ligado);
    let trilho = Rect::from_min_size(pos2(area.right() - 40.0, area.center().y - 11.0), Vec2::new(40.0, 22.0));
    ui.painter().rect(trilho, 11.0, misturar(CAMPO, TEXTO, t), Stroke::new(1.0, misturar(Color32::from_gray(0x70), TEXTO, t)), StrokeKind::Inside);
    ui.painter().circle_filled(pos2(trilho.left() + 11.0 + 18.0 * t, trilho.center().y), 7.0, misturar(TEXTO2, FUNDO, t));
    foco(ui, &r, trilho, 11.0);
    let mudou = r.clicked();
    r.on_hover_cursor(egui::CursorIcon::PointingHand);
    mudou
}

/// Linha de um aparelho no cabo. Com mais de um, vira opção de escolha.
pub fn aparelho(ui: &mut Ui, d: &Dispositivo, marcado: bool, escolha: bool) -> Response {
    let (area, r) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), if escolha { Sense::click() } else { Sense::hover() });
    let tipo = if d.tablet { t("Tablet", "Tablet", "Tableta") } else { t("Celular", "Phone", "Móvil") };
    // Quando o nome do aparelho já é o modelo, não repete.
    let detalhe = if d.nome == d.modelo { format!("{tipo}, Android {}", d.android) } else { format!("{tipo} {}, Android {}", d.modelo, d.android) };
    r.widget_info(|| WidgetInfo::selected(if escolha { Role::RadioButton } else { Role::Label }, true, marcado, format!("{}, {detalhe}", d.nome)));
    let sobre = ui.ctx().animate_bool(r.id.with("sobre"), escolha && r.hovered());
    let ativo = marcado && escolha;
    ui.painter().rect(area, 12.0, misturar(PAINEL, CAMPO, sobre), Stroke::new(if ativo { 1.5 } else { 1.0 }, if ativo { TEXTO } else { ALTO }), StrokeKind::Inside);
    let icone = if d.tablet { egui_phosphor::regular::DEVICE_TABLET } else { egui_phosphor::regular::DEVICE_MOBILE };
    ui.painter().text(pos2(area.left() + 18.0, area.center().y), Align2::LEFT_CENTER, icone, normal(24.0), TEXTO);
    ui.painter().text(pos2(area.left() + 54.0, area.top() + 9.0), Align2::LEFT_TOP, &d.nome, forte(14.5), TEXTO);
    ui.painter().text(pos2(area.left() + 54.0, area.top() + 29.0), Align2::LEFT_TOP, detalhe, normal(12.5), TEXTO2);
    if escolha {
        let c = pos2(area.right() - 26.0, area.center().y);
        ui.painter().circle_stroke(c, 8.0, Stroke::new(1.5, if marcado { TEXTO } else { TEXTO2 }));
        if marcado { ui.painter().circle_filled(c, 4.0, TEXTO); }
        foco(ui, &r, area, 12.0);
        return r.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    r
}
