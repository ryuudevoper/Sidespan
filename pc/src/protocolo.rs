//! Conversa entre PC e celular. Todo pacote tem 16 bytes de cabeçalho, em little-endian:
//! tipo (u8), marca (u8), reservado (u16), tamanho (u32), tempo (i64).
//! O lado Android é `Protocolo.kt`; os dois mudam juntos.

use std::io::{self, Read, Write};

pub const VERSAO: u16 = 2;
pub const CABECALHO: usize = 16;

// PC → celular
pub const CONFIG: u8 = 1;
pub const VIDEO: u8 = 2;
/// Pede para usar o celular como monitor. Corpo: 16 bytes que identificam este PC e o nome dele.
pub const PEDIDO: u8 = 3;
// Celular → PC
pub const OLA: u8 = 10;
pub const MOSTRADO: u8 = 11;
pub const PEDE_CHAVE: u8 = 12;
pub const FECHAR: u8 = 13;
pub const TOQUE: u8 = 14;
/// Resposta da pessoa no celular: 1 permitiu, 0 recusou.
pub const RESPOSTA: u8 = 15;

pub const MARCA_CHAVE: u8 = 1;

pub fn escrever(s: &mut impl Write, tipo: u8, marca: u8, tempo: i64, corpo: &[u8]) -> io::Result<()> {
    // Um único write: cabeçalho e corpo saem juntos no mesmo pacote USB.
    let mut b = Vec::with_capacity(CABECALHO + corpo.len());
    b.extend([tipo, marca, 0, 0]);
    b.extend((corpo.len() as u32).to_le_bytes());
    b.extend(tempo.to_le_bytes());
    b.extend(corpo);
    s.write_all(&b)
}

pub struct Pacote { pub tipo: u8, pub tempo: i64, pub corpo: Vec<u8> }

pub fn ler(s: &mut impl Read) -> io::Result<Pacote> {
    let mut c = [0u8; CABECALHO];
    s.read_exact(&mut c)?;
    let n = u32::from_le_bytes(c[4..8].try_into().unwrap()) as usize;
    // O celular só manda mensagens curtas; algo maior é lixo ou má-fé.
    if n > 64 * 1024 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "pacote grande demais"));
    }
    let mut corpo = vec![0; n];
    s.read_exact(&mut corpo)?;
    Ok(Pacote { tipo: c[0], tempo: i64::from_le_bytes(c[8..16].try_into().unwrap()), corpo })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ola { pub versao: u16, pub largura: u32, pub altura: u32, pub hz: u32, pub h265: bool }

impl Ola {
    pub fn de(b: &[u8]) -> Option<Ola> {
        let u = |i: usize| Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]));
        let o = Ola { versao: u(0)?, largura: u(2)? as u32, altura: u(4)? as u32, hz: u(6)? as u32, h265: *b.get(8)? != 0 };
        ((320..=8192).contains(&o.largura) && (320..=8192).contains(&o.altura)).then_some(o)
    }
}

pub fn config(h265: bool, (w, h): (u32, u32), fps: u32, toque: bool) -> Vec<u8> {
    let mut b = vec![h265 as u8, toque as u8];
    for v in [w, h, fps] {
        b.extend((v as u16).to_le_bytes());
    }
    b
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fase { Desceu, Moveu, Subiu, Cancelou }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dedo { pub id: u8, pub fase: Fase, pub x: u16, pub y: u16 }

/// Cada dedo ocupa 6 bytes: id, fase, x e y de 0 a 65535 dentro da imagem.
pub fn dedos(b: &[u8]) -> Vec<Dedo> {
    b.chunks_exact(6).take(10).filter_map(|d| {
        Some(Dedo {
            id: d[0],
            fase: match d[1] { 0 => Fase::Desceu, 1 => Fase::Moveu, 2 => Fase::Subiu, 3 => Fase::Cancelou, _ => return None },
            x: u16::from_le_bytes([d[2], d[3]]),
            y: u16::from_le_bytes([d[4], d[5]]),
        })
    }).collect()
}
