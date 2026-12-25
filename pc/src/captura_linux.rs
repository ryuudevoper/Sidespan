//! Captura do monitor virtual: o último quadro que chegou pelo stream PipeWire.
//! Tela parada não custa nada, porque o compositor só entrega quadro quando algo muda.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::gpu::Gpu;
use crate::tela_virtual::{Fonte, Monitor};

pub enum Quadro {
    Novo { tempo: i64 },
    Parado,
    /// O stream mudou de tamanho ou terminou: é preciso remontar a captura.
    Mudou,
}

pub type Textura = Arc<Fonte>;

pub struct Captura {
    pub tamanho: (u32, u32),
    pub textura: Textura,
    visto: AtomicU64,
}

impl Captura {
    pub fn abrir(_gpu: &Gpu, fonte: Monitor, _fps: u32) -> Result<Captura, String> {
        let tamanho = { let f = fonte.dados.lock().unwrap(); (f.largura, f.altura) };
        if tamanho.0 == 0 || tamanho.1 == 0 {
            return Err("O monitor virtual ainda não enviou imagem.".into());
        }
        Ok(Captura { tamanho, textura: fonte, visto: AtomicU64::new(0) })
    }

    pub fn esperar(&self, prazo: Duration) -> Result<Quadro, String> {
        let mut f = self.textura.dados.lock().map_err(|_| "captura perdida".to_string())?;
        let visto = self.visto.load(Ordering::Relaxed);
        // Dá um tempo para o primeiro quadro real chegar; sem ele não há imagem para codificar.
        // (Nada de inventar um quadro preto: isso esconderia uma captura quebrada.)
        if f.seq == 0 && visto == 0 && !f.fechou {
            let inicio = std::time::Instant::now();
            while f.seq == 0 && !f.fechou && inicio.elapsed() < Duration::from_millis(600) {
                let (guarda, _) = self.textura.chegou.wait_timeout(f, Duration::from_millis(200)).map_err(|_| "captura perdida".to_string())?;
                f = guarda;
            }
            if f.seq == 0 && !f.fechou {
                return Err("O monitor virtual não começou a enviar imagem.".into());
            }
        }
        if f.seq == visto && !f.fechou {
            let (guarda, _) = self.textura.chegou.wait_timeout(f, prazo).map_err(|_| "captura perdida".to_string())?;
            f = guarda;
            if f.seq == visto {
                return Ok(if f.fechou { Quadro::Mudou } else { Quadro::Parado });
            }
        }
        if (f.largura, f.altura) != self.tamanho {
            return Ok(Quadro::Mudou);
        }
        if f.seq == visto {
            return Ok(if f.fechou { Quadro::Mudou } else { Quadro::Parado });
        }
        self.visto.store(f.seq, Ordering::Relaxed);
        Ok(Quadro::Novo { tempo: f.tempo })
    }
}
