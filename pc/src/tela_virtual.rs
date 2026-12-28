//! Monitor virtual pelo driver do Parsec (Root\Parsec\VDA). O driver exige um sinal de vida constante:
//! se o Sidespan fechar de qualquer jeito, inclusive travando, o monitor some sozinho em cerca de um segundo.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::*;
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{BOOL, GUID, PCWSTR};

use crate::ajustes::Lugar;
use crate::idioma::t;

const INTERFACE: GUID = GUID::from_u128(0x00b41627_04c4_429e_a26e_0265cf50c8fa);
const ADICIONAR: u32 = 0x0022e004;
const REMOVER: u32 = 0x0022a008;
const VIVO: u32 = 0x0022a00c;
const ESCOLHER_PLACA: u32 = 0x0022a014;

#[derive(Clone, Copy)]
struct Driver(HANDLE);
unsafe impl Send for Driver {}
unsafe impl Sync for Driver {}

/// Caminho do primeiro aparelho ligado que oferece essa interface.
fn caminho(interface: &GUID) -> Option<Vec<u16>> {
    unsafe {
        let mut n = 0;
        if CM_Get_Device_Interface_List_SizeW(&mut n, interface, PCWSTR::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS || n < 2 { return None; }
        let mut b = vec![0u16; n as usize];
        if CM_Get_Device_Interface_ListW(interface, PCWSTR::null(), &mut b, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS { return None; }
        let fim = b.iter().position(|c| *c == 0)?;
        (fim > 0).then(|| b[..=fim].to_vec())
    }
}

pub fn driver_instalado() -> bool { caminho(&INTERFACE).is_some() }

/// O Windows vê a interface de Depuração USB de algum celular?
pub fn depuracao_no_cabo() -> bool { caminho(&GUID::from_u128(0xf72fe0d4_cbcb_407d_8814_9ed673d0dd6b)).is_some() }

impl Driver {
    fn abrir() -> Result<Driver, String> {
        let c = caminho(&INTERFACE).ok_or(t("O driver de tela virtual não está instalado.", "The virtual display driver is not installed.", "El controlador de pantalla virtual no está instalado."))?;
        unsafe {
            CreateFileW(PCWSTR(c.as_ptr()), GENERIC_READ.0 | GENERIC_WRITE.0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED | FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH, None)
                .map(Driver).map_err(|e| format!("{} ({})", t("O driver de tela virtual não respondeu.", "The virtual display driver did not respond.", "El controlador de pantalla virtual no respondió."), e.message()))
        }
    }

    fn mandar(&self, codigo: u32, dados: &[u8]) -> Option<u32> {
        unsafe {
            let mut entrada = [0u8; 32];
            entrada[..dados.len()].copy_from_slice(dados);
            let (mut saida, mut lidos) = (0u32, 0u32);
            let evento = CreateEventW(None, true, false, PCWSTR::null()).ok()?;
            let mut o = OVERLAPPED { hEvent: evento, ..Default::default() };
            let _ = DeviceIoControl(self.0, codigo, Some(entrada.as_ptr() as _), 32, Some(&mut saida as *mut _ as _), 4, None, Some(&mut o));
            let mut r = GetOverlappedResultEx(self.0, &o, &mut lidos, 5000, false);
            if r.is_err() {
                // Os buffers vivem nesta função: o pedido precisa terminar antes de sairmos dela.
                let _ = CancelIoEx(self.0, Some(&o));
                r = GetOverlappedResult(self.0, &o, &mut lidos, true).and(Err(windows::core::Error::from_thread()));
            }
            let _ = CloseHandle(evento);
            r.ok().map(|_| saida)
        }
    }
}

fn texto(b: &[u16]) -> String { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]) }
fn largo(t: &str) -> Vec<u16> { t.encode_utf16().chain([0]).collect() }

/// Saídas de vídeo que têm um monitor virtual do Parsec: (nome, está em uso na área de trabalho).
fn virtuais() -> Vec<(String, bool)> {
    let mut v = Vec::new();
    unsafe {
        for i in 0.. {
            let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
            if !EnumDisplayDevicesW(PCWSTR::null(), i, &mut d, 0).as_bool() { break; }
            let nome = texto(&d.DeviceName);
            let mut m = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
            if EnumDisplayDevicesW(PCWSTR(largo(&nome).as_ptr()), 0, &mut m, 0).as_bool() && texto(&m.DeviceID).contains("PSCCDD0") {
                v.push((nome, d.StateFlags.0 & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP.0 != 0));
            }
        }
    }
    v
}

/// O que a captura precisa do monitor virtual: o identificador e a área na área de trabalho.
pub type Monitor = (HMONITOR, RECT);

struct Tela { nome: String, handle: HMONITOR, area: RECT, principal: bool }

fn monitores() -> Vec<Tela> {
    unsafe extern "system" fn um(h: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> BOOL {
        unsafe {
            let mut i = MONITORINFOEXW::default();
            i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(h, &mut i as *mut _ as *mut MONITORINFO).as_bool() {
                (*(p.0 as *mut Vec<Tela>)).push(Tela { nome: texto(&i.szDevice), handle: h, area: i.monitorInfo.rcMonitor, principal: i.monitorInfo.dwFlags & 1 != 0 });
            }
        }
        true.into()
    }
    let mut v: Vec<Tela> = Vec::new();
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(um), LPARAM(&mut v as *mut _ as isize)); }
    v
}

/// Canto superior esquerdo da tela nova, encostada e centralizada em relação ao monitor principal.
fn posicao(principal: RECT, (w, h): (i32, i32), lugar: Lugar) -> POINT {
    let (pw, ph) = (principal.right - principal.left, principal.bottom - principal.top);
    match lugar {
        Lugar::Direita => POINT { x: principal.right, y: principal.top + (ph - h) / 2 },
        Lugar::Esquerda => POINT { x: principal.left - w, y: principal.top + (ph - h) / 2 },
        Lugar::Acima => POINT { x: principal.left + (pw - w) / 2, y: principal.top - h },
        Lugar::Abaixo => POINT { x: principal.left + (pw - w) / 2, y: principal.bottom },
    }
}

pub struct TelaVirtual { driver: Driver, indice: u32, nome: String, parar: Arc<AtomicBool>, fio: Option<std::thread::JoinHandle<()>> }

impl TelaVirtual {
    pub fn criar(placa: LUID) -> Result<TelaVirtual, String> {
        let driver = Driver::abrir()?;
        // Desenhar a tela na mesma placa que comprime evita cópia entre placas.
        let mut l = [0u8; 9];
        l[1..5].copy_from_slice(&placa.LowPart.to_le_bytes());
        l[5..9].copy_from_slice(&placa.HighPart.to_le_bytes());
        driver.mandar(ESCOLHER_PLACA, &l);

        let antes = virtuais();
        let indice = driver.mandar(ADICIONAR, &[]).ok_or(t("O driver não conseguiu criar a tela virtual.", "The driver could not create the virtual display.", "El controlador no pudo crear la pantalla virtual."))?;
        let parar = Arc::new(AtomicBool::new(false));
        let (p, d) = (parar.clone(), driver);
        let fio = std::thread::spawn(move || {
            let d = d;
            while !p.load(Ordering::Relaxed) {
                d.mandar(VIVO, &[]);
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let mut tela = TelaVirtual { driver, indice, nome: String::new(), parar, fio: Some(fio) };

        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(100));
            let agora = virtuais();
            // Uma que não existia antes; ou, se o Windows reaproveitou a saída, uma que não estava em uso.
            if let Some((nome, ligada)) = agora.iter().find(|(n, _)| !antes.iter().any(|(a, l)| a == n && *l)) {
                if *ligada || inicio.elapsed() > Duration::from_secs(2) {
                    tela.nome = nome.clone();
                    return Ok(tela);
                }
            }
        }
        Err(t("O Windows não reconheceu a tela virtual a tempo.", "Windows did not recognize the virtual display in time.", "Windows no reconoció la pantalla virtual a tiempo.").into())
    }

    fn modos(&self) -> Vec<(u32, u32, u32)> {
        let nome = largo(&self.nome);
        let mut v = Vec::new();
        for i in 0.. {
            let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            if !unsafe { EnumDisplaySettingsW(PCWSTR(nome.as_ptr()), ENUM_DISPLAY_SETTINGS_MODE(i), &mut m) }.as_bool() { break; }
            v.push((m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency));
        }
        v
    }

    /// Aplica tamanho (sempre deitado), ritmo, orientação e lugar. Devolve o tamanho realmente usado.
    pub fn configurar(&self, pedido: (u32, u32), fps: u32, em_pe: bool, lugar: Lugar) -> Result<(u32, u32), String> {
        let modos = self.modos();
        // Com a tela em pé o Windows lista os modos já virados.
        let tem = |(w, h): (u32, u32), hz: u32| modos.iter().any(|m| (m.0, m.1, m.2) == (w, h, hz) || (m.1, m.0, m.2) == (w, h, hz));
        let hz_tela = if fps > 60 { fps } else { 60 };
        let (tam, hz) = [(pedido, hz_tela), (pedido, 60), ((1920, 1080), hz_tela), ((1920, 1080), 60)].into_iter()
            .find(|(tam, hz)| tem(*tam, *hz)).ok_or(t("A tela virtual não oferece uma resolução compatível.", "The virtual display has no compatible resolution.", "La pantalla virtual no ofrece una resolución compatible."))?;
        let (w, h) = if em_pe { (tam.1, tam.0) } else { tam };
        let principal = monitores().into_iter().find(|m| m.principal).ok_or(t("Nenhum monitor principal encontrado.", "No main monitor was found.", "No se encontró un monitor principal."))?;
        let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_POSITION | DM_DISPLAYORIENTATION;
        (m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency) = (w, h, hz);
        m.Anonymous1.Anonymous2.dmPosition = { let p = posicao(principal.area, (w as i32, h as i32), lugar); POINTL { x: p.x, y: p.y } };
        m.Anonymous1.Anonymous2.dmDisplayOrientation = if em_pe { DMDO_90 } else { DMDO_DEFAULT };
        let nome = largo(&self.nome);
        let r = unsafe { ChangeDisplaySettingsExW(PCWSTR(nome.as_ptr()), Some(&m), None, CDS_UPDATEREGISTRY, None) };
        if r != DISP_CHANGE_SUCCESSFUL { return Err(format!("{} {w} x {h} ({})", t("O Windows recusou a resolução", "Windows refused the resolution", "Windows rechazó la resolución"), r.0)); }
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_secs(4) {
            if let Some((_, a)) = self.monitor() {
                if ((a.right - a.left) as u32, (a.bottom - a.top) as u32) == (w, h) { return Ok((w, h)); }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(t("A tela virtual demorou demais para mudar de resolução.", "The virtual display took too long to change resolution.", "La pantalla virtual tardó demasiado en cambiar de resolución.").into())
    }

    pub fn monitor(&self) -> Option<Monitor> {
        monitores().into_iter().find(|m| m.nome == self.nome).map(|m| (m.handle, m.area))
    }
}

impl Drop for TelaVirtual {
    fn drop(&mut self) {
        self.driver.mandar(REMOVER, &(self.indice as u16).to_be_bytes());
        self.parar.store(true, Ordering::Relaxed);
        if let Some(f) = self.fio.take() { let _ = f.join(); }
        unsafe { let _ = CloseHandle(self.driver.0); }
    }
}
