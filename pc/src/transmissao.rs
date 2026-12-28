//! Uma transmissão: do celular pronto até alguém parar ou o cabo sair.

use std::collections::VecDeque;
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::ajustes::{Ajustes, Resolucao};
use crate::captura::{Captura, Quadro};
use crate::codificador::{self, Codec, Codificador, Config};
use crate::idioma::t;
use crate::gpu::{Conversor, Gpu};
use crate::protocolo::{self as p, Dedo, Ola};
use crate::relogio::agora;
use crate::tela_virtual::TelaVirtual;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Medidas { pub fps: u32, pub atraso_ms: f32, pub mbps: f32, pub pulados: u32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tela { pub tamanho: (u32, u32), pub fps: u32, pub exata: bool, pub nativa: (u32, u32), pub hz_celular: u32 }

#[derive(Debug, PartialEq)]
pub enum Fim { Parado, Recusado, FechadoNoCelular, CaboSaiu, Falhou(String) }

/// O que a transmissão compartilha com quem a comanda.
pub struct Controle {
    pub parar: AtomicBool,
    pub ajustes: Mutex<Ajustes>,
    /// Identidade deste PC para o celular reconhecer, e o nome mostrado na pergunta.
    pub pc: (u128, String),
    pub avisa_espera: Box<dyn Fn() + Send + Sync>,
    pub avisa_tela: Box<dyn Fn(Tela) + Send + Sync>,
    pub avisa_medidas: Box<dyn Fn(Medidas) + Send + Sync>,
}

/// Estado vivo do cabo, atualizado pelo fio que escuta o celular.
#[derive(Default)]
struct Cabo {
    /// Instante de captura de cada quadro enviado e ainda não mostrado.
    voando: Mutex<VecDeque<i64>>,
    pede_chave: AtomicBool,
    fechou: AtomicBool,
    caiu: AtomicBool,
    mostrados: AtomicU64,
    atraso: AtomicU64,
    bytes: AtomicU64,
}

impl Cabo {
    fn mostrou(&self, tempo: i64) {
        let mut v = self.voando.lock().unwrap();
        while v.front().is_some_and(|t| *t <= tempo) { v.pop_front(); }
        drop(v);
        self.mostrados.fetch_add(1, Relaxed);
        self.atraso.fetch_add((agora() - tempo).max(0) as u64, Relaxed);
    }
}

pub fn rodar(cano: TcpStream, ctl: &Controle) -> Fim {
    match conduzir(&cano, ctl) {
        Ok(f) => { let _ = cano.shutdown(Shutdown::Both); f }
        Err(e) => { let _ = cano.shutdown(Shutdown::Both); Fim::Falhou(e) }
    }
}

fn conduzir(cano: &TcpStream, ctl: &Controle) -> Result<Fim, String> {
    let copia = || cano.try_clone().map_err(|e| e.to_string());
    let mut leitura = copia()?;
    let _ = leitura.set_read_timeout(Some(Duration::from_secs(5)));
    let ola = p::ler(&mut leitura).ok().filter(|m| m.tipo == p::OLA).and_then(|m| Ola::de(&m.corpo)).ok_or(t("O celular não respondeu. Desbloqueie a tela e tente de novo.", "The phone did not respond. Unlock it and try again.", "El móvil no respondió. Desbloquéalo e inténtalo de nuevo."))?;
    if ola.versao != p::VERSAO { return Err(t("O celular está com outra versão do Sidespan. Tente de novo para atualizar.", "The phone has a different Sidespan version. Try again to update it.", "El móvil tiene otra versión de Sidespan. Inténtalo de nuevo para actualizarla.").into()); }
    let mut pedido = ctl.pc.0.to_be_bytes().to_vec();
    pedido.extend(ctl.pc.1.as_bytes());
    p::escrever(&mut &*cano, p::PEDIDO, 0, 0, &pedido).map_err(|e| e.to_string())?;
    if let Some(f) = esperar_resposta(&mut leitura, ctl)? { return Ok(f); }
    let _ = leitura.set_read_timeout(None);

    #[cfg(windows)]
    let _pontual = crate::relogio::Pontual::ligar();
    let gpu = Gpu::abrir().map_err(erro_placa)?;
    #[cfg(target_os = "linux")]
    let mut orientacao = ctl.ajustes.lock().unwrap().em_pe;
    #[cfg(target_os = "linux")]
    let mut tela = Some(TelaVirtual::criar(gpu.luid, crate::tela_virtual::tamanho_desejado(orientacao))?);
    #[cfg(windows)]
    let tela = TelaVirtual::criar(gpu.luid)?;
    let cabo = Arc::new(Cabo::default());
    let toques: Arc<Mutex<Option<Sender<Vec<Dedo>>>>> = Default::default();
    let ouvinte = {
        let (cabo, toques) = (cabo.clone(), toques.clone());
        std::thread::spawn(move || escutar(leitura, &cabo, &toques))
    };

    let fim = (|| loop {
        let aj = ctl.ajustes.lock().unwrap().clone();
        #[cfg(target_os = "linux")]
        if aj.em_pe != orientacao {
            *toques.lock().unwrap() = None;
            tela = None;
            orientacao = aj.em_pe;
            tela = Some(TelaVirtual::criar(gpu.luid, crate::tela_virtual::tamanho_desejado(orientacao))?);
        }
        #[cfg(target_os = "linux")]
        let tela = tela.as_ref().unwrap();
        #[cfg(windows)]
        let tela = &tela;
        if let Some(f) = trecho(cano, ctl, &gpu, tela, &ola, &aj, &cabo, &toques)? { return Ok(f); }
    })();
    let _ = cano.shutdown(Shutdown::Both);
    *toques.lock().unwrap() = None;
    let _ = ouvinte.join();
    fim
}

/// Espera a pessoa responder no celular. `None` = permitiu.
fn esperar_resposta(s: &mut TcpStream, ctl: &Controle) -> Result<Option<Fim>, String> {
    let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
    let (inicio, mut avisou) = (Instant::now(), false);
    while inicio.elapsed() < Duration::from_secs(120) {
        if ctl.parar.load(Relaxed) { return Ok(Some(Fim::Parado)); }
        match s.peek(&mut [0]) {
            // O app fechou sem responder: vale como recusa.
            Ok(0) => return Ok(Some(Fim::Recusado)),
            Ok(_) => {
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                let m = p::ler(s).map_err(|e| e.to_string())?;
                let _ = s.set_read_timeout(Some(Duration::from_millis(250)));
                match m.tipo {
                    p::RESPOSTA => return Ok((m.corpo.first() != Some(&1)).then_some(Fim::Recusado)),
                    p::FECHAR => return Ok(Some(Fim::Recusado)),
                    _ => {}
                }
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                // Um PC já permitido recebe a resposta na hora; só avisa quando a pergunta apareceu de fato.
                if !avisou { avisou = true; (ctl.avisa_espera)(); }
            }
            Err(_) => return Ok(Some(Fim::CaboSaiu)),
        }
    }
    Err(t("Ninguém confirmou no celular a tempo.", "Nobody confirmed on the phone in time.", "Nadie confirmó en el móvil a tiempo.").into())
}

fn escutar(mut s: TcpStream, cabo: &Cabo, toques: &Mutex<Option<Sender<Vec<Dedo>>>>) {
    let r: io::Result<()> = (|| loop {
        let m = p::ler(&mut s)?;
        match m.tipo {
            p::MOSTRADO => cabo.mostrou(m.tempo),
            p::PEDE_CHAVE => cabo.pede_chave.store(true, Relaxed),
            p::FECHAR => cabo.fechou.store(true, Relaxed),
            p::TOQUE => if let Some(t) = &*toques.lock().unwrap() { let _ = t.send(p::dedos(&m.corpo)); },
            _ => {}
        }
    })();
    let _ = r;
    cabo.caiu.store(true, Relaxed);
}

/// Transmite com uma configuração fixa. `None` = algo mudou e o trecho deve ser remontado.
#[allow(clippy::too_many_arguments)]
fn trecho(cano: &TcpStream, ctl: &Controle, gpu: &Gpu, tela: &TelaVirtual, ola: &Ola, aj: &Ajustes, cabo: &Arc<Cabo>, toques: &Mutex<Option<Sender<Vec<Dedo>>>>) -> Result<Option<Fim>, String> {
    let exata = (ola.largura.max(ola.altura) & !1, ola.largura.min(ola.altura) & !1);
    let pedido = match aj.resolucao { Resolucao::Exata => exata, Resolucao::FullHd => (1920, 1080), Resolucao::Hd => (1280, 720) };
    let fps = aj.fps.min(ola.hz.max(30));
    let tam = tela.configurar(pedido, fps, aj.em_pe, aj.lugar)?;
    #[cfg(target_os = "linux")]
    let monitor = tela.monitor().ok_or(t("A tela virtual sumiu.", "The virtual display is gone.", "La pantalla virtual desapareció."))?;
    // H.265 é mais nítido e mais rápido; o H.264 cobre placas e celulares antigos.
    let codec = if ola.h265 && codificador::existe(gpu, Codec::H265) { Codec::H265 } else { Codec::H264 };

    #[cfg(windows)]
    let (cap, area) = capturar(gpu, tela, fps)?;
    #[cfg(target_os = "linux")]
    let cap = Captura::abrir(gpu, monitor, fps).map_err(erro_placa)?;
    let mut conv = Conversor::novo(gpu, cap.tamanho, tam, fps).map_err(erro_placa)?;
    p::escrever(&mut &*cano, p::CONFIG, 0, agora(), &p::config(codec == Codec::H265, tam, fps, aj.toque)).map_err(|e| e.to_string())?;
    (ctl.avisa_tela)(Tela { tamanho: tam, fps, exata: tam.0.max(tam.1) == exata.0 && tam.0.min(tam.1) == exata.1, nativa: exata, hz_celular: ola.hz });

    let alvo = aj.kbps(tam);
    let mut kbps = alvo;
    let (saida, c) = (cano.try_clone().map_err(|e| e.to_string())?, cabo.clone());
    #[allow(unused_mut)]
    let mut cod = Codificador::novo(gpu, &Config { codec, tamanho: tam, fps, kbps }, move |q| {
        c.bytes.fetch_add(q.dados.len() as u64, Relaxed);
        if p::escrever(&mut &saida, p::VIDEO, if q.chave { p::MARCA_CHAVE } else { 0 }, q.tempo, &q.dados).is_err() { c.caiu.store(true, Relaxed); }
    }).map_err(erro_placa)?;

    *toques.lock().unwrap() = aj.toque.then(|| {
        let (envia, recebe) = channel();
        #[cfg(windows)]
        std::thread::spawn(move || crate::toque::atender(recebe, area));
        #[cfg(target_os = "linux")]
        {
            let portal = tela.portal.clone();
            std::thread::spawn(move || crate::toque::atender(recebe, portal));
        }
        envia
    });
    cabo.voando.lock().unwrap().clear();
    cabo.pede_chave.store(true, Relaxed);

    // Cerca de 80 ms de quadros no caminho. Acima disso o cabo não está dando conta: pular um quadro
    // aqui, antes de comprimir, mantém a resposta rápida e nunca estraga a imagem.
    let max_voando = (fps as usize * 80 / 1000).max(3);
    let ritmo = 10_000_000 / fps as i64;
    let (mut vez, mut tempo, mut pendente, mut reforcos) = (0i64, agora(), true, 0u32);
    let (mut janela, mut pulados, mut bons) = (Instant::now(), 0u32, 0u32);

    loop {
        if ctl.parar.load(Relaxed) { return Ok(Some(Fim::Parado)); }
        if cabo.fechou.load(Relaxed) { return Ok(Some(Fim::FechadoNoCelular)); }
        if cabo.caiu.load(Relaxed) { return Ok(Some(Fim::CaboSaiu)); }

        // Com um quadro na mão, só espera a vez dele; se chegar outro antes, vai o mais novo.
        let prazo = if pendente { Duration::from_nanos((vez - agora()).clamp(0, ritmo) as u64 * 100) } else { Duration::from_millis(100) };
        match cap.esperar(prazo).map_err(erro_placa)? {
            Quadro::Novo { tempo: novo } => { (tempo, pendente, reforcos) = (novo, true, 0); }
            // Tela parada: alguns reenvios fazem o texto chegar à nitidez máxima, depois silêncio total.
            Quadro::Parado if !pendente && reforcos < 6 => { (tempo, pendente, reforcos) = (agora(), true, reforcos + 1); }
            Quadro::Parado => {}
            Quadro::Mudou => return Ok(None),
        }
        if cabo.pede_chave.load(Relaxed) && !pendente { (tempo, pendente) = (agora(), true); }

        if pendente && agora() >= vez {
            let (cheio, velho) = {
                let v = cabo.voando.lock().unwrap();
                (v.len() >= max_voando, v.front().is_some_and(|t| agora() - t > 15_000_000))
            };
            if velho {
                // Um quadro sem resposta há 1,5 s se perdeu: recomeça com um quadro completo.
                cabo.voando.lock().unwrap().clear();
                cabo.pede_chave.store(true, Relaxed);
            } else if cheio {
                pulados += 1;
                // Espera curta para não girar em falso enquanto o cabo esvazia.
                std::thread::sleep(Duration::from_millis(2));
            } else {
                let chave = cabo.pede_chave.swap(false, Relaxed);
                let nv12 = conv.converter(&cap.textura).map_err(erro_placa)?;
                cabo.voando.lock().unwrap().push_back(tempo);
                if cod.enviar(&nv12, tempo, chave).map_err(erro_placa)? {
                    pendente = false;
                    // Mantém a cadência certa; depois de uma pausa, recomeça do agora em vez de correr atrás.
                    vez = (vez + ritmo).max(agora() - ritmo);
                } else {
                    cabo.voando.lock().unwrap().pop_back();
                    if chave { cabo.pede_chave.store(true, Relaxed); }
                    pulados += 1;
                }
            }
        }

        let passou = janela.elapsed();
        if passou >= Duration::from_secs(1) {
            let s = passou.as_secs_f32();
            let n = cabo.mostrados.swap(0, Relaxed);
            let at = cabo.atraso.swap(0, Relaxed);
            (ctl.avisa_medidas)(Medidas {
                fps: (n as f32 / s).round() as u32,
                atraso_ms: if n > 0 { at as f32 / n as f32 / 10_000.0 } else { 0.0 },
                mbps: cabo.bytes.swap(0, Relaxed) as f32 * 8.0 / 1e6 / s,
                pulados,
            });
            let nova = proxima_taxa(kbps, alvo, pulados, fps, &mut bons);
            if nova != kbps { kbps = nova; cod.taxa(kbps); }
            (janela, pulados) = (Instant::now(), 0);

            let novo = ctl.ajustes.lock().unwrap().clone();
            if novo != *aj { return Ok(None); }
        }
    }
}

/// Depois de mudar a tela virtual de lugar ou de tamanho, o Windows já mostra a área nova, mas a captura
/// leva até uns 300 ms para reconhecer o monitor. Ela só está pronta quando aceita abrir.
#[cfg(windows)]
fn capturar(gpu: &Gpu, tela: &TelaVirtual, fps: u32) -> Result<(Captura, windows::Win32::Foundation::RECT), String> {
    let inicio = Instant::now();
    loop {
        let (monitor, area) = tela.monitor().ok_or(t("A tela virtual sumiu.", "The virtual display is gone.", "La pantalla virtual desapareció."))?;
        match Captura::abrir(gpu, monitor, fps) {
            Ok(c) => return Ok((c, area)),
            Err(e) if e.code() == windows::Win32::Foundation::E_INVALIDARG && inicio.elapsed() < Duration::from_secs(4) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(erro_placa(e)),
        }
    }
}

/// Texto comum para falhas de captura, conversão, codificação e tela virtual.
fn erro_placa(e: impl std::fmt::Display) -> String {
    format!("{} {e}", t("A placa de vídeo recusou a operação:", "The graphics card refused the operation:", "La tarjeta gráfica rechazó la operación:"))
}

/// Cai rápido quando o cabo engasga e volta devagar quando ele se mantém bom.
fn proxima_taxa(kbps: u32, alvo: u32, pulados: u32, fps: u32, bons: &mut u32) -> u32 {
    if pulados > fps / 6 {
        *bons = 0;
        return (kbps * 3 / 4).max(3_000).min(alvo);
    }
    *bons += 1;
    if *bons >= 3 { (kbps * 23 / 20).min(alvo) } else { kbps }
}
