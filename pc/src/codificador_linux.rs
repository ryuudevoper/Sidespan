//! Compressão de vídeo no Linux pelo FFmpeg (libavcodec): NVENC na placa NVIDIA,
//! VAAPI em AMD/Intel quando disponível, e o software como último recurso.

extern crate ffmpeg_next as ffmpeg;

use ffmpeg::codec::context::Context;
use ffmpeg::codec::encoder::video as venc;
use ffmpeg::codec::packet::flag::Flags;
use ffmpeg::codec::Flags as CodecFlags;
use ffmpeg::picture::Type as Tipo;
use ffmpeg::util::format::Pixel;
use ffmpeg::util::frame::Video;
use ffmpeg::util::rational::Rational;
use ffmpeg::Dictionary;

use crate::gpu::{Gpu, Nv12};
use crate::idioma::t;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    H265,
    H264,
}

#[derive(Clone)]
pub struct Pacote {
    pub dados: Vec<u8>,
    pub tempo: i64,
    pub chave: bool,
}

pub struct Config {
    pub codec: Codec,
    pub tamanho: (u32, u32),
    pub fps: u32,
    pub kbps: u32,
}

fn candidatos(codec: Codec) -> &'static [&'static str] {
    match codec {
        Codec::H265 => &["hevc_nvenc", "hevc_vaapi", "libx265"],
        Codec::H264 => &["h264_nvenc", "h264_vaapi", "libx264"],
    }
}

pub fn existe(_gpu: &Gpu, codec: Codec) -> bool {
    candidatos(codec).iter().any(|n| ffmpeg::encoder::find_by_name(n).is_some())
}

fn perfil(codec: Codec, nome: &str) -> &'static str {
    match codec {
        // Baseline é o que todo decodificador H.264 de hardware entende; o x264 só é usado como
        // último recurso, então fica na opção mais compatível.
        Codec::H264 if nome.starts_with("libx26") => "baseline",
        Codec::H264 => "high",
        Codec::H265 => "main",
    }
}

/// Menor level que comporta a resolução e a taxa de quadros pedidas. Cada entrada é
/// (level, tamanho máximo do quadro, amostras por segundo no caso do H.265 ou macroblocos por
/// segundo no H.264). O level 4.0 não comporta 1080p120: o NVENC recusa abrir o encoder com
/// "Invalid Level".
fn nivel(c: &Config) -> &'static str {
    let (l, a, fps) = (c.tamanho.0 as u64, c.tamanho.1 as u64, c.fps.max(1) as u64);
    let (medida, taxa) = match c.codec {
        Codec::H265 => (l * a, l * a * fps),
        Codec::H264 => (l.div_ceil(16) * a.div_ceil(16), l.div_ceil(16) * a.div_ceil(16) * fps),
    };
    let tabela: &[(&str, u64, u64)] = match c.codec {
        Codec::H265 => &[
            ("3.1", 921_600, 66_355_200),
            ("4.0", 2_228_224, 133_693_440),
            ("4.1", 2_228_224, 267_386_880),
            ("5.0", 8_912_896, 534_773_760),
            ("5.1", 8_912_896, 983_040_000),
            ("6.0", 35_651_584, 1_069_547_520),
        ],
        Codec::H264 => &[
            ("4.0", 8_192, 245_760),
            ("4.2", 8_704, 522_240),
            ("5.0", 22_080, 589_824),
            ("5.1", 36_864, 983_040),
            ("5.2", 36_864, 2_073_600),
        ],
    };
    tabela
        .iter()
        .find(|(_, max_quadro, max_taxa)| medida <= *max_quadro && taxa <= *max_taxa)
        .map(|(n, _, _)| *n)
        .unwrap_or(tabela.last().expect("tabela de níveis não vazia").0)
}

/// O libx265 só aceita yuv420p (planos U e V separados); NVENC, VAAPI e libx264 aceitam NV12.
fn pixel_do_encoder(nome: &str) -> Pixel {
    if nome.starts_with("libx265") { Pixel::YUV420P } else { Pixel::NV12 }
}

fn abrir(nome: &str, c: &Config) -> Result<(venc::Encoder, Pixel), String> {
    let codec = ffmpeg::encoder::find_by_name(nome).ok_or_else(|| format!("codificador {nome} ausente"))?;
    let mut ctx = Context::new_with_codec(codec);
    let fps = c.fps.max(1) as i32;
    ctx.set_time_base(Rational(1, fps));
    ctx.set_frame_rate(Some(Rational(fps, 1)));
    let mut enc = ctx.encoder().video().map_err(|e| e.to_string())?;
    enc.set_width(c.tamanho.0);
    enc.set_height(c.tamanho.1);
    let formato = pixel_do_encoder(nome);
    enc.set_format(formato);
    let gop = c.fps.saturating_mul(2).max(1);
    enc.set_gop(gop);
    enc.set_max_b_frames(0);
    let bits = (c.kbps as usize).saturating_mul(1000);
    enc.set_bit_rate(bits);
    enc.set_max_bit_rate(bits);
    // `rc_buffer_size` não tem setter no ffmpeg-next; vai pelo ponteiro do contexto.
    unsafe {
        let ctx = enc.as_mut_ptr();
        (*ctx).rc_buffer_size = bits.min(i32::MAX as usize) as i32;
    }
    enc.set_flags(CodecFlags::LOW_DELAY);
    let mut opts = Dictionary::new();
    opts.set("profile", perfil(c.codec, nome));
    if nome.contains("nvenc") {
        // Sem `level` o NVENC escolhe o automático; um level fixo que não comporte resolução e
        // fps (ou o bitrate) faz o encoder recusar abrir com "Invalid Level".
    } else {
        opts.set("level", nivel(c));
    }
    if nome.contains("nvenc") {
        for (k, v) in [
            ("preset", "p1"),
            ("tune", "ull"),
            ("rc", "cbr"),
            ("zerolatency", "1"),
            ("delay", "0"),
            ("forced-idr", "1"),
            ("rc-lookahead", "0"),
            ("bf", "0"),
        ] {
            opts.set(k, v);
        }
    } else if nome.starts_with("libx26") {
        opts.set("preset", "ultrafast");
        opts.set("tune", "zerolatency");
    } else if nome.contains("vaapi") {
        opts.set("rc_mode", "CBR");
        opts.set("async_depth", "1");
    }
    enc.open_with(opts).map(|enc| (enc, formato)).map_err(|e| e.to_string())
}

pub struct Codificador {
    enc: venc::Encoder,
    quadro: Video,
    formato: Pixel,
    largura: usize,
    altura: usize,
    seq: i64,
    entrega: Box<dyn FnMut(Pacote) + Send>,
}

impl Codificador {
    fn montar(enc: venc::Encoder, tamanho: (u32, u32), formato: Pixel, entrega: Box<dyn FnMut(Pacote) + Send>) -> Codificador {
        let quadro = Video::new(formato, tamanho.0, tamanho.1);
        Codificador { enc, quadro, formato, largura: tamanho.0 as usize, altura: tamanho.1 as usize, seq: 0, entrega }
    }

    pub fn novo(_gpu: &Gpu, c: &Config, entrega: impl FnMut(Pacote) + Send + 'static) -> Result<Codificador, String> {
        ffmpeg::init().map_err(|e| e.to_string())?;
        if c.tamanho.0 == 0 || c.tamanho.1 == 0 || c.fps == 0 || c.kbps == 0 {
            return Err("Configuração de vídeo inválida.".into());
        }
        // O decodificador de hardware do Android só aceita dimensões pares (e o NV12 também).
        if !c.tamanho.0.is_multiple_of(2) || !c.tamanho.1.is_multiple_of(2) {
            return Err("O codificador de vídeo exige largura e altura pares.".into());
        }
        let mut ultimo_erro = String::new();
        let entrega: Box<dyn FnMut(Pacote) + Send> = Box::new(entrega);
        for nome in candidatos(c.codec) {
            match abrir(nome, c) {
                Ok((enc, formato)) => return Ok(Codificador::montar(enc, c.tamanho, formato, entrega)),
                Err(e) => ultimo_erro = format!("{nome}: {e}"),
            }
        }
        Err(format!("{} {ultimo_erro}", t("Nenhum codificador de vídeo disponível:", "No video encoder is available:", "No hay ningún codificador de vídeo disponible:")))
    }

    pub fn enviar(&mut self, nv12: &Nv12, tempo: i64, chave: bool) -> Result<bool, String> {
        if nv12.largura as usize != self.largura || nv12.altura as usize != self.altura {
            return Err("O quadro mudou de tamanho.".into());
        }
        if nv12.y.len() < self.largura * self.altura || nv12.uv.len() < self.largura * (self.altura / 2) {
            return Err("Quadro NV12 incompleto.".into());
        }
        {
            let linha = self.quadro.stride(0);
            let destino = self.quadro.data_mut(0);
            for r in 0..self.altura {
                destino[r * linha..r * linha + self.largura].copy_from_slice(&nv12.y[r * self.largura..(r + 1) * self.largura]);
            }
            if self.formato == Pixel::YUV420P {
                let meia = self.largura / 2;
                let linha_u = self.quadro.stride(1);
                let u = self.quadro.data_mut(1);
                for r in 0..self.altura / 2 {
                    let origem = &nv12.uv[r * self.largura..(r + 1) * self.largura];
                    for c in 0..meia {
                        u[r * linha_u + c] = origem[2 * c];
                    }
                }
                let linha_v = self.quadro.stride(2);
                let v = self.quadro.data_mut(2);
                for r in 0..self.altura / 2 {
                    let origem = &nv12.uv[r * self.largura..(r + 1) * self.largura];
                    for c in 0..meia {
                        v[r * linha_v + c] = origem[2 * c + 1];
                    }
                }
            } else {
                let linha_uv = self.quadro.stride(1);
                let destino_uv = self.quadro.data_mut(1);
                for r in 0..self.altura / 2 {
                    destino_uv[r * linha_uv..r * linha_uv + self.largura].copy_from_slice(&nv12.uv[r * self.largura..(r + 1) * self.largura]);
                }
            }
        }
        self.quadro.set_pts(Some(self.seq));
        self.seq += 1;
        self.quadro.set_kind(if chave { Tipo::I } else { Tipo::None });
        if let Err(e) = self.enc.send_frame(&self.quadro) {
            if matches!(e, ffmpeg::Error::Other { errno } if errno == libc::EAGAIN) {
                return Ok(false);
            }
            return Err(e.to_string());
        }
        let mut pacote = ffmpeg::Packet::empty();
        loop {
            match self.enc.receive_packet(&mut pacote) {
                Ok(()) => {
                    let chave_pkt = pacote.flags().contains(Flags::KEY);
                    let dados = pacote.data().map(|d| d.to_vec()).unwrap_or_default();
                    (self.entrega)(Pacote { dados, tempo, chave: chave_pkt });
                }
                Err(ffmpeg::Error::Eof) => break,
                Err(ffmpeg::Error::Other { errno }) if errno == libc::EAGAIN => break,
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(true)
    }

    /// Ajusta a taxa no codificador já aberto. Vale para o próximo pacote nos codificadores que
    /// releem `bit_rate` por quadro; NVENC e x264/x265 guardam os parâmetros de taxa (VBV/CBR) na
    /// abertura, então neles o valor só passa a valer num novo `Codificador::novo`.
    pub fn taxa(&mut self, kbps: u32) {
        if kbps == 0 { return; }
        let bits = (kbps as usize).saturating_mul(1000);
        self.enc.set_bit_rate(bits);
        self.enc.set_max_bit_rate(bits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Condvar, Mutex};
    use crate::gpu::Conversor;
    use crate::tela_virtual::{Fonte, Formato, FrameAtual};

    fn fonte_gradiente(largura: u32, altura: u32, passo: u8) -> Arc<Fonte> {
        let (l, a) = (largura as usize, altura as usize);
        let mut bytes = vec![0u8; l * a * 4];
        for y in 0..a {
            for x in 0..l {
                let i = (y * l + x) * 4;
                bytes[i] = ((x * 255 / l.max(1)) as u8).wrapping_add(passo);
                bytes[i + 1] = (y * 255 / a.max(1)) as u8;
                bytes[i + 2] = (((x + y) * 255 / (l + a).max(1)) as u8).wrapping_add(passo);
                bytes[i + 3] = 255;
            }
        }
        Arc::new(Fonte {
            dados: Mutex::new(FrameAtual { bytes, seq: 1, tempo: 0, largura, altura, stride: l * 4, formato: Formato::Bgra, fechou: false }),
            chegou: Condvar::new(),
        })
    }

    fn decodifica(codec: Codec, dados: &[u8], rotulo: &str) {
        let formato = match codec {
            Codec::H264 => "h264",
            Codec::H265 => "hevc",
        };
        let caminho = std::env::temp_dir().join(format!("sidespan_roundtrip_{}_{}.{}", rotulo, std::process::id(), formato));
        std::fs::write(&caminho, dados).expect("gravar bitstream em /tmp");
        let saida = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", formato, "-i"])
            .arg(&caminho)
            .args(["-f", "null", "-"])
            .output()
            .expect("chamar o ffmpeg CLI");
        let _ = std::fs::remove_file(&caminho);
        assert!(saida.status.success(), "ffmpeg não decodificou {formato} ({rotulo}): {}", String::from_utf8_lossy(&saida.stderr));
    }

    fn codifica_e_valida(codec: Codec, mut cod: Codificador, rotulo: &str) {
        let pacotes = Arc::new(Mutex::new(Vec::<Pacote>::new()));
        let alvo = pacotes.clone();
        cod.entrega = Box::new(move |p| alvo.lock().unwrap().push(p));
        let gpu = Gpu::abrir().unwrap();
        let (l, a) = (1280u32, 720u32);
        let mut conv = Conversor::novo(&gpu, (l, a), (l, a), 30).unwrap();
        for i in 0..5i64 {
            let quadro = fonte_gradiente(l, a, (i * 17) as u8);
            let nv12 = conv.converter(&quadro).unwrap();
            let chave = i == 0 || i == 3;
            let aceito = cod.enviar(&nv12, i * 33_333_333, chave).unwrap();
            assert!(aceito || i > 0, "o primeiro quadro deveria ser aceito");
        }
        let pacotes = pacotes.lock().unwrap().clone();
        assert!(pacotes.len() >= 3, "esperava ao menos 3 pacotes de {rotulo}, vieram {}", pacotes.len());
        let chaves = pacotes.iter().filter(|p| p.chave).count();
        assert!(chaves >= 1, "{rotulo} não produziu pacote chave");
        let tamanho_chave = pacotes.iter().filter(|p| p.chave).map(|p| p.dados.len()).max().unwrap_or(0);
        assert!(tamanho_chave >= 200, "{rotulo}: pacote chave pequeno demais ({tamanho_chave} bytes)");
        let total: usize = pacotes.iter().map(|p| p.dados.len()).sum();
        assert!((1000..2_000_000).contains(&total), "{rotulo}: total de bytes implausível ({total})");
        for p in &pacotes {
            assert!(!p.dados.is_empty() && p.dados.len() < 2_000_000, "{rotulo}: pacote com tamanho implausível ({})", p.dados.len());
        }
        let juntos: Vec<u8> = pacotes.iter().flat_map(|p| p.dados.iter().copied()).collect();
        decodifica(codec, &juntos, rotulo);
    }

    #[test]
    fn h264_e_h265_codificam_e_decodificam() {
        let gpu = Gpu::abrir().unwrap();
        for codec in [Codec::H264, Codec::H265] {
            let c = Config { codec, tamanho: (1280, 720), fps: 30, kbps: 4000 };
            if !existe(&gpu, codec) { continue; }
            let cod = Codificador::novo(&gpu, &c, |_| {}).expect("abrir o codificador escolhido");
            codifica_e_valida(codec, cod, &format!("{codec:?}_novo"));
        }
    }

    #[test]
    fn todos_os_candidatos_que_abrem_fazem_roundtrip() {
        ffmpeg::init().unwrap();
        for codec in [Codec::H264, Codec::H265] {
            for nome in candidatos(codec) {
                let c = Config { codec, tamanho: (1280, 720), fps: 30, kbps: 4000 };
                let Ok((enc, formato)) = abrir(nome, &c) else { continue };
                let cod = Codificador::montar(enc, c.tamanho, formato, Box::new(|_| {}));
                codifica_e_valida(codec, cod, nome);
            }
        }
    }

    #[test]
    fn recusa_dimensao_impar() {
        let gpu = Gpu::abrir().unwrap();
        let c = Config { codec: Codec::H264, tamanho: (1279, 720), fps: 30, kbps: 4000 };
        assert!(Codificador::novo(&gpu, &c, |_| {}).is_err());
    }

    #[test]
    fn nivel_acompanha_resolucao_e_fps() {
        let cfg = |codec, tamanho, fps| Config { codec, tamanho, fps, kbps: 4000 };
        assert_eq!(nivel(&cfg(Codec::H265, (1280, 720), 60)), "3.1");
        assert_eq!(nivel(&cfg(Codec::H265, (1920, 1080), 60)), "4.0");
        assert_eq!(nivel(&cfg(Codec::H265, (1920, 1080), 120)), "4.1");
        assert_eq!(nivel(&cfg(Codec::H264, (1280, 720), 60)), "4.0");
        assert_eq!(nivel(&cfg(Codec::H264, (1920, 1080), 60)), "4.2");
        assert_eq!(nivel(&cfg(Codec::H264, (1920, 1080), 120)), "5.1");
    }

    #[test]
    fn nvenc_abre_em_1080p120_e_720p60() {
        ffmpeg::init().unwrap();
        for (codec, nome) in [(Codec::H265, "hevc_nvenc"), (Codec::H264, "h264_nvenc")] {
            if ffmpeg::encoder::find_by_name(nome).is_none() { continue; }
            for (tamanho, fps) in [((1920, 1080), 120), ((1280, 720), 60)] {
                let c = Config { codec, tamanho, fps, kbps: 20000 };
                if let Err(e) = abrir(nome, &c) {
                    panic!("{nome} não abriu em {tamanho:?}@{fps}: {e}");
                }
            }
        }
    }

    fn quadros_sinteticos(tamanho: (u32, u32), quantidade: usize) -> Vec<Nv12> {
        let (l, a) = (tamanho.0 as usize, tamanho.1 as usize);
        (0..quantidade)
            .map(|i| {
                let mut y = vec![0u8; l * a];
                for (p, v) in y.iter_mut().enumerate() {
                    *v = (((p % l) + (p / l) + i * 17) % 256) as u8;
                }
                Nv12 { y, uv: vec![128u8; l * (a / 2)], largura: tamanho.0, altura: tamanho.1 }
            })
            .collect()
    }

    fn medir_taxa(mut cod: Codificador, nome: &str, quadros: &[Nv12], fps: u32) {
        let inicio = std::time::Instant::now();
        for (i, q) in quadros.iter().enumerate() {
            cod.enviar(q, i as i64 * 1_000_000_000 / fps as i64, i == 0).unwrap();
        }
        let decorrido = inicio.elapsed().as_secs_f64();
        let n = quadros.len() as f64;
        eprintln!(
            "[taxa] {nome}: {} quadros em {:.1} ms -> {:.2} ms/quadro, {:.1} fps",
            quadros.len(),
            decorrido * 1000.0,
            decorrido * 1000.0 / n,
            n / decorrido
        );
    }

    #[test]
    fn mede_taxa_do_encoder() {
        ffmpeg::init().unwrap();
        for (tamanho, fps, kbps) in [((1920u32, 1080u32), 120u32, 20000u32), ((1280, 720), 60, 8000)] {
            let quadros = quadros_sinteticos(tamanho, fps as usize);
            for (codec, nome) in [
                (Codec::H265, "hevc_nvenc"),
                (Codec::H265, "libx265"),
                (Codec::H264, "h264_nvenc"),
                (Codec::H264, "libx264"),
            ] {
                let c = Config { codec, tamanho, fps, kbps };
                if let Ok((enc, formato)) = abrir(nome, &c) {
                    let cod = Codificador::montar(enc, tamanho, formato, Box::new(|_| {}));
                    medir_taxa(cod, &format!("{nome} {tamanho:?}@{fps}"), &quadros, fps);
                }
            }
        }
    }

}
