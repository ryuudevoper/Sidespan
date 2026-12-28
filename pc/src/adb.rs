//! Cliente próprio do protocolo ADB: fala direto com o servidor local (porta 5037),
//! que é quem cuida do USB. O `adb.exe` só é chamado para ligar esse servidor.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use crate::idioma::t;

const PORTA: u16 = 5037;
#[cfg(windows)]
const SEM_JANELA: u32 = 0x08000000;
/// Fomos nós que ligamos o servidor? Se não, ele é de outro programa e fica como está.
static NOSSO: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Aparelho { pub serie: String, pub estado: String }

fn falha(t: impl Into<String>) -> io::Error { io::Error::other(t.into()) }

#[cfg(windows)]
fn executavel() -> Option<PathBuf> {
    let junto = std::env::current_exe().ok()?.parent()?.join("adb").join("adb.exe");
    if junto.exists() { return Some(junto); }
    let sdk = PathBuf::from(std::env::var_os("ANDROID_HOME")?).join("platform-tools").join("adb.exe");
    sdk.exists().then_some(sdk)
}

#[cfg(target_os = "linux")]
fn executavel() -> Option<PathBuf> {
    let mut candidatos: Vec<PathBuf> = Vec::new();
    if let Some(pasta) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
        candidatos.push(pasta.join("adb"));
        candidatos.push(pasta.join("adb").join("adb"));
    }
    if let Some(sdk) = std::env::var_os("ANDROID_HOME") {
        candidatos.push(PathBuf::from(&sdk).join("platform-tools").join("adb"));
        candidatos.push(PathBuf::from(&sdk).join("adb"));
    }
    if let Some(casa) = std::env::var_os("HOME") {
        let casa = PathBuf::from(casa);
        candidatos.push(casa.join("Android/Sdk/platform-tools/adb"));
        candidatos.push(casa.join(".local/share/android-platform-tools/adb"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        for pasta in std::env::split_paths(&path) {
            candidatos.push(pasta.join("adb"));
        }
    }
    candidatos.into_iter().find(|c| c.is_file())
}

#[cfg(windows)]
fn processo(exe: &std::path::Path) -> Command {
    let mut c = Command::new(exe);
    std::os::windows::process::CommandExt::creation_flags(&mut c, SEM_JANELA);
    c
}

#[cfg(target_os = "linux")]
fn processo(exe: &std::path::Path) -> Command {
    Command::new(exe)
}

fn abrir() -> io::Result<TcpStream> {
    let s = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, PORTA).into(), Duration::from_millis(500))?;
    s.set_nodelay(true)?;
    Ok(s)
}

/// Garante que o servidor está no ar.
pub fn ligar() -> io::Result<()> {
    if abrir().is_ok() { return Ok(()); }
    let exe = executavel().ok_or_else(|| {
        #[cfg(windows)]
        let texto = t("O arquivo adb.exe não foi encontrado na pasta do Sidespan.", "adb.exe was not found in the Sidespan folder.", "No se encontró adb.exe en la carpeta de Sidespan.");
        #[cfg(target_os = "linux")]
        let texto = t("O adb não foi encontrado. Instale o android-tools ou o platform-tools do Android SDK.", "adb was not found. Install android-tools or the Android SDK platform-tools.", "No se encontró adb. Instala android-tools o las platform-tools del SDK de Android.");
        falha(texto)
    })?;
    processo(&exe).arg("start-server").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()?;
    NOSSO.store(true, Relaxed);
    abrir().map(drop)
}

/// Derruba o servidor para ele procurar os aparelhos de novo; quem estiver em `acompanhar` o religa.
pub fn reiniciar() { let _ = abrir().and_then(|mut s| pedir(&mut s, "host:kill")); }

/// Ao fechar o Sidespan, não deixa o servidor que ele ligou rodando à toa.
pub fn desligar() {
    if NOSSO.swap(false, Relaxed) { reiniciar(); }
}

fn pedir(s: &mut TcpStream, pedido: &str) -> io::Result<()> {
    s.write_all(format!("{:04x}{pedido}", pedido.len()).as_bytes())?;
    let mut r = [0u8; 4];
    s.read_exact(&mut r)?;
    if &r == b"OKAY" { return Ok(()); }
    Err(falha(bloco(s).unwrap_or_else(|_| "o celular recusou a conexão".into())))
}

fn bloco(s: &mut TcpStream) -> io::Result<String> {
    let mut n = [0u8; 4];
    s.read_exact(&mut n)?;
    let n = std::str::from_utf8(&n).ok().and_then(|t| usize::from_str_radix(t, 16).ok()).ok_or_else(|| falha("resposta estranha do adb"))?;
    let mut b = vec![0; n];
    s.read_exact(&mut b)?;
    Ok(String::from_utf8_lossy(&b).into_owned())
}

fn servico(serie: &str, nome: &str) -> io::Result<TcpStream> {
    let mut s = abrir()?;
    s.set_read_timeout(Some(Duration::from_secs(8)))?;
    pedir(&mut s, &format!("host:transport:{serie}"))?;
    pedir(&mut s, nome)?;
    Ok(s)
}

/// Chama `avisa` com a lista toda vez que um celular entra, sai ou muda de estado. Só retorna em erro.
pub fn acompanhar(mut avisa: impl FnMut(Vec<Aparelho>)) -> io::Result<()> {
    ligar()?;
    let mut s = abrir()?;
    pedir(&mut s, "host:track-devices")?;
    loop {
        avisa(lista(&bloco(&mut s)?));
    }
}

fn lista(t: &str) -> Vec<Aparelho> {
    t.lines().filter_map(|l| l.split_once('\t'))
        // Emuladores e aparelhos por rede ficam de fora: aqui é cabo.
        .filter(|(s, _)| !s.starts_with("emulator-") && !s.contains(':'))
        .map(|(s, e)| Aparelho { serie: s.into(), estado: e.trim().into() }).collect()
}

pub fn comando(serie: &str, linha: &str) -> io::Result<String> {
    let mut s = servico(serie, &format!("shell:{linha}"))?;
    let mut t = String::new();
    s.read_to_string(&mut t)?;
    Ok(t.trim().to_string())
}

/// Quem é o aparelho ligado no cabo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dispositivo { pub serie: String, pub nome: String, pub modelo: String, pub android: String, pub sdk: u32, pub tablet: bool, pub versao_app: Option<u32> }

pub fn identificar(serie: &str, pacote: &str) -> io::Result<Dispositivo> {
    let r = comando(serie, &format!("for p in product.manufacturer product.model build.version.release build.version.sdk build.characteristics; do echo \"$(getprop ro.$p)\"; done 2>/dev/null; echo \"$(settings get global device_name 2>/dev/null)\"; pm list packages --show-versioncode {pacote}"))?;
    Ok(interpretar(serie, pacote, &r))
}

fn interpretar(serie: &str, pacote: &str, r: &str) -> Dispositivo {
    let l: Vec<&str> = r.lines().map(str::trim).collect();
    let v = |i: usize| l.get(i).copied().unwrap_or_default();
    // "samsung SM-M526B" vira "Samsung SM-M526B"; quando o modelo já traz a marca, ela não se repete.
    let mut marca: Vec<char> = v(0).chars().collect();
    if let Some(c) = marca.first_mut() { *c = c.to_ascii_uppercase(); }
    let marca: String = marca.into_iter().collect();
    let modelo = if v(1).to_lowercase().starts_with(&marca.to_lowercase()) { v(1).to_string() } else { format!("{marca} {}", v(1)).trim().to_string() };
    let nome = Some(v(5)).filter(|n| !n.is_empty() && *n != "null").map_or(modelo.clone(), String::from);
    Dispositivo {
        serie: serie.into(), nome, modelo, android: v(2).into(), sdk: v(3).parse().unwrap_or(0), tablet: v(4).split(',').any(|c| c == "tablet"),
// "package:nome versionCode:2"; procurado pelo conteúdo, porque o Android às vezes mistura avisos na resposta.
        versao_app: l.iter().find_map(|x| x.strip_prefix("package:")?.strip_prefix(pacote)?.strip_prefix(" versionCode:")?.parse().ok()),
    }
}

pub fn instalar(serie: &str, pacote: &str, apk: &[u8]) -> io::Result<()> {
    match enviar_apk(serie, apk) {
        // Há uma cópia com outra assinatura (compilada em outro PC, por exemplo): troca pela nossa.
        Err(e) if e.to_string().contains("UPDATE_INCOMPATIBLE") => {
            comando(serie, &format!("pm uninstall {pacote}"))?;
            enviar_apk(serie, apk)
        }
        r => r,
    }
}

fn enviar_apk(serie: &str, apk: &[u8]) -> io::Result<()> {
    let mut s = servico(serie, &format!("exec:cmd package install -r -S {}", apk.len()))?;
    s.set_read_timeout(Some(Duration::from_secs(120)))?;
    s.write_all(apk)?;
    let mut t = String::new();
    s.read_to_string(&mut t)?;
    if t.contains("Success") { Ok(()) } else { Err(falha(t.trim().to_string())) }
}

/// Liga um cano direto entre este programa e o app no celular, sem abrir porta de rede em nenhum dos dois.
pub fn canal(serie: &str, nome: &str) -> io::Result<TcpStream> {
    let s = servico(serie, &format!("localabstract:{nome}"))?;
    s.set_read_timeout(None)?;
    Ok(s)
}
