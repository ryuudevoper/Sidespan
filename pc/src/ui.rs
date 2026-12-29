//! Janela principal.

use std::sync::mpsc::Receiver;
#[cfg(windows)]
use std::sync::mpsc::channel;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, Rect, RichText, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as i;

use crate::ajustes::{Ajustes, Lugar, Qualidade, Resolucao};
use crate::gerente::{Fase, Gerente, Marca, Ordem, Painel};
use crate::idioma::t;
use crate::pecas::{Opcao, aparelho, botao, interruptor, segmentos};
use crate::tema::*;

const LARGURA_AJUSTES: f32 = 340.0;
const TAMANHO: egui::Vec2 = vec2(940.0, 640.0);

pub struct App {
    ajustes: Ajustes,
    gerente: Gerente,
    elevacao: Option<Receiver<Result<(), String>>>,
    recado: Option<String>,
}

impl App {
    pub fn nova(cc: &eframe::CreationContext) -> App {
        aplicar(&cc.egui_ctx);
        let ajustes = Ajustes::ler();
        let ctx = cc.egui_ctx.clone();
        let gerente = Gerente::iniciar(ajustes.clone(), move || ctx.request_repaint());
        App { ajustes, gerente, elevacao: None, recado: None }
    }

    fn mandar(&self, o: Ordem) { self.gerente.mandar(o); }

    #[cfg(windows)]
    fn ativar_exata(&mut self, nativa: (u32, u32), ctx: &egui::Context) {
        let (envia, recebe) = channel();
        self.elevacao = Some(recebe);
        self.recado = None;
        // O driver reinicia nesse processo, então a tela virtual sai antes e volta depois.
        self.mandar(Ordem::Parar);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            let _ = envia.send(crate::modo_exato::pedir(nativa));
            ctx.request_repaint();
        });
    }

    fn desenhar(&mut self, ui: &mut Ui) {
        let p = self.gerente.painel();
        if let Some(r) = self.elevacao.as_ref().and_then(|e| e.try_recv().ok()) {
            self.elevacao = None;
            self.recado = r.err();
            self.mandar(Ordem::Usar);
        }
        egui::Panel::right("ajustes").exact_size(LARGURA_AJUSTES).resizable(false).show_separator_line(false)
            .frame(egui::Frame::new().fill(PAINEL).inner_margin(24.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.lado_ajustes(ui, &p));
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(FUNDO).inner_margin(28.0)).show(ui, |ui| self.palco(ui, &p));
    }

    fn lado_ajustes(&mut self, ui: &mut Ui, p: &Painel) {
        let antes = self.ajustes.clone();
        let a = &mut self.ajustes;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Ajustes", "Settings", "Ajustes")).font(forte(17.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(env!("CARGO_PKG_VERSION")).font(normal(12.5)).color(TEXTO2)));
        });
        ui.add_space(20.0);
        segmentos(ui, t("Posição em relação ao monitor", "Position relative to your monitor", "Posición respecto al monitor"), &mut a.lugar, &[
            Opcao { valor: Lugar::Esquerda, texto: t("Esquerda", "Left", "Izquierda"), livre: true },
            Opcao { valor: Lugar::Direita, texto: t("Direita", "Right", "Derecha"), livre: true },
            Opcao { valor: Lugar::Acima, texto: t("Acima", "Above", "Arriba"), livre: true },
            Opcao { valor: Lugar::Abaixo, texto: t("Abaixo", "Below", "Abajo"), livre: true },
        ]);
        ui.add_space(18.0);
        segmentos(ui, t("Orientação", "Orientation", "Orientación"), &mut a.em_pe, &[Opcao { valor: false, texto: t("Deitado", "Landscape", "Horizontal"), livre: true }, Opcao { valor: true, texto: t("Em pé", "Portrait", "Vertical"), livre: true }]);
        ui.add_space(18.0);
        segmentos(ui, t("Resolução", "Resolution", "Resolución"), &mut a.resolucao, &[
            Opcao { valor: Resolucao::Exata, texto: t("Do celular", "Native", "Nativa"), livre: true },
            Opcao { valor: Resolucao::FullHd, texto: "1080p", livre: true },
            Opcao { valor: Resolucao::Hd, texto: "720p", livre: true },
        ]);
        ui.add_space(18.0);
        let hz = p.tela.map_or(120, |t| t.hz_celular);
        segmentos(ui, t("Quadros por segundo", "Frames per second", "Fotogramas por segundo"), &mut a.fps, &[
            Opcao { valor: 30, texto: "30", livre: true },
            Opcao { valor: 60, texto: "60", livre: true },
            Opcao { valor: 120, texto: "120", livre: hz >= 120 },
        ]);
        ui.add_space(18.0);
        segmentos(ui, t("Qualidade da imagem", "Image quality", "Calidad de imagen"), &mut a.qualidade, &[
            Opcao { valor: Qualidade::Leve, texto: t("Leve", "Light", "Ligera"), livre: true },
            Opcao { valor: Qualidade::Equilibrada, texto: t("Equilibrada", "Balanced", "Equilibrada"), livre: true },
            Opcao { valor: Qualidade::Maxima, texto: t("Máxima", "Maximum", "Máxima"), livre: true },
        ]);
        ui.add_space(24.0);
        #[cfg(windows)]
        let detalhe_toque = t("Os dedos viram toque no Windows", "Your fingers become touch in Windows", "Toca Windows con los dedos");
        #[cfg(target_os = "linux")]
        let detalhe_toque = t("Os dedos viram toque no computador", "Your fingers become touch on the computer", "Toca el ordenador con los dedos");
        interruptor(ui, t("Toque na tela", "Touch", "Pantalla táctil"), detalhe_toque, &mut a.toque);
        ui.add_space(14.0);
        interruptor(ui, t("Conectar sozinho", "Connect automatically", "Conectar automáticamente"), t("Com aparelhos que você já usou", "For devices you have already used", "Con dispositivos que ya usaste"), &mut a.automatico);
        ui.add_space(24.0);
        credito(ui);
        if *a != antes {
            a.gravar();
            let novo = a.clone();
            self.mandar(Ordem::Ajustar(novo));
        }
    }

    fn palco(&mut self, ui: &mut Ui, p: &Painel) {
        self.topo(ui, p);
        let passos = passos(&p.fase);
        let lista = if p.fase == Fase::Pronto { p.aparelhos.as_slice() } else { &[] };
        let rodape = 176.0 + passos.len() as f32 * 30.0 + lista.len() as f32 * 66.0 + if p.fase == Fase::Transmitindo { 62.0 } else { 0.0 };
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), (ui.available_height() - rodape).max(140.0)), egui::Sense::hover());
        self.desenho(ui, area, p);
        let (titulo, detalhe) = textos(p);
        ui.label(RichText::new(titulo).font(forte(24.0)));
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(self.recado.clone().unwrap_or(detalhe)).font(normal(14.5)).color(TEXTO2).line_height(Some(21.0))).wrap());
        ui.add_space(18.0);
        for (n, passo) in passos.iter().enumerate() {
            let (a, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::hover());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{}. {passo}", n + 1)));
            let c = pos2(a.left() + 11.0, a.top() + 11.0);
            ui.painter().circle_filled(c, 11.0, ALTO);
            ui.painter().text(c, Align2::CENTER_CENTER, n + 1, forte(12.5), TEXTO);
            ui.painter().text(pos2(a.left() + 34.0, c.y), Align2::LEFT_CENTER, passo, normal(14.0), TEXTO);
        }
        for d in lista {
            let marcado = Some(&d.serie) == p.escolhido.as_ref();
            if aparelho(ui, d, marcado, lista.len() > 1).clicked() && !marcado { self.mandar(Ordem::Escolher(d.serie.clone())); }
            ui.add_space(10.0);
        }
        if !lista.is_empty() { ui.add_space(8.0); }
        if p.fase == Fase::Transmitindo {
            medidas(ui, p);
            ui.add_space(20.0);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let ordem = match &p.fase {
                Fase::Pronto => {
                    let usar = botao(ui, i::MONITOR, t("Usar como monitor", "Use as monitor", "Usar como monitor"), true).clicked();
                    let preparado = p.atual().is_some_and(|d| d.versao_app.is_some());
                    let remover = preparado && botao(ui, i::TRASH, t("Remover do celular", "Remove from phone", "Quitar del móvil"), false)
                        .on_hover_text(t("Apaga do celular o que o Sidespan colocou nele", "Deletes what Sidespan placed on the phone", "Borra del móvil lo que Sidespan instaló")).clicked();
                    if usar { Some(Ordem::Usar) } else if remover { Some(Ordem::Remover) } else { None }
                }
                Fase::Confirmar | Fase::Conectando => botao(ui, i::X, t("Cancelar", "Cancel", "Cancelar"), false).clicked().then_some(Ordem::Parar),
                Fase::Transmitindo => botao(ui, i::STOP, t("Parar", "Stop", "Detener"), false).clicked().then_some(Ordem::Parar),
                Fase::Erro(_) => botao(ui, i::ARROW_CLOCKWISE, t("Tentar de novo", "Try again", "Intentar de nuevo"), true).clicked().then_some(Ordem::Usar),
                Fase::SemDriver => {
                    #[cfg(windows)]
                    if botao(ui, i::DOWNLOAD_SIMPLE, t("Ver como instalar", "See how to install", "Ver cómo instalar"), true).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/nomi-san/parsec-vdd#picking-a-driver"));
                    }
                    None
                }
                _ => None,
            };
            if let Some(o) = ordem {
                self.recado = None;
                self.mandar(o);
            }
            #[cfg(windows)]
            if let Some(tela) = p.tela.filter(|x| p.fase == Fase::Transmitindo && !x.exata && self.ajustes.resolucao == Resolucao::Exata) {
                let r = botao(ui, i::ARROWS_OUT, &format!("{} {} x {}", t("Ativar", "Enable", "Activar"), tela.nativa.0, tela.nativa.1), true)
                    .on_hover_text(t("O Windows pede permissão uma vez para cadastrar a resolução do celular", "Windows asks for permission once to register the phone's resolution", "Windows pide permiso una vez para registrar la resolución del móvil"));
                if r.clicked() { self.ativar_exata(tela.nativa, ui.ctx()); }
            }
        });
    }

    fn topo(&self, ui: &mut Ui, p: &Painel) {
        let (a, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), egui::Sense::hover());
        let c = ui.painter();
        // Mesmo símbolo do ícone, desenhado na escala do cabeçalho.
        let o = pos2(a.left(), a.center().y - 10.0);
        c.rect_stroke(Rect::from_min_size(o, vec2(23.0, 15.5)), 3.0, Stroke::new(2.0, TEXTO), StrokeKind::Inside);
        c.rect_filled(Rect::from_min_size(o + vec2(5.0, 18.0), vec2(9.5, 2.0)), 1.0, TEXTO);
        c.rect_filled(Rect::from_min_size(o + vec2(16.0, 4.0), vec2(12.5, 18.5)), 3.5, FUNDO);
        c.rect_filled(Rect::from_min_size(o + vec2(18.0, 5.5), vec2(8.5, 15.0)), 2.0, AZUL);
        c.text(pos2(a.left() + 38.0, a.center().y), Align2::LEFT_CENTER, "Sidespan", forte(17.0), TEXTO);
        let (icone, cor, texto) = match &p.fase {
            Fase::Transmitindo => (i::CHECK_CIRCLE, VERDE, t("Em uso", "In use", "En uso")),
            Fase::Pronto => (i::PLUGS_CONNECTED, TEXTO, t("Conectado", "Connected", "Conectado")),
            Fase::Erro(_) | Fase::SemDriver => (i::WARNING_CIRCLE, VERMELHO, t("Precisa de atenção", "Needs attention", "Requiere atención")),
            Fase::NaoAutorizado | Fase::SemDepuracao(_) | Fase::Confirmar => (i::WARNING_CIRCLE, AMBAR, t("Falta um passo", "One step left", "Falta un paso")),
            Fase::SemCelular => (i::USB, TEXTO2, t("Sem celular", "No phone", "Sin móvil")),
            Fase::Iniciando | Fase::Preparando | Fase::Conectando => (i::USB, TEXTO2, t("Preparando", "Getting ready", "Preparando")),
        };
        let g = c.layout_no_wrap(texto.into(), normal(13.5), TEXTO);
        let x = a.right() - g.size().x;
        c.galley(pos2(x, a.center().y - g.size().y / 2.0), g, TEXTO);
        c.text(pos2(x - 7.0, a.center().y), Align2::RIGHT_CENTER, icone, normal(17.0), cor);
    }

    /// Monitor e celular na posição escolhida: mostra o que vai acontecer antes de acontecer.
    fn desenho(&self, ui: &Ui, area: Rect, p: &Painel) {
        let tempo = ui.style().animation_time;
        let anima = |n: &str, v: f32| ui.ctx().animate_value_with_time(egui::Id::unique(n), v, tempo);
        let (pc, mut cel) = (vec2(192.0, 108.0), vec2(120.0, 54.0));
        if self.ajustes.em_pe { cel = cel.yx(); }
        cel = vec2(anima("cel_l", cel.x), anima("cel_a", cel.y));
        let vao = 16.0;
        let d = match self.ajustes.lugar {
            Lugar::Direita => vec2(pc.x / 2.0 + vao + cel.x / 2.0, 0.0),
            Lugar::Esquerda => vec2(-(pc.x / 2.0 + vao + cel.x / 2.0), 0.0),
            Lugar::Acima => vec2(0.0, -(pc.y / 2.0 + vao + cel.y / 2.0)),
            Lugar::Abaixo => vec2(0.0, pc.y / 2.0 + vao + cel.y / 2.0),
        };
        let d = vec2(anima("dx", d.x), anima("dy", d.y));
        let conjunto = Rect::from_center_size(pos2(0.0, 0.0), pc).union(Rect::from_center_size(d.to_pos2(), cel));
        let escala = ((area.width() - 40.0) / conjunto.width()).min((area.height() - 48.0) / conjunto.height()).clamp(0.3, 1.35);
        let origem = area.center() - conjunto.center().to_vec2() * escala;
        let c = ui.painter();
        let rp = Rect::from_center_size(origem, pc * escala);
        let rc = Rect::from_center_size(origem + d * escala, cel * escala);

        c.rect(rp, 8.0, PAINEL, Stroke::new(1.5, Color32::from_gray(0x4A)), StrokeKind::Inside);
        c.text(rp.center(), Align2::CENTER_CENTER, "1", forte(22.0 * escala), Color32::from_gray(0x7A));

        let ligado = ui.ctx().animate_bool(egui::Id::unique("ligado"), p.fase == Fase::Transmitindo);
        let presente = !matches!(p.fase, Fase::SemCelular | Fase::Iniciando);
        let borda = if presente { TEXTO } else { Color32::from_gray(0x5A) };
        c.rect(rc, 9.0, PAINEL.lerp_to_gamma(TEXTO, ligado), Stroke::new(2.0, borda), StrokeKind::Inside);
        if presente {
            c.text(rc.center(), Align2::CENTER_CENTER, "2", forte(22.0 * escala), TEXTO.lerp_to_gamma(FUNDO, ligado));
        } else {
            c.text(rc.center(), Align2::CENTER_CENTER, i::USB, normal(24.0 * escala), TEXTO2);
        }
    }
}

fn credito(ui: &mut Ui) {
    let texto = |s: &str| RichText::new(s).font(normal(12.5)).color(TEXTO2);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(texto(t("Criado por RyuuDev. Distribuído por ", "Created by RyuuDev. Distributed by ", "Creado por RyuuDev. Distribuido por ")));
        ui.hyperlink_to(texto("Nyxz").color(TEXTO).underline(), t("https://nyxz.vip/sidespan/", "https://nyxz.vip/en/sidespan/", "https://nyxz.vip/es/sidespan/"));
    });
}

fn medidas(ui: &mut Ui, p: &Painel) {
    let m = &p.medidas;
    let parado = m.fps == 0;
    let v = [
        (t("Quadros por segundo", "Frames per second", "Fotogramas por segundo"), if parado { "0".into() } else { m.fps.to_string() }, ""),
        (t("Atraso", "Latency", "Latencia"), if parado { "0".into() } else { format!("{:.0}", m.atraso_ms) }, "ms"),
        (t("Dados no cabo", "Data over cable", "Datos por cable"), format!("{:.1}", m.mbps), "Mbps"),
    ];
    let (a, r) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), egui::Sense::hover());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, v.iter().map(|(n, x, u)| format!("{n}: {x} {u}")).collect::<Vec<_>>().join(", ")));
    let l = a.width() / 3.0;
    for (n, (nome, valor, un)) in v.iter().enumerate() {
        let x = a.left() + l * n as f32;
        let c = ui.painter();
        c.text(pos2(x, a.top()), Align2::LEFT_TOP, nome, normal(12.5), TEXTO2);
        let g = c.text(pos2(x, a.top() + 18.0), Align2::LEFT_TOP, valor, forte(24.0), TEXTO);
        c.text(pos2(g.right() + 5.0, g.bottom() - 4.5), Align2::LEFT_BOTTOM, un, normal(13.0), TEXTO2);
    }
    if parado { r.on_hover_text(t("A imagem está parada, então nada precisa ser enviado", "The image is still, so nothing needs to be sent", "La imagen está quieta, así que no hace falta enviar nada")); }
}

/// Título e explicação de cada momento.
fn textos(p: &Painel) -> (String, String) {
    let nome = p.atual().map_or_else(|| t("O celular", "The phone", "El móvil").to_string(), |d| d.nome.clone());
    let par = |a: &str, b: &str| (a.to_string(), b.to_string());
    match &p.fase {
        Fase::Iniciando => par(t("Procurando o celular", "Looking for your phone", "Buscando el móvil"), t("Isso leva só um instante.", "This only takes a moment.", "Solo tarda un momento.")),
        Fase::SemCelular => par(t("Conecte o celular pelo cabo", "Connect your phone with a cable", "Conecta el móvil con un cable"),
            t("Se ele já está ligado e não aparece, o cabo pode ser só de carga. Troque por um que também passe dados.", "If it is plugged in and does not show up, the cable may be charge-only. Use one that also carries data.", "Si ya está conectado y no aparece, el cable puede ser solo de carga. Usa uno que también transmita datos.")),
        Fase::SemDepuracao(_) => par(t("Celular encontrado. Falta liberar o acesso", "Phone found. Now allow access", "Móvil encontrado. Falta permitir el acceso"),
            t("No celular, faça isto uma vez só:", "On the phone, do this once:", "En el móvil, haz esto una sola vez:")),
        Fase::NaoAutorizado => par(t("Autorize este computador", "Allow this computer", "Autoriza este ordenador"),
            t("Desbloqueie o celular, marque a opção de sempre permitir e toque em Permitir.", "Unlock the phone, tick the always allow option and tap Allow.", "Desbloquea el móvil, marca la opción de permitir siempre y toca Permitir.")),
        Fase::Pronto if p.aparelhos.len() > 1 => par(t("Qual aparelho você quer usar?", "Which device do you want to use?", "¿Qué dispositivo quieres usar?"),
            t("Escolha um e confirme na tela dele.", "Pick one and confirm on its screen.", "Elige uno y confirma en su pantalla.")),
        Fase::Pronto => par(t("Aparelho encontrado", "Device found", "Dispositivo encontrado"),
            t("O Sidespan prepara tudo pelo cabo. Você só confirma no celular.", "Sidespan sets everything up over the cable. You just confirm on the phone.", "Sidespan prepara todo por el cable. Solo tienes que confirmar en el móvil.")),
        Fase::Preparando => par(t("Preparando o celular", "Setting up the phone", "Preparando el móvil"),
            t("Leva poucos segundos. Se o celular perguntar algo, aceite na tela dele.", "It takes a few seconds. If the phone asks something, accept it there.", "Tarda unos segundos. Si el móvil pregunta algo, acéptalo en su pantalla.")),
        Fase::Conectando => par(t("Conectando", "Connecting", "Conectando"), t("Deixe o celular desbloqueado.", "Keep the phone unlocked.", "Mantén el móvil desbloqueado.")),
        Fase::Confirmar => par(t("Confirme no celular", "Confirm on the phone", "Confirma en el móvil"),
            t("A pergunta está na tela dele. Toque em Permitir para começar.", "The question is on its screen. Tap Allow to start.", "La pregunta está en su pantalla. Toca Permitir para empezar.")),
        Fase::Transmitindo => {
            let d = p.tela.map_or(String::new(), |x| format!("{} x {}, {} Hz. {}", x.tamanho.0, x.tamanho.1, x.fps, t("Arraste janelas para lá como em qualquer monitor.", "Drag windows there like on any monitor.", "Arrastra ventanas allí como en cualquier monitor.")));
            (format!("{nome} {}", t("é seu segundo monitor", "is your second monitor", "es tu segundo monitor")), d)
        }
        Fase::SemDriver => texto_sem_driver(),
        Fase::Erro(e) => (t("Não deu certo desta vez", "That did not work", "Esta vez no funcionó").into(), e.clone()),
    }
}

#[cfg(windows)]
fn texto_sem_driver() -> (String, String) {
    (t("Falta o driver de tela virtual", "The virtual display driver is missing", "Falta el controlador de pantalla virtual").into(),
     t("Instale o Parsec Virtual Display Driver 0.45. O Sidespan percebe sozinho quando terminar.", "Install Parsec Virtual Display Driver 0.45. Sidespan notices on its own when it is done.", "Instala Parsec Virtual Display Driver 0.45. Sidespan lo detecta solo al terminar.").into())
}

#[cfg(target_os = "linux")]
fn texto_sem_driver() -> (String, String) {
    (t("Este desktop não oferece monitor virtual", "This desktop does not offer a virtual monitor", "Este escritorio no ofrece una pantalla virtual").into(),
     t("Use KDE Plasma 6.7 ou mais novo, ou GNOME 46 ou mais novo, numa sessão Wayland.", "Use KDE Plasma 6.7 or newer, or GNOME 46 or newer, in a Wayland session.", "Usa KDE Plasma 6.7 o posterior, o GNOME 46 o posterior, en una sesión Wayland.").into())
}

/// Passo a passo da Depuração USB com os nomes que cada marca usa nos menus.
fn passos(f: &Fase) -> Vec<&'static str> {
    match f {
        Fase::SemDepuracao(Marca::Samsung) => vec![
            t("Abra Configurações > Sobre o telefone > Informações do software", "Open Settings > About phone > Software information", "Abre Ajustes > Acerca del teléfono > Información de software"),
            t("Toque 7 vezes em Número de compilação", "Tap Build number 7 times", "Toca 7 veces Número de compilación"),
            t("Volte, abra Opções do desenvolvedor e ligue a Depuração USB", "Go back, open Developer options and turn on USB debugging", "Vuelve, abre Opciones de desarrollador y activa Depuración USB"),
        ],
        Fase::SemDepuracao(Marca::Xiaomi) => vec![
            t("Abra Configurações > Sobre o telefone", "Open Settings > About phone", "Abre Ajustes > Sobre el teléfono"),
            t("Toque 7 vezes na versão do sistema (HyperOS ou MIUI)", "Tap the system version (HyperOS or MIUI) 7 times", "Toca 7 veces la versión del sistema (HyperOS o MIUI)"),
            t("Em Opções do desenvolvedor, ligue Depuração USB e Instalar via USB", "In Developer options, turn on USB debugging and Install via USB", "En Opciones de desarrollador, activa Depuración USB e Instalar vía USB"),
        ],
        Fase::SemDepuracao(Marca::Outra) => vec![
            t("Abra Configurações > Sobre o telefone", "Open Settings > About phone", "Abre Ajustes > Información del teléfono"),
            t("Toque 7 vezes em Número da versão", "Tap Build number 7 times", "Toca 7 veces Número de compilación"),
            t("Em Sistema > Opções do desenvolvedor, ligue a Depuração USB", "In System > Developer options, turn on USB debugging", "En Sistema > Opciones de desarrollador, activa Depuración USB"),
        ],
        _ => Vec::new(),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) { self.desenhar(ui); }
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { FUNDO.to_normalized_gamma_f32() }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.mandar(Ordem::Parar);
        // Tempo para a tela virtual sair com calma; se não der, o driver a remove sozinho.
        for _ in 0..20 {
            if !matches!(self.gerente.painel().fase, Fase::Transmitindo | Fase::Conectando | Fase::Confirmar) { break; }
            std::thread::sleep(Duration::from_millis(50));
        }
        crate::adb::desligar();
    }
}

pub fn abrir() -> eframe::Result {
    let janela = egui::ViewportBuilder::default().with_title("Sidespan").with_inner_size(TAMANHO).with_min_inner_size([820.0, 560.0]);
    eframe::run_native("Sidespan", eframe::NativeOptions { viewport: janela, ..Default::default() }, Box::new(|cc| Ok(Box::new(App::nova(cc)))))
}
