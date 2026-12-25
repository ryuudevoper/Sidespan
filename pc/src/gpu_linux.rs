//! No Linux a conversão BGRA → NV12 sai do FFmpeg (swscale), em memória,
//! e o codificador escolhe o circuito de vídeo disponível (NVENC, VAAPI ou software).

extern crate ffmpeg_next as ffmpeg;

use std::sync::Arc;

use ffmpeg::software::scaling::{Context as Escala, Flags};
use ffmpeg::util::format::Pixel;
use ffmpeg::util::frame::Video;

use crate::tela_virtual::{Fonte, Formato};

pub struct Gpu {
    pub luid: (),
}

impl Gpu {
    /// Confere se o FFmpeg responde; o codificador em si é aberto depois, no trecho da transmissão.
    pub fn abrir() -> Result<Gpu, String> {
        ffmpeg::init().map_err(|e| e.to_string())?;
        Ok(Gpu { luid: () })
    }
}

/// Quadro NV12 com as duas linhas de croma empacotadas, sem folga entre linhas.
#[derive(Clone, Default)]
pub struct Nv12 {
    pub y: Vec<u8>,
    pub uv: Vec<u8>,
    pub largura: u32,
    pub altura: u32,
}

pub struct Conversor {
    entrada: (u32, u32),
    saida: (u32, u32),
    escala: Option<Escala>,
    origem: Option<Video>,
    destino: Video,
    formato: Option<Pixel>,
}

fn pixel(formato: Formato) -> Pixel {
    match formato {
        Formato::Bgra => Pixel::BGRA,
        Formato::Bgrx => Pixel::BGRZ,
        Formato::Rgba => Pixel::RGBA,
        Formato::Rgbx => Pixel::RGBZ,
        // O PipeWire só entrega os quatro formatos de 4 bytes acima; se algo inesperado chegar,
        // o melhor palpite continua sendo BGRA (o mesmo que o portal costuma negociar).
        Formato::Outro => Pixel::BGRA,
    }
}

impl Conversor {
    pub fn novo(_gpu: &Gpu, entrada: (u32, u32), saida: (u32, u32), _fps: u32) -> Result<Conversor, String> {
        ffmpeg::init().map_err(|e| e.to_string())?;
        if entrada.0 == 0 || entrada.1 == 0 || saida.0 == 0 || saida.1 == 0 {
            return Err("Tamanho de vídeo inválido.".into());
        }
        // NV12 tem croma em pares de linhas e o decodificador de hardware do Android exige pares.
        if !saida.0.is_multiple_of(2) || !saida.1.is_multiple_of(2) {
            return Err("O vídeo precisa de largura e altura pares.".into());
        }
        let destino = Video::new(Pixel::NV12, saida.0, saida.1);
        Ok(Conversor { entrada, saida, escala: None, origem: None, destino, formato: None })
    }

    /// (Re)constrói a conversão para o formato real anunciado pelo PipeWire.
    fn preparar(&mut self, formato: Formato) -> Result<(), String> {
        let p = pixel(formato);
        if self.formato == Some(p) {
            return Ok(());
        }
        let escala = Escala::get(p, self.entrada.0, self.entrada.1, Pixel::NV12, self.saida.0, self.saida.1, Flags::BILINEAR | Flags::ACCURATE_RND)
            .map_err(|e| format!("Conversão de vídeo indisponível: {e}"))?;
        self.origem = Some(Video::new(p, self.entrada.0, self.entrada.1));
        self.escala = Some(escala);
        self.formato = Some(p);
        Ok(())
    }

    pub fn converter(&mut self, fonte: &Arc<Fonte>) -> Result<Nv12, String> {
        let (largura, altura) = (self.entrada.0 as usize, self.entrada.1 as usize);
        // O quadro é copiado sob o mesmo cadeado que fornece formato e passo, para não misturar
        // metadados de um quadro com os bytes de outro.
        let f = fonte.dados.lock().unwrap();
        if f.largura as usize != largura || f.altura as usize != altura {
            return Err("O tamanho do monitor virtual mudou.".into());
        }
        let formato = f.formato;
        let passo = if f.stride > 0 { f.stride } else { largura * 4 };
        if passo < largura * 4 {
            return Err("Passo de linha inválido no quadro do PipeWire.".into());
        }
        let total = passo.checked_mul(altura).ok_or("Quadro incompleto.")?;
        if f.bytes.len() < total {
            return Err("Quadro incompleto.".into());
        }
        self.preparar(formato)?;
        {
            let origem = self.origem.as_mut().expect("origem preparada");
            let linhas = origem.stride(0);
            let destino = origem.data_mut(0);
            let bytes = &f.bytes;
            if passo == largura * 4 && linhas == largura * 4 {
                destino[..total].copy_from_slice(&bytes[..total]);
            } else {
                for y in 0..altura {
                    let d = &bytes[y * passo..y * passo + largura * 4];
                    let o = &mut destino[y * linhas..y * linhas + largura * 4];
                    o.copy_from_slice(d);
                }
            }
        }
        drop(f);
        self.escala.as_mut().expect("escala preparada").run(self.origem.as_ref().expect("origem preparada"), &mut self.destino).map_err(|e| e.to_string())?;

        let (sw, sh) = (self.saida.0 as usize, self.saida.1 as usize);
        let mut nv12 = Nv12 { y: vec![0u8; sw * sh], uv: vec![0u8; sw * (sh / 2)], largura: self.saida.0, altura: self.saida.1 };
        {
            let plano_y = self.destino.data(0);
            let linha_y = self.destino.stride(0);
            for r in 0..sh {
                nv12.y[r * sw..(r + 1) * sw].copy_from_slice(&plano_y[r * linha_y..r * linha_y + sw]);
            }
            let plano_uv = self.destino.data(1);
            let linha_uv = self.destino.stride(1);
            for r in 0..sh / 2 {
                nv12.uv[r * sw..(r + 1) * sw].copy_from_slice(&plano_uv[r * linha_uv..r * linha_uv + sw]);
            }
        }
        Ok(nv12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Condvar, Mutex};
    use crate::tela_virtual::FrameAtual;

    fn fonte(largura: u32, altura: u32, passo: usize, formato: Formato, tom: u8) -> Arc<Fonte> {
        let mut bytes = vec![0u8; passo * altura as usize];
        for y in 0..altura as usize {
            for x in 0..largura as usize {
                let i = y * passo + x * 4;
                bytes[i] = (x * 255 / largura.max(1) as usize) as u8;
                bytes[i + 1] = (y * 255 / altura.max(1) as usize) as u8;
                bytes[i + 2] = ((x + y) as u8).wrapping_add(tom);
                bytes[i + 3] = 255;
            }
        }
        Arc::new(Fonte {
            dados: Mutex::new(FrameAtual { bytes, seq: 1, tempo: 0, largura, altura, stride: passo, formato, fechou: false }),
            chegou: Condvar::new(),
        })
    }

    fn cor_solida(largura: u32, altura: u32, formato: Formato, b: u8, g: u8, r: u8) -> Arc<Fonte> {
        let mut bytes = vec![0u8; largura as usize * altura as usize * 4];
        for c in bytes.chunks_mut(4) {
            c[0] = b;
            c[1] = g;
            c[2] = r;
            c[3] = 255;
        }
        Arc::new(Fonte {
            dados: Mutex::new(FrameAtual { bytes, seq: 1, tempo: 0, largura, altura, stride: largura as usize * 4, formato, fechou: false }),
            chegou: Condvar::new(),
        })
    }

    #[test]
    fn converte_quatro_formatos_sem_inverter_canais() {
        let gpu = Gpu::abrir().unwrap();
        let mut conv = Conversor::novo(&gpu, (64, 64), (64, 64), 30).unwrap();
        // O mesmo quadro de bytes é vermelho puro em RGBA/RGBx e azul puro em BGRA/BGRx.
        let vermelho = cor_solida(64, 64, Formato::Rgba, 255, 0, 0);
        let azul = cor_solida(64, 64, Formato::Bgra, 255, 0, 0);
        let y_vermelho = conv.converter(&vermelho).unwrap().y[64 * 32 + 32];
        let y_azul = conv.converter(&azul).unwrap().y[64 * 32 + 32];
        assert!(y_vermelho > y_azul + 30, "vermelho ({y_vermelho}) deveria ter Y bem maior que azul ({y_azul})");

        // RGBx e BGRx usam o mesmo layout dos pares, só ignorando o alfa.
        let r_rgbx = cor_solida(64, 64, Formato::Rgbx, 255, 0, 0);
        let y_rgbx = conv.converter(&r_rgbx).unwrap().y[64 * 32 + 32];
        assert!(y_rgbx > y_azul + 30, "RGBx vermelho deveria ter Y de vermelho, veio {y_rgbx}");
        let r_bgrx = cor_solida(64, 64, Formato::Bgrx, 255, 0, 0);
        let y_bgrx = conv.converter(&r_bgrx).unwrap().y[64 * 32 + 32];
        assert!(y_bgrx < y_vermelho, "BGRx azul deveria ter Y menor que vermelho, veio {y_bgrx}");
        assert!((y_bgrx as i32 - y_azul as i32).abs() <= 1, "BGRx e BGRA deveriam dar o mesmo Y");
    }

    #[test]
    fn converte_gradiente_com_passo_maior_que_a_largura() {
        let gpu = Gpu::abrir().unwrap();
        let (l, a) = (64u32, 48u32);
        let mut conv = Conversor::novo(&gpu, (l, a), (l, a), 30).unwrap();
        let justo = conv.converter(&fonte(l, a, l as usize * 4, Formato::Bgra, 0)).unwrap();
        let mut conv2 = Conversor::novo(&gpu, (l, a), (l, a), 30).unwrap();
        let folgado = conv2.converter(&fonte(l, a, l as usize * 4 + 64, Formato::Bgra, 0)).unwrap();
        assert_eq!(justo.y, folgado.y);
        assert_eq!(justo.uv, folgado.uv);
        assert_ne!(justo.y[0], justo.y[l as usize * 10 + 10], "gradiente não deveria ser uniforme");
    }

    #[test]
    fn recusa_saida_com_dimensao_impar() {
        let gpu = Gpu::abrir().unwrap();
        assert!(Conversor::novo(&gpu, (64, 64), (63, 64), 30).is_err());
        assert!(Conversor::novo(&gpu, (64, 64), (64, 63), 30).is_err());
    }
}
