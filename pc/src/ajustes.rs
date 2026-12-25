//! Preferências do usuário, guardadas em %APPDATA%\Sidespan (Windows) ou
//! $XDG_CONFIG_HOME/sidespan (Linux).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Resolucao { Exata, FullHd, Hd }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Qualidade { Leve, Equilibrada, Maxima }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lugar { Esquerda, Direita, Acima, Abaixo }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub resolucao: Resolucao,
    pub fps: u32,
    pub qualidade: Qualidade,
    pub lugar: Lugar,
    pub em_pe: bool,
    pub toque: bool,
    pub automatico: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { resolucao: Resolucao::Exata, fps: 120, qualidade: Qualidade::Equilibrada, lugar: Lugar::Direita, em_pe: false, toque: true, automatico: true }
    }
}

#[cfg(windows)]
fn arquivo(nome: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Sidespan").join(nome))
}

#[cfg(target_os = "linux")]
fn arquivo(nome: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|c| PathBuf::from(c).join(".config")))?;
    Some(base.join("sidespan").join(nome))
}

#[cfg(windows)]
fn aleatorio() -> u128 {
    windows::core::GUID::new().map(|g| g.to_u128()).unwrap_or(1)
}

#[cfg(target_os = "linux")]
fn aleatorio() -> u128 {
    use std::io::Read;
    let mut b = [0u8; 16];
    let ok = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).is_ok();
    if !ok {
        let agora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        b = agora.to_le_bytes();
    }
    let v = u128::from_le_bytes(b);
    if v == 0 { 1 } else { v }
}

fn guardar(nome: &str, v: &impl Serialize) {
    let Some(a) = arquivo(nome) else { return };
    let _ = std::fs::create_dir_all(a.parent().unwrap());
    let _ = std::fs::write(a, serde_json::to_vec_pretty(v).unwrap_or_default());
}

fn carregar<T: serde::de::DeserializeOwned>(nome: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(arquivo(nome)?).ok()?).ok()
}

/// O que o Sidespan lembra entre usos. Fica só neste PC.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memoria {
    /// Número aleatório que o celular usa para lembrar deste PC.
    pub pc: u128,
    /// Aparelhos já usados como monitor: só eles conectam sozinhos.
    pub aparelhos: Vec<String>,
}

impl Memoria {
    pub fn ler() -> Memoria {
        let mut m: Memoria = carregar("aparelhos.json").unwrap_or_default();
        if m.pc == 0 {
            m.pc = aleatorio();
            guardar("aparelhos.json", &m);
        }
        m
    }
    pub fn lembrar(&mut self, serie: &str) {
        if !self.aparelhos.iter().any(|a| a == serie) {
            self.aparelhos.push(serie.into());
            guardar("aparelhos.json", self);
        }
    }
    pub fn esquecer(&mut self, serie: &str) {
        self.aparelhos.retain(|a| a != serie);
        guardar("aparelhos.json", self);
    }
}

impl Ajustes {
    pub fn ler() -> Ajustes {
        let mut a: Ajustes = carregar("ajustes.json").unwrap_or_default();
        if ![30, 60, 120].contains(&a.fps) {
            a.fps = 120;
        }
        a
    }

    pub fn gravar(&self) { guardar("ajustes.json", self); }

    /// Taxa em kbps, proporcional a quantos pixels por segundo a tela tem.
    pub fn kbps(&self, (w, h): (u32, u32)) -> u32 {
        let base = match self.qualidade { Qualidade::Leve => 12.0, Qualidade::Equilibrada => 28.0, Qualidade::Maxima => 55.0 };
        let pixels = (w * h) as f64 / (1920.0 * 1080.0);
        // Dobrar os quadros não dobra o necessário: quadros vizinhos são quase iguais.
        let ritmo = (self.fps as f64 / 60.0).powf(0.6);
        (base * 1000.0 * pixels * ritmo).clamp(3_000.0, 90_000.0) as u32
    }
}
