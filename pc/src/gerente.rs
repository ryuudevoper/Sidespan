//! Acompanha o cabo e cuida do celular inteiro: identifica, prepara, pede confirmação e transmite.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(windows)]
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
#[cfg(windows)]
use windows::core::w;

use crate::adb::{self, Aparelho, Dispositivo};
use crate::ajustes::{Ajustes, Memoria};
use crate::idioma::t;
use crate::transmissao::{self, Controle, Fim, Medidas, Tela};

pub const PACOTE: &str = "vip.nyxz.sidespan";
/// Precisa ser igual ao versionCode do componente Android.
pub const VERSAO_APP: u32 = 2;
/// Android 9: o mais antigo que o componente aceita.
const SDK_MINIMO: u32 = 28;
/// O componente do celular vai dentro do programa; ninguém precisa baixar nada à parte.
static APK: &[u8] = include_bytes!("../recursos/sidespan.apk");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marca { Samsung, Xiaomi, Outra }

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Fase {
    #[default]
    Iniciando,
    SemDriver,
    SemCelular,
    /// O Windows vê o celular, mas a Depuração USB está desligada.
    SemDepuracao(Marca),
    NaoAutorizado,
    Pronto,
    /// Enviando o componente para o celular.
    Preparando,
    Conectando,
    /// A pergunta está na tela do celular.
    Confirmar,
    Transmitindo,
    Erro(String),
}

#[derive(Clone, Debug, Default)]
pub struct Painel { pub fase: Fase, pub aparelhos: Vec<Dispositivo>, pub escolhido: Option<String>, pub tela: Option<Tela>, pub medidas: Medidas }

impl Painel {
    pub fn atual(&self) -> Option<&Dispositivo> { self.aparelhos.iter().find(|a| Some(&a.serie) == self.escolhido.as_ref()) }
}

pub enum Ordem { Escolher(String), Usar, Parar, Remover, Ajustar(Ajustes) }

enum Aviso { Ordem(Ordem), Aparelhos(Vec<Aparelho>), AdbCaiu(String), Removeu(Result<(), String>), Acabou(Fim) }

#[derive(Clone)]
pub struct Gerente { fila: Sender<Aviso>, painel: Arc<Mutex<Painel>> }

impl Gerente {
    pub fn iniciar(ajustes: Ajustes, repintar: impl Fn() + Send + Sync + 'static) -> Gerente {
        let (fila, recebe) = channel();
        let g = Gerente { fila: fila.clone(), painel: Default::default() };
        let (painel, repintar) = (g.painel.clone(), Arc::new(repintar) as Arc<dyn Fn() + Send + Sync>);
        let f = fila.clone();
        std::thread::spawn(move || loop {
            let f2 = f.clone();
            let r = adb::acompanhar(move |l| { let _ = f2.send(Aviso::Aparelhos(l)); });
            if f.send(Aviso::AdbCaiu(r.err().map(|e| e.to_string()).unwrap_or_default())).is_err() { return; }
            std::thread::sleep(Duration::from_secs(1));
        });
        std::thread::spawn(move || Laco { fila, painel, repintar, ajustes, memoria: Memoria::ler(), pausado: false, ativa: None, esquecido: 0 }.rodar(recebe));
        g
    }
    pub fn mandar(&self, o: Ordem) { let _ = self.fila.send(Aviso::Ordem(o)); }
    pub fn painel(&self) -> Painel { self.painel.lock().unwrap().clone() }
}

struct Laco {
    fila: Sender<Aviso>,
    painel: Arc<Mutex<Painel>>,
    repintar: Arc<dyn Fn() + Send + Sync>,
    ajustes: Ajustes,
    memoria: Memoria,
    /// O usuário parou por vontade própria: não recomeça sozinho até plugar de novo.
    pausado: bool,
    ativa: Option<Arc<Controle>>,
    /// Verificações seguidas em que o Windows vê a depuração do celular, mas o ADB não.
    esquecido: u32,
}

impl Laco {
    fn mudar(&self, f: impl FnOnce(&mut Painel)) {
        f(&mut self.painel.lock().unwrap());
        (self.repintar)();
    }
    fn fase(&self, f: Fase) { self.mudar(|p| p.fase = f) }
    fn fase_atual(&self) -> Fase { self.painel.lock().unwrap().fase.clone() }
    fn atual(&self) -> Option<Dispositivo> { self.painel.lock().unwrap().atual().cloned() }

    fn rodar(mut self, recebe: Receiver<Aviso>) {
        loop {
            let aviso = match recebe.recv_timeout(Duration::from_secs(2)) {
                Ok(a) => a,
                Err(RecvTimeoutError::Timeout) => { self.conferir(); continue }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            match aviso {
                Aviso::Aparelhos(l) => self.aparelhos(l),
                Aviso::AdbCaiu(e) => {
                    self.mudar(|p| { p.aparelhos.clear(); p.escolhido = None; });
                    if self.ativa.is_none() { self.fase(if self.esquecido > 0 || e.is_empty() { sem_adb() } else { Fase::Erro(e) }); }
                }
                Aviso::Ordem(Ordem::Escolher(s)) => if self.ativa.is_none() {
                    self.mudar(|p| p.escolhido = Some(s));
                    self.descansar();
                },
                Aviso::Ordem(Ordem::Ajustar(a)) => {
                    if let Some(c) = &self.ativa { *c.ajustes.lock().unwrap() = a.clone(); }
                    self.ajustes = a;
                }
                Aviso::Ordem(Ordem::Parar) => {
                    self.pausado = true;
                    if let Some(c) = &self.ativa { c.parar.store(true, Relaxed); }
                }
                Aviso::Ordem(Ordem::Usar) => {
                    self.pausado = false;
                    if self.ativa.is_none() { self.usar(); }
                }
                Aviso::Ordem(Ordem::Remover) => self.remover(),
                Aviso::Removeu(r) => {
                    self.reler();
                    match r { Ok(()) => self.descansar(), Err(e) => self.fase(Fase::Erro(e)) }
                }
                Aviso::Acabou(f) => self.acabou(f),
            }
        }
    }

    /// Sem aviso do ADB, o que pode mudar é o cabo entrar, a depuração ser ligada ou o driver ser instalado.
    fn conferir(&mut self) {
        let fase = self.fase_atual();
        if self.ativa.is_some() { return; }
        if fase == Fase::SemDriver && crate::tela_virtual::driver_instalado() { return self.descansar(); }
        if self.atual().is_some() || !matches!(fase, Fase::SemCelular | Fase::SemDepuracao(_) | Fase::Iniciando) { return; }
        let f = sem_adb();
        self.esquecido = if f == Fase::Iniciando { self.esquecido + 1 } else { 0 };
        // Uns 4 segundos de paciência; depois disso o ADB se perdeu e precisa recomeçar.
        // A cada 30 segundos, no máximo, para nunca virar um ciclo.
        if self.esquecido % 15 == 2 { adb::reiniciar(); }
        if f != fase { self.fase(f); }
    }

    fn aparelhos(&mut self, l: Vec<Aparelho>) {
        let (antes, escolhido) = { let p = self.painel.lock().unwrap(); (p.aparelhos.clone(), p.escolhido.clone()) };
        let agora: Vec<Dispositivo> = l.iter().filter(|a| a.estado == "device").filter_map(|a| {
            antes.iter().find(|d| d.serie == a.serie).cloned().or_else(|| adb::identificar(&a.serie, PACOTE).ok())
        }).collect();
        let novos: Vec<String> = agora.iter().filter(|a| !antes.iter().any(|d| d.serie == a.serie)).map(|a| a.serie.clone()).collect();
        // Mantém a escolha da pessoa; sem ela, prefere um aparelho já conhecido.
        let escolha = escolhido.filter(|s| agora.iter().any(|a| a.serie == *s))
            .or_else(|| agora.iter().find(|a| self.memoria.aparelhos.contains(&a.serie)).or(agora.first()).map(|a| a.serie.clone()));
        let vazio = agora.is_empty();
        self.mudar(|p| { p.aparelhos = agora; p.escolhido = escolha.clone(); });
        // Quem percebe o cabo saindo durante o uso é a própria transmissão.
        if self.ativa.is_some() { return; }
        if vazio { return self.fase(if l.is_empty() { sem_adb() } else { Fase::NaoAutorizado }); }
        self.esquecido = 0;
        let chegou = escolha.filter(|s| novos.contains(s));
        if chegou.is_some() { self.pausado = false; }
        // Sozinho, só com quem já foi usado antes: um celular novo sempre espera o clique.
        match chegou {
            Some(s) if self.ajustes.automatico && self.memoria.aparelhos.contains(&s) => self.usar(),
            _ => self.descansar(),
        }
    }

    /// Fase de repouso, conforme o que há no cabo.
    fn descansar(&self) {
        self.fase(match self.atual() {
            None => sem_adb(),
            Some(_) if !crate::tela_virtual::driver_instalado() => Fase::SemDriver,
            Some(_) => Fase::Pronto,
        });
    }

    fn reler(&self) {
        let Some(d) = self.atual() else { return };
        if let Ok(n) = adb::identificar(&d.serie, PACOTE) {
            self.mudar(|p| if let Some(a) = p.aparelhos.iter_mut().find(|a| a.serie == n.serie) { *a = n; });
        }
    }

    fn remover(&mut self) {
        let Some(d) = self.atual().filter(|_| self.ativa.is_none()) else { return };
        self.memoria.esquecer(&d.serie);
        let fila = self.fila.clone();
        std::thread::spawn(move || {
            let r = adb::comando(&d.serie, &format!("pm uninstall {PACOTE}"));
            let _ = fila.send(Aviso::Removeu(match r { Ok(t) if t.contains("Success") => Ok(()), Ok(t) => Err(t), Err(e) => Err(e.to_string()) }));
        });
    }

    fn usar(&mut self) {
        let Some(d) = self.atual() else { return self.descansar() };
        if !crate::tela_virtual::driver_instalado() { return self.fase(Fase::SemDriver); }
        if d.sdk < SDK_MINIMO {
            return self.fase(Fase::Erro(t("Este aparelho é antigo demais. O Sidespan precisa do Android 9 ou mais novo.", "This device is too old. Sidespan needs Android 9 or newer.", "Este dispositivo es demasiado antiguo. Sidespan necesita Android 9 o posterior.").into()));
        }
        self.fase(Fase::Conectando);
        let avisar = |p: &Arc<Mutex<Painel>>, r: &Arc<dyn Fn() + Send + Sync>| { let (p, r) = (p.clone(), r.clone()); move |f: &dyn Fn(&mut Painel)| { f(&mut p.lock().unwrap()); r(); } };
        let (a1, a2, a3, a4) = (avisar(&self.painel, &self.repintar), avisar(&self.painel, &self.repintar), avisar(&self.painel, &self.repintar), avisar(&self.painel, &self.repintar));
        let ctl = Arc::new(Controle {
            parar: AtomicBool::new(false),
            ajustes: Mutex::new(self.ajustes.clone()),
            pc: (self.memoria.pc, nome_pc()),
            avisa_espera: Box::new(move || a1(&|p| p.fase = Fase::Confirmar)),
            avisa_tela: Box::new(move |t| a2(&|p| { p.tela = Some(t); p.fase = Fase::Transmitindo; })),
            avisa_medidas: Box::new(move |m| a3(&|p| p.medidas = m)),
        });
        self.ativa = Some(ctl.clone());
        let fila = self.fila.clone();
        std::thread::spawn(move || {
            #[cfg(windows)]
            unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
            let fim = (|| {
                if d.versao_app.is_none_or(|v| v < VERSAO_APP) {
                    a4(&|p| p.fase = Fase::Preparando);
                    adb::instalar(&d.serie, PACOTE, APK).map_err(|e| Fim::Falhou(explicar(&e.to_string())))?;
                    a4(&|p| p.fase = Fase::Conectando);
                }
                Ok(transmissao::rodar(conectar(&d.serie, &ctl)?, &ctl))
            })().unwrap_or_else(|f| f);
            let _ = fila.send(Aviso::Acabou(fim));
        });
    }

    fn acabou(&mut self, f: Fim) {
        self.ativa = None;
        let usou = self.painel.lock().unwrap().tela.is_some();
        self.mudar(|p| (p.tela, p.medidas) = (None, Medidas::default()));
        if let (true, Some(d)) = (usou, self.atual()) { self.memoria.lembrar(&d.serie); }
        self.reler();
        match f {
            Fim::Parado | Fim::FechadoNoCelular => { self.pausado = true; self.descansar(); }
            Fim::Recusado => { self.pausado = true; self.fase(Fase::Erro(t("O pedido foi recusado no celular.", "The request was declined on the phone.", "La solicitud fue rechazada en el móvil.").into())); }
            Fim::CaboSaiu => {
                // Se o celular continua no cabo, foi só o app dele que fechou: não insiste.
                std::thread::sleep(Duration::from_millis(1200));
                let ainda = self.atual().is_some_and(|d| adb::comando(&d.serie, "echo ok").is_ok_and(|t| t == "ok"));
                if ainda { self.pausado = true; } else { self.mudar(|p| { p.aparelhos.clear(); p.escolhido = None; }); }
                self.descansar();
            }
            Fim::Falhou(e) => { self.pausado = true; self.fase(Fase::Erro(e)); }
        }
    }
}

/// Traduz os motivos de recusa mais comuns do Android em algo que dá para resolver.
fn explicar(e: &str) -> String {
    if e.contains("USER_RESTRICTED") {
        t("O celular bloqueou a preparação. Em Opções do desenvolvedor, ligue também \"Instalar via USB\".", "The phone blocked the setup. In Developer options, also turn on \"Install via USB\".", "El móvil bloqueó la preparación. En Opciones de desarrollador, activa también \"Instalar vía USB\".").into()
    } else if e.contains("INSUFFICIENT_STORAGE") {
        t("O celular está sem espaço livre.", "The phone is out of storage.", "El móvil no tiene espacio libre.").into()
    } else if e.contains("VERIFICATION") || e.contains("ABORTED") {
        t("O celular recusou a preparação. Se ele mostrou um aviso, aceite e tente de novo.", "The phone refused the setup. If it showed a prompt, accept it and try again.", "El móvil rechazó la preparación. Si mostró un aviso, acéptalo e inténtalo de nuevo.").into()
    } else {
        format!("{} {e}", t("Não foi possível preparar o celular:", "The phone could not be set up:", "No se pudo preparar el móvil:"))
    }
}

fn conectar(serie: &str, ctl: &Controle) -> Result<std::net::TcpStream, Fim> {
    adb::comando(serie, &format!("am start -n {PACOTE}/.TelaActivity")).map_err(|e| Fim::Falhou(e.to_string()))?;
    // O app leva um instante para abrir e começar a escutar.
    for _ in 0..50 {
        if ctl.parar.load(Relaxed) { return Err(Fim::Parado); }
        if let Ok(c) = adb::canal(serie, PACOTE) { return Ok(c); }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(Fim::Falhou(t("O celular não abriu a tela do Sidespan. Desbloqueie e tente de novo.", "The phone did not open the Sidespan screen. Unlock it and try again.", "El móvil no abrió la pantalla de Sidespan. Desbloquéalo e inténtalo de nuevo.").into()))
}

#[cfg(windows)]
fn nome_pc() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows".into())
}

#[cfg(target_os = "linux")]
fn nome_pc() -> String {
    std::env::var("HOSTNAME").ok().filter(|s| !s.is_empty())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "Linux".into())
}

/// Sem ADB: descobre se há um celular no USB (depuração desligada) ou nada (sem cabo, ou cabo só de carga).
#[cfg(windows)]
fn sem_adb() -> Fase {
    const MARCAS: [(&str, Marca); 10] = [
        ("VID_04E8", Marca::Samsung), ("VID_2717", Marca::Xiaomi), ("VID_18D1", Marca::Outra), ("VID_22B8", Marca::Outra), ("VID_12D1", Marca::Outra),
        ("VID_1004", Marca::Outra), ("VID_2A70", Marca::Outra), ("VID_22D9", Marca::Outra), ("VID_2D95", Marca::Outra), ("VID_0FCE", Marca::Outra),
    ];
    if crate::tela_virtual::depuracao_no_cabo() { return Fase::Iniciando; }
    unsafe {
        let mut n = 0;
        let filtro = CM_GETIDLIST_FILTER_CLASS | CM_GETIDLIST_FILTER_PRESENT;
        // Classe WPD: é como o Windows cataloga celulares, e deixa de fora SSDs e monitores da mesma marca.
        let classe = w!("{eec5ad98-8080-425f-922a-dabf3de3f69a}");
        if CM_Get_Device_ID_List_SizeW(&mut n, classe, filtro) != CR_SUCCESS || n < 2 { return Fase::SemCelular; }
        let mut b = vec![0u16; n as usize];
        if CM_Get_Device_ID_ListW(classe, &mut b, filtro) != CR_SUCCESS { return Fase::SemCelular; }
        let ids = String::from_utf16_lossy(&b).to_uppercase();
        MARCAS.iter().find(|(m, _)| ids.contains(m)).map_or(Fase::SemCelular, |(_, m)| Fase::SemDepuracao(*m))
    }
}

/// Sem ADB: procura um celular das mesmas marcas nas interfaces USB do sistema.
#[cfg(target_os = "linux")]
fn sem_adb() -> Fase {
    const MARCAS: [(&str, Marca); 10] = [
        ("VID_04E8", Marca::Samsung), ("VID_2717", Marca::Xiaomi), ("VID_18D1", Marca::Outra), ("VID_22B8", Marca::Outra), ("VID_12D1", Marca::Outra),
        ("VID_1004", Marca::Outra), ("VID_2A70", Marca::Outra), ("VID_22D9", Marca::Outra), ("VID_2D95", Marca::Outra), ("VID_0FCE", Marca::Outra),
    ];
    if crate::tela_virtual::depuracao_no_cabo() { return Fase::Iniciando; }
    let Ok(pasta) = std::fs::read_dir("/sys/bus/usb/devices") else { return Fase::SemCelular };
    for entrada in pasta.flatten() {
        let Ok(vid) = std::fs::read_to_string(entrada.path().join("idVendor")) else { continue };
        let id = format!("VID_{}", vid.trim().to_uppercase());
        if let Some((_, marca)) = MARCAS.iter().find(|(m, _)| *m == id) {
            return Fase::SemDepuracao(*marca);
        }
    }
    Fase::SemCelular
}
