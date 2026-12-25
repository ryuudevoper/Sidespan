//! Compressão de vídeo no circuito dedicado da placa, pela Media Foundation.
//! Serve para AMD, NVIDIA e Intel sem levar nenhuma biblioteca junto.

use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Variant::*;
use windows::core::{Error, GUID, HRESULT, Interface, Result};

use crate::gpu::Gpu;
use crate::idioma::t;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    H265,
    H264,
}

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

/// Quantos quadros o codificador já pediu e ainda não recebeu.
#[derive(Default)]
struct Pedidos {
    n: Mutex<(u32, bool)>,
    chegou: Condvar,
}

pub struct Codificador {
    mft: IMFTransform,
    ajuste: ICodecAPI,
    pedidos: Arc<Pedidos>,
    fio: Option<std::thread::JoinHandle<()>>,
    fps: u32,
    _gerente: IMFDXGIDeviceManager,
}

fn erro(texto: &str) -> Error {
    Error::new(HRESULT(0x80004005u32 as i32), texto)
}

fn u32v(v: u32) -> VARIANT {
    let mut x = VARIANT::default();
    unsafe {
        let i = &mut *x.Anonymous.Anonymous;
        i.vt = VT_UI4;
        i.Anonymous.ulVal = v;
    }
    x
}

fn boolv(v: bool) -> VARIANT {
    let mut x = VARIANT::default();
    unsafe {
        let i = &mut *x.Anonymous.Anonymous;
        i.vt = VT_BOOL;
        i.Anonymous.boolVal = if v { windows::Win32::Foundation::VARIANT_TRUE } else { windows::Win32::Foundation::VARIANT_FALSE };
    }
    x
}

fn par(a: u32, b: u32) -> u64 {
    ((a as u64) << 32) | b as u64
}

/// Procura o codificador da placa certa; em PC com duas placas, o da outra não aceitaria nossas texturas.
fn procurar(gpu: &Gpu, sub: GUID) -> Result<IMFActivate> {
    unsafe {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 1)?;
        let attrs = attrs.unwrap();
        let luid = std::slice::from_raw_parts(&gpu.luid as *const _ as *const u8, 8);
        attrs.SetBlob(&MFT_ENUM_ADAPTER_LUID, luid)?;
        let saida = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: sub };
        let (mut lista, mut n) = (std::ptr::null_mut(), 0u32);
        MFTEnum2(MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER, None, Some(&saida), &attrs, &mut lista, &mut n)?;
        let mut achado = None;
        for i in 0..n as usize {
            let a = std::ptr::read(lista.add(i));
            if achado.is_none() {
                achado = a;
            }
        }
        CoTaskMemFree(Some(lista as *const _));
        achado.ok_or_else(|| erro(t("sem codificador de vídeo compatível.", "no compatible video encoder.", "sin codificador de vídeo compatible.")))
    }
}

/// A placa deste PC comprime nesse formato?
pub fn existe(gpu: &Gpu, codec: Codec) -> bool { procurar(gpu, formato(codec)).is_ok() }

fn formato(codec: Codec) -> GUID {
    match codec { Codec::H265 => MFVideoFormat_HEVC, Codec::H264 => MFVideoFormat_H264 }
}

impl Codificador {
    pub fn novo(gpu: &Gpu, c: &Config, mut entrega: impl FnMut(Pacote) + Send + 'static) -> Result<Codificador> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
            let sub = formato(c.codec);
            let mft: IMFTransform = procurar(gpu, sub)?.ActivateObject()?;
            let attrs = mft.GetAttributes()?;
            attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)?;
            let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);

            let (mut token, mut gerente) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut gerente)?;
            let gerente: IMFDXGIDeviceManager = gerente.unwrap();
            gerente.ResetDevice(&gpu.dev, token)?;
            mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, gerente.as_raw() as usize)?;

            let ajuste: ICodecAPI = mft.cast()?;
            // O que o driver não conhecer é ignorado: o padrão dele também funciona.
            let ajustar = |k: &GUID, v: VARIANT| drop(ajuste.SetValue(k, &v));
            ajustar(&CODECAPI_AVLowLatencyMode, boolv(true));
            ajustar(&CODECAPI_AVEncCommonLowLatency, boolv(true));
            ajustar(&CODECAPI_AVEncCommonRateControlMode, u32v(eAVEncCommonRateControlMode_CBR.0 as u32));
            ajustar(&CODECAPI_AVEncCommonMeanBitRate, u32v(c.kbps * 1000));
            ajustar(&CODECAPI_AVEncMPVDefaultBPictureCount, u32v(0));
            // Quadro completo só quando o celular pede: sem picos periódicos de dados no cabo.
            ajustar(&CODECAPI_AVEncMPVGOPSize, u32v(c.fps * 600));

            let s = MFCreateMediaType()?;
            s.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            s.SetGUID(&MF_MT_SUBTYPE, &sub)?;
            s.SetUINT32(&MF_MT_AVG_BITRATE, c.kbps * 1000)?;
            s.SetUINT64(&MF_MT_FRAME_SIZE, par(c.tamanho.0, c.tamanho.1))?;
            s.SetUINT64(&MF_MT_FRAME_RATE, par(c.fps, 1))?;
            s.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par(1, 1))?;
            s.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            s.SetUINT32(&MF_MT_MPEG2_PROFILE, match c.codec {
                Codec::H265 => eAVEncH265VProfile_Main_420_8.0 as u32,
                Codec::H264 => eAVEncH264VProfile_High.0 as u32,
            })?;
            cores(&s)?;
            mft.SetOutputType(0, &s, 0)?;

            let e = MFCreateMediaType()?;
            e.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            e.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
            e.SetUINT64(&MF_MT_FRAME_SIZE, par(c.tamanho.0, c.tamanho.1))?;
            e.SetUINT64(&MF_MT_FRAME_RATE, par(c.fps, 1))?;
            e.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par(1, 1))?;
            e.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            cores(&e)?;
            mft.SetInputType(0, &e, 0)?;

            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;

            // Este fio só escuta o codificador: cada quadro pronto sai na hora, mesmo que nenhum outro entre.
            let pedidos = Arc::new(Pedidos::default());
            let (p, m) = (pedidos.clone(), Fio(mft.clone()));
            let fio = std::thread::Builder::new().name("codificador".into()).spawn(move || {
                let m = m;
                let _ = escutar(&m.0, &p, &mut entrega);
                p.n.lock().unwrap().1 = true;
                p.chegou.notify_all();
            }).map_err(|e| erro(&e.to_string()))?;
            Ok(Codificador { mft, ajuste, pedidos, fio: Some(fio), fps: c.fps, _gerente: gerente })
        }
    }

    /// Entrega um quadro ao codificador. `false` = ele está ocupado e o quadro foi pulado.
    pub fn enviar(&self, textura: &ID3D11Texture2D, tempo: i64, chave: bool) -> Result<bool> {
        {
            let g = self.pedidos.n.lock().unwrap();
            let espera = Duration::from_micros(1_000_000 / self.fps as u64);
            let (mut g, _) = self.pedidos.chegou.wait_timeout_while(g, espera, |(n, fim)| *n == 0 && !*fim).unwrap();
            if g.1 {
                return Err(erro(t("o codificador de vídeo parou.", "the video encoder stopped.", "el codificador de vídeo se detuvo.")));
            }
            if g.0 == 0 {
                return Ok(false);
            }
            g.0 -= 1;
        }
        unsafe {
            if chave {
                let _ = self.ajuste.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &u32v(1));
            }
            let buf = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, textura, 0, false)?;
            buf.SetCurrentLength(buf.GetMaxLength()?)?;
            let am = MFCreateSample()?;
            am.AddBuffer(&buf)?;
            am.SetSampleTime(tempo)?;
            am.SetSampleDuration(10_000_000 / self.fps as i64)?;
            self.mft.ProcessInput(0, &am, 0)?;
        }
        Ok(true)
    }

    pub fn taxa(&self, kbps: u32) {
        unsafe {
            let _ = self.ajuste.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &u32v(kbps * 1000));
        }
    }
}

impl Drop for Codificador {
    fn drop(&mut self) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            if let Ok(s) = self.mft.cast::<IMFShutdown>() {
                let _ = s.Shutdown();
            }
        }
        if let Some(f) = self.fio.take() {
            let _ = f.join();
        }
    }
}

/// Interface COM usada em mais de um fio. Codificadores assíncronos da Media Foundation são livres de apartamento.
struct Fio(IMFTransform);
unsafe impl Send for Fio {}

unsafe fn cores(t: &IMFMediaType) -> Result<()> {
    unsafe {
        t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)
    }
}

fn escutar(mft: &IMFTransform, pedidos: &Pedidos, entrega: &mut impl FnMut(Pacote)) -> Result<()> {
    unsafe {
        let eventos: IMFMediaEventGenerator = mft.cast()?;
        let info = mft.GetOutputStreamInfo(0)?;
        let ele_aloca = info.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32 != 0;
        loop {
            let tipo = eventos.GetEvent(MEDIA_EVENT_GENERATOR_GET_EVENT_FLAGS(0))?.GetType()?;
            if tipo == METransformNeedInput.0 as u32 {
                pedidos.n.lock().unwrap().0 += 1;
                pedidos.chegou.notify_all();
            } else if tipo == METransformHaveOutput.0 as u32 {
                let nossa = if ele_aloca { None } else {
                    let s = MFCreateSample()?;
                    s.AddBuffer(&MFCreateMemoryBuffer(info.cbSize)?)?;
                    Some(s)
                };
                let mut saida = [MFT_OUTPUT_DATA_BUFFER { pSample: ManuallyDrop::new(nossa), ..Default::default() }];
                let mut estado = 0;
                let r = mft.ProcessOutput(0, &mut saida, &mut estado);
                let am = ManuallyDrop::take(&mut saida[0].pSample);
                ManuallyDrop::drop(&mut saida[0].pEvents);
                match r {
                    Ok(()) => {}
                    // O driver ajustou o formato de saída por conta própria: basta aceitar.
                    Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                        mft.SetOutputType(0, &mft.GetOutputAvailableType(0, 0)?, 0)?;
                        continue;
                    }
                    Err(e) => return Err(e),
                }
                let Some(am) = am else { continue };
                let chave = am.GetUINT32(&MFSampleExtension_CleanPoint).unwrap_or(0) != 0;
                let tempo = am.GetSampleTime()?;
                let buf = am.ConvertToContiguousBuffer()?;
                let (mut p, mut n) = (std::ptr::null_mut(), 0);
                buf.Lock(&mut p, None, Some(&mut n))?;
                let dados = std::slice::from_raw_parts(p, n as usize).to_vec();
                buf.Unlock()?;
                entrega(Pacote { dados, tempo, chave });
            }
        }
    }
}
