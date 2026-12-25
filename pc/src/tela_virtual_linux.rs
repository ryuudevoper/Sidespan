//! Monitor virtual no Linux pelo portal do desktop (xdg-desktop-portal).
//! Uma sessão de ScreenCast com fonte VIRTUAL cria a saída virtual e entrega o stream PipeWire;
//! a mesma sessão, aberta pelo RemoteDesktop, recebe os toques. Sem driver, sem root.

use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use futures_util::StreamExt;
use pipewire as pw;
use pw::spa;
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant as OwnedValue, Variant as Value};

use crate::ajustes::Lugar;
use crate::idioma::t;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Formato { Bgra, Bgrx, Rgba, Rgbx, Outro }

pub struct FrameAtual {
    pub bytes: Vec<u8>,
    pub seq: u64,
    pub tempo: i64,
    pub largura: u32,
    pub altura: u32,
    pub stride: usize,
    pub formato: Formato,
    pub fechou: bool,
}

/// Último quadro capturado do stream, compartilhado entre o fio do PipeWire e a transmissão.
pub struct Fonte {
    pub dados: Mutex<FrameAtual>,
    pub chegou: Condvar,
}

impl Fonte {
    fn nova() -> Fonte {
        Fonte {
            dados: Mutex::new(FrameAtual { bytes: Vec::new(), seq: 0, tempo: 0, largura: 0, altura: 0, stride: 0, formato: Formato::Outro, fechou: false }),
            chegou: Condvar::new(),
        }
    }
}

/// O que a captura recebe do monitor virtual.
pub type Monitor = Arc<Fonte>;

/// Sessão do portal: identifica a fonte do stream para a injeção de entrada e o fechamento.
pub struct Portal {
    conn: zbus::Connection,
    sessao: String,
    node: u32,
    pub tamanho: (u32, u32),
}

/// Tamanho do monitor virtual: retrato 1080x1920 em pé, paisagem 1920x1080 deitado.
pub fn tamanho_desejado(em_pe: bool) -> (u32, u32) {
    if em_pe { (1080, 1920) } else { (1920, 1080) }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().expect("runtime tokio"))
}

fn token(prefixo: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(1);
    format!("{prefixo}{}", N.fetch_add(1, Ordering::Relaxed))
}

fn caminho_request(conn: &zbus::Connection, token: &str) -> String {
    let s = conn.unique_name().unwrap().trim_start_matches(':').replace('.', "_");
    format!("/org/freedesktop/portal/desktop/request/{s}/{token}")
}

async fn proxy<'a>(conn: &'a zbus::Connection, iface: &'a str) -> zbus::Result<zbus::Proxy<'a>> {
    zbus::proxy::Builder::new(conn)
        .destination("org.freedesktop.portal.Desktop")
        .path("/org/freedesktop/portal/desktop")
        .interface(iface)
        .build()
        .await
}

async fn pedir(
    conn: &zbus::Connection,
    iface: &str,
    metodo: &str,
    sessao: Option<&str>,
    mut opcoes: HashMap<String, Value<'static>>,
) -> Result<(u32, HashMap<String, OwnedValue>), String> {
    let tk = token("tk");
    opcoes.insert("handle_token".into(), Value::from(tk.clone()));
    let caminho = caminho_request(conn, &tk);
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.portal.Request")
        .member("Response")
        .path(caminho.clone())
        .build()
        .map_err(|e| e.to_string())?;
    let mut sinais = zbus::MessageStream::for_match_rule(rule, conn, Some(std::num::NonZeroUsize::new(1).unwrap()))
        .await
        .map_err(|e| e.to_string())?;
    let p = proxy(conn, iface).await.map_err(|e| e.to_string())?;
    match (metodo, sessao) {
        ("Start", Some(s)) => {
            let obj = ObjectPath::try_from(s).map_err(|e| e.to_string())?;
            let _: OwnedObjectPath = p.call(metodo, &(obj, "", opcoes)).await.map_err(|e| e.to_string())?;
        }
        (_, Some(s)) => {
            let obj = ObjectPath::try_from(s).map_err(|e| e.to_string())?;
            let _: OwnedObjectPath = p.call(metodo, &(obj, opcoes)).await.map_err(|e| e.to_string())?;
        }
        _ => {
            let _: OwnedObjectPath = p.call(metodo, &(opcoes,)).await.map_err(|e| e.to_string())?;
        }
    }
    if let Some(msg) = sinais.next().await {
        let msg = msg.map_err(|e| e.to_string())?;
        let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
        return Ok((code, results));
    }
    Err("sem resposta do portal".into())
}

fn erro_portal() -> String {
    t("O portal do desktop não criou o monitor virtual.", "The desktop portal did not create the virtual monitor.", "El portal del escritorio no creó la pantalla virtual.").into()
}

struct NovaSessao {
    conn: zbus::Connection,
    sessao: String,
    node: u32,
    fd: OwnedFd,
    tamanho: (u32, u32),
}

async fn abrir_sessao() -> Result<NovaSessao, String> {
    let conn = zbus::Connection::session().await.map_err(|e| e.to_string())?;

    let mut o = HashMap::new();
    o.insert("session_handle_token".to_string(), Value::from(token("ss")));
    let (code, mut res) = pedir(&conn, "org.freedesktop.portal.RemoteDesktop", "CreateSession", None, o).await?;
    if code != 0 { return Err(erro_portal()); }
    let sessao = String::try_from(res.remove("session_handle").ok_or_else(erro_portal)?).map_err(|e| e.to_string())?;

    let mut o = HashMap::new();
    o.insert("types".to_string(), Value::from(2u32));
    o.insert("persist_mode".to_string(), Value::from(0u32));
    let (code, _) = pedir(&conn, "org.freedesktop.portal.RemoteDesktop", "SelectDevices", Some(&sessao), o).await?;
    if code != 0 { return Err(erro_portal()); }

    let mut o = HashMap::new();
    o.insert("types".to_string(), Value::from(4u32));
    o.insert("multiple".to_string(), Value::from(false));
    o.insert("cursor_mode".to_string(), Value::from(2u32));
    let (code, _) = pedir(&conn, "org.freedesktop.portal.ScreenCast", "SelectSources", Some(&sessao), o).await?;
    if code != 0 { return Err(erro_portal()); }

    let (code, mut res) = pedir(&conn, "org.freedesktop.portal.RemoteDesktop", "Start", Some(&sessao), HashMap::new()).await?;
    if code != 0 { return Err(erro_portal()); }

    let streams = res.remove("streams").ok_or_else(erro_portal)?;
    let lista: Vec<(u32, HashMap<String, OwnedValue>)> = Vec::try_from(streams).map_err(|e| e.to_string())?;
    let (node, props) = lista.into_iter().next().ok_or_else(erro_portal)?;
    let tamanho = props.get("size").cloned()
        .and_then(|v| <(i32, i32)>::try_from(v).ok())
        .map(|(w, h)| (w.max(0) as u32, h.max(0) as u32))
        .unwrap_or((0, 0));
    let sc = proxy(&conn, "org.freedesktop.portal.ScreenCast").await.map_err(|e| e.to_string())?;
    let obj = ObjectPath::try_from(sessao.as_str()).map_err(|e| e.to_string())?;
    let zfd: zbus::OwnedFd = sc.call("OpenPipeWireRemote", &(obj, HashMap::<String, Value>::new())).await.map_err(|e| e.to_string())?;
    Ok(NovaSessao { conn, sessao, node, fd: zfd.into(), tamanho })
}

fn fechar_sessao(conn: &zbus::Connection, sessao: &str) {
    runtime().block_on(async {
        let p: zbus::Proxy = match zbus::proxy::Builder::new(conn)
            .destination("org.freedesktop.portal.Desktop")
            .path(sessao.to_string())
            .interface("org.freedesktop.portal.Session")
            .build()
            .await
        { Ok(p) => p, Err(_) => return };
        let _: Result<(), _> = p.call("Close", &()).await;
    });
}

struct DadosPw {
    fonte: Arc<Fonte>,
    aviso: Option<SyncSender<Result<(u32, u32), String>>>,
}

fn quitar_pipewire(endereco: usize) {
    if endereco != 0 {
        unsafe {
            let ml = &*(endereco as *const pw::main_loop::MainLoop);
            ml.quit();
        }
    }
}

/// Copia o quadro do buffer do PipeWire: a memória já pode estar mapeada (MemPtr) ou vir num
/// fd de DmaBuf/MemFd, que é mapeado só durante a cópia.
fn copiar_quadro(d: &mut spa::buffer::Data, inicio: usize, tamanho: usize, destino: &mut Vec<u8>) -> bool {
    if destino.len() != tamanho { destino.resize(tamanho, 0); }
    if let Some(origem) = d.data() {
        let Some(faixa) = origem.get(inicio..inicio + tamanho) else { return false };
        destino.copy_from_slice(faixa);
        return true;
    }
    let fd = d.fd();
    if fd < 0 { return false; }
    let mut info: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut info) } != 0 { return false; }
    let len = info.st_size as usize;
    if len == 0 || inicio + tamanho > len { return false; }
    let mapa = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_SHARED, fd, 0) };
    if mapa == libc::MAP_FAILED { return false; }
    let fatia = unsafe { std::slice::from_raw_parts(mapa as *const u8, len) };
    destino.copy_from_slice(&fatia[inicio..inicio + tamanho]);
    unsafe { libc::munmap(mapa, len) };
    true
}

fn iniciar_captura(fd: OwnedFd, node: u32, tamanho: (u32, u32)) -> Result<(Arc<Fonte>, usize, std::thread::JoinHandle<()>), String> {
    let fonte = Arc::new(Fonte::nova());
    let (avisa, recebe) = sync_channel::<Result<(u32, u32), String>>(1);
    let (endereco_envia, endereco_recebe) = sync_channel::<usize>(1);
    let (pronta_envia, pronta_recebe) = sync_channel::<()>(1);
    let (fio, endereco) = {
        let fonte = fonte.clone();
        let fio = std::thread::spawn(move || {
            pw::init();
            let Ok(mainloop) = pw::main_loop::MainLoopBox::new(None) else {
                let _ = avisa.send(Err("O PipeWire não respondeu.".into()));
                return;
            };
            let endereco = mainloop.as_raw_ptr() as usize;
            let _ = endereco_envia.send(endereco);
            let _ = pronta_envia.send(());
            let Ok(context) = pw::context::ContextBox::new(mainloop.loop_(), None) else {
                let _ = avisa.send(Err("O PipeWire não respondeu.".into()));
                return;
            };
            let Ok(core) = context.connect_fd(fd, None) else {
                let _ = avisa.send(Err("O PipeWire não respondeu.".into()));
                return;
            };
            let Ok(stream) = pw::stream::StreamBox::new(
                &core,
                "sidespan",
                pw::properties::properties! {
                    *pw::keys::MEDIA_TYPE => "Video",
                    *pw::keys::MEDIA_CATEGORY => "Capture",
                    *pw::keys::MEDIA_ROLE => "Screen",
                    *pw::keys::CLIENT_NAME => "sidespan",
                },
            ) else {
                let _ = avisa.send(Err("O PipeWire não respondeu.".into()));
                return;
            };
            let dados = DadosPw { fonte: fonte.clone(), aviso: Some(avisa.clone()) };
            let listou = stream
                .add_local_listener_with_user_data(dados)
                .state_changed(|_, dados, _old, new| {
                    if matches!(new, pw::stream::StreamState::Error(_)) || matches!(new, pw::stream::StreamState::Unconnected) {
                        let mut f = dados.fonte.dados.lock().unwrap();
                        if f.largura > 0 {
                            f.fechou = true;
                            dados.fonte.chegou.notify_all();
                        }
                    }
                })
                .param_changed(|_stream, dados, id, param| {
                    let Some(param) = param else { return };
                    if id != spa::param::ParamType::Format.as_raw() { return; }
                    let Ok((mt, mst)) = spa::param::format_utils::parse_format(param) else { return };
                    if mt != spa::param::format::MediaType::Video || mst != spa::param::format::MediaSubtype::Raw { return; }
                    let mut fmt = spa::param::video::VideoInfoRaw::default();
                    if fmt.parse(param).is_err() { return; }
                    let s = fmt.size();
                    let formato = match fmt.format() {
                        spa::param::video::VideoFormat::BGRA => Formato::Bgra,
                        spa::param::video::VideoFormat::BGRx => Formato::Bgrx,
                        spa::param::video::VideoFormat::RGBA => Formato::Rgba,
                        spa::param::video::VideoFormat::RGBx => Formato::Rgbx,
                        _ => Formato::Outro,
                    };
                    {
                        let mut f = dados.fonte.dados.lock().unwrap();
                        f.largura = s.width;
                        f.altura = s.height;
                        f.formato = formato;
                    }
                    if let Some(aviso) = dados.aviso.take() {
                        let _ = aviso.send(Ok((s.width, s.height)));
                    }
                    dados.fonte.chegou.notify_all();
                })
                .process(|stream, dados| {
                    let Some(mut buffer) = stream.dequeue_buffer() else { return };
                    let datas = buffer.datas_mut();
                    let Some(d) = datas.first_mut() else { return };
                    let (inicio, tamanho, passo) = { let chunk = d.chunk(); (chunk.offset() as usize, chunk.size() as usize, chunk.stride()) };
                    if tamanho == 0 { return; }
                    let mut f = dados.fonte.dados.lock().unwrap();
                    if f.largura == 0 { return; }
                    if !copiar_quadro(d, inicio, tamanho, &mut f.bytes) { return; }
                    f.stride = if passo > 0 { passo as usize } else { f.largura as usize * 4 };
                    f.seq += 1;
                    f.tempo = crate::relogio::agora();
                    drop(f);
                    dados.fonte.chegou.notify_all();
                })
                .register();
            match listou {
                Ok(_listener) => {
                    use spa::pod::{Property, PropertyFlags, Value};
                    use spa::utils::{Id, Rectangle};
                    let (largura, altura) = tamanho;
                    let filtro = spa::pod::Object {
                        type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
                        id: spa::param::ParamType::EnumFormat.as_raw(),
                        properties: vec![
                            Property { key: 1, flags: PropertyFlags::empty(), value: Value::Id(Id(spa::param::format::MediaType::Video.as_raw())) },
                            Property { key: 2, flags: PropertyFlags::empty(), value: Value::Id(Id(spa::param::format::MediaSubtype::Raw.as_raw())) },
                            Property { key: 0x20001, flags: PropertyFlags::empty(), value: Value::Id(Id(spa::param::video::VideoFormat::BGRA.as_raw())) },
                            Property { key: 0x20003, flags: PropertyFlags::empty(), value: Value::Rectangle(Rectangle { width: largura, height: altura }) },
                        ],
                    };
                    let bytes_filtro = spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &spa::pod::Value::Object(filtro)).map(|v| v.0.into_inner()).unwrap_or_default();
                    let mut params: Vec<&spa::pod::Pod> = Vec::new();
                    if let Some(pod) = spa::pod::Pod::from_bytes(&bytes_filtro) { params.push(pod); }
                    if let Err(e) = stream.connect(
                        spa::utils::Direction::Input,
                        Some(node),
                        pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS,
                        &mut params,
                    ) {
                        let _ = avisa.send(Err(format!("O PipeWire recusou o stream: {e}")));
                        return;
                    }
                    mainloop.run()
                }
                Err(e) => {
                    let _ = avisa.send(Err(format!("O PipeWire recusou o stream: {e}")));
                }
            }
        });
        let endereco = endereco_recebe.recv_timeout(Duration::from_secs(3)).unwrap_or(0);
        let _ = pronta_recebe.recv_timeout(Duration::from_secs(1));
        (fio, endereco)
    };
    let _ = node;

    match recebe.recv_timeout(Duration::from_secs(8)) {
        Ok(Ok(_)) => Ok((fonte, endereco, fio)),
        Ok(Err(e)) => { quitar_pipewire(endereco); let _ = fio.join(); Err(e) }
        Err(_) => { quitar_pipewire(endereco); let _ = fio.join(); Err(t("O monitor virtual não começou a enviar imagem a tempo.", "The virtual monitor did not start sending a picture in time.", "La pantalla virtual no empezó a enviar imagen a tiempo.").into()) }
    }
}

pub struct TelaVirtual {
    pub fonte: Arc<Fonte>,
    pub portal: Arc<Portal>,
    pub tamanho: (u32, u32),
    endereco: usize,
    fio: Option<std::thread::JoinHandle<()>>,
}

impl TelaVirtual {
    pub fn criar(_placa: (), desejado: (u32, u32)) -> Result<TelaVirtual, String> {
        let sessao = runtime().block_on(abrir_sessao())?;
        let (fonte, endereco, fio) = match iniciar_captura(sessao.fd, sessao.node, desejado) {
            Ok(r) => r,
            Err(e) => { fechar_sessao(&sessao.conn, &sessao.sessao); return Err(e); }
        };
        let negociado = { let f = fonte.dados.lock().unwrap(); (f.largura, f.altura) };
        let tamanho = if negociado.0 > 0 && negociado.1 > 0 { negociado } else { sessao.tamanho };
        let portal = Arc::new(Portal { conn: sessao.conn, sessao: sessao.sessao, node: sessao.node, tamanho });
        Ok(TelaVirtual { fonte, portal, tamanho, endereco, fio: Some(fio) })
    }

    /// No Linux o tamanho e o lugar do monitor virtual são do gerenciador de telas do desktop.
    pub fn configurar(&self, _pedido: (u32, u32), _fps: u32, _em_pe: bool, _lugar: Lugar) -> Result<(u32, u32), String> {
        Ok(self.tamanho)
    }

    pub fn monitor(&self) -> Option<Monitor> {
        let f = self.fonte.dados.lock().unwrap();
        if f.fechou { None } else { Some(self.fonte.clone()) }
    }
}

impl Drop for TelaVirtual {
    fn drop(&mut self) {
        fechar_sessao(&self.portal.conn, &self.portal.sessao);
        quitar_pipewire(self.endereco);
        if let Some(f) = self.fio.take() { let _ = f.join(); }
    }
}

impl Portal {
    /// Ponteiro emulado no output virtual (o portal do KDE soma a origem do stream sozinho).
    pub fn mover_ponteiro(&self, x: f64, y: f64) {
        let _ = runtime().block_on(async {
            let p = proxy(&self.conn, "org.freedesktop.portal.RemoteDesktop").await.map_err(|e| e.to_string())?;
            let obj = ObjectPath::try_from(self.sessao.as_str()).map_err(|e| e.to_string())?;
            let opcoes: HashMap<String, Value> = HashMap::new();
            let _: () = p.call("NotifyPointerMotionAbsolute", &(obj, opcoes, self.node, x, y)).await.map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        });
    }

    pub fn botao_ponteiro(&self, pressionado: bool) {
        let _ = runtime().block_on(async {
            let p = proxy(&self.conn, "org.freedesktop.portal.RemoteDesktop").await.map_err(|e| e.to_string())?;
            let obj = ObjectPath::try_from(self.sessao.as_str()).map_err(|e| e.to_string())?;
            let opcoes: HashMap<String, Value> = HashMap::new();
            let estado: u32 = if pressionado { 1 } else { 0 };
            let _: () = p.call("NotifyPointerButton", &(obj, opcoes, 0x110i32, estado)).await.map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        });
    }

    pub fn rolar(&self, dx: f64, dy: f64) {
        let _ = runtime().block_on(async {
            let p = proxy(&self.conn, "org.freedesktop.portal.RemoteDesktop").await.map_err(|e| e.to_string())?;
            let obj = ObjectPath::try_from(self.sessao.as_str()).map_err(|e| e.to_string())?;
            let opcoes: HashMap<String, Value> = HashMap::new();
            let _: () = p.call("NotifyPointerAxis", &(obj, opcoes, dx, dy)).await.map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        });
    }

}

/// O desktop oferece monitores virtuais pelo portal?
pub fn driver_instalado() -> bool {
    static OK: OnceLock<bool> = OnceLock::new();
    *OK.get_or_init(|| {
        runtime().block_on(async {
            let Ok(conn) = zbus::Connection::session().await else { return false };
            let Ok(p) = proxy(&conn, "org.freedesktop.portal.ScreenCast").await else { return false };
            let disponiveis: u32 = p.get_property("AvailableSourceTypes").await.unwrap_or(0);
            disponiveis & 4 != 0
        })
    })
}

/// Há uma interface ADB no cabo? (classe 0xff, subclasse 0x42, protocolo 0x01)
pub fn depuracao_no_cabo() -> bool {
    let Ok(pasta) = std::fs::read_dir("/sys/bus/usb/devices") else { return false };
    for entrada in pasta.flatten() {
        let ler = |nome: &str| std::fs::read_to_string(entrada.path().join(nome)).map(|s| s.trim().to_lowercase()).unwrap_or_default();
        if ler("bInterfaceClass") == "ff" && ler("bInterfaceSubClass") == "42" && ler("bInterfaceProtocol") == "01" {
            return true;
        }
    }
    false
}
