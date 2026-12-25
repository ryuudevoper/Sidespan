//! Placa de vídeo: dispositivo Direct3D 11 e conversão BGRA → NV12, sem passar pela memória do PC.

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, Result};

pub struct Gpu {
    pub dev: ID3D11Device,
    pub ctx: ID3D11DeviceContext,
    pub luid: LUID,
}

impl Gpu {
    /// Abre a placa mais forte do PC, ignorando o renderizador por software.
    pub fn abrir() -> Result<Gpu> {
        unsafe {
            let fabrica: IDXGIFactory6 = CreateDXGIFactory1()?;
            let mut i = 0;
            loop {
                let placa: IDXGIAdapter1 = fabrica.EnumAdapterByGpuPreference(i, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)?;
                i += 1;
                let desc = placa.GetDesc1()?;
                if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                    continue;
                }
                let (mut dev, mut ctx) = (None, None);
                D3D11CreateDevice(
                    &placa, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                    None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx),
                )?;
                let (dev, ctx): (ID3D11Device, ID3D11DeviceContext) = (dev.unwrap(), ctx.unwrap());
                let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
                // Um jogo pode ocupar a placa inteira; a conversão é minúscula e não pode ficar no fim da fila.
                let _ = dev.cast::<IDXGIDevice>()?.SetGPUThreadPriority(7);
                return Ok(Gpu { dev, ctx, luid: desc.AdapterLuid });
            }
        }
    }

    pub fn textura(&self, w: u32, h: u32, formato: DXGI_FORMAT, uso: u32) -> Result<ID3D11Texture2D> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: formato,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT, BindFlags: uso, CPUAccessFlags: 0, MiscFlags: 0,
        };
        let mut t = None;
        unsafe { self.dev.CreateTexture2D(&desc, None, Some(&mut t))? };
        Ok(t.unwrap())
    }
}

/// Converte o quadro da área de trabalho para o formato que o codificador da placa entende.
pub struct Conversor {
    video: ID3D11VideoDevice,
    ctx: ID3D11VideoContext1,
    lista: ID3D11VideoProcessorEnumerator,
    proc: ID3D11VideoProcessor,
    saidas: Vec<(ID3D11Texture2D, ID3D11VideoProcessorOutputView)>,
    vez: usize,
}

impl Conversor {
    /// O codificador segura alguns quadros por vez; com 8 texturas nenhuma é sobrescrita em uso.
    const SAIDAS: usize = 8;

    pub fn novo(gpu: &Gpu, entrada: (u32, u32), saida: (u32, u32), fps: u32) -> Result<Conversor> {
        unsafe {
            let video: ID3D11VideoDevice = gpu.dev.cast()?;
            let ctx: ID3D11VideoContext1 = gpu.ctx.cast()?;
            let taxa = DXGI_RATIONAL { Numerator: fps, Denominator: 1 };
            let desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: taxa, InputWidth: entrada.0, InputHeight: entrada.1,
                OutputFrameRate: taxa, OutputWidth: saida.0, OutputHeight: saida.1,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            };
            let lista = video.CreateVideoProcessorEnumerator(&desc)?;
            let proc = video.CreateVideoProcessor(&lista, 0)?;
            ctx.VideoProcessorSetStreamFrameFormat(&proc, 0, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
            // Sem "melhorias" automáticas do driver: elas borram texto e gastam placa.
            ctx.VideoProcessorSetStreamAutoProcessingMode(&proc, 0, false);
            ctx.VideoProcessorSetStreamColorSpace1(&proc, 0, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709);
            ctx.VideoProcessorSetOutputColorSpace1(&proc, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709);

            let mut saidas = Vec::new();
            for _ in 0..Self::SAIDAS {
                let t = gpu.textura(saida.0, saida.1, DXGI_FORMAT_NV12, (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_VIDEO_ENCODER.0) as u32)
                    .or_else(|_| gpu.textura(saida.0, saida.1, DXGI_FORMAT_NV12, D3D11_BIND_RENDER_TARGET.0 as u32))?;
                let d = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC { ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D, ..Default::default() };
                let mut v = None;
                video.CreateVideoProcessorOutputView(&t, &lista, &d, Some(&mut v))?;
                saidas.push((t, v.unwrap()));
            }
            Ok(Conversor { video, ctx, lista, proc, saidas, vez: 0 })
        }
    }

    pub fn converter(&mut self, origem: &ID3D11Texture2D) -> Result<ID3D11Texture2D> {
        unsafe {
            let d = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC { ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D, ..Default::default() };
            let mut entrada = None;
            self.video.CreateVideoProcessorInputView(origem, &self.lista, &d, Some(&mut entrada))?;
            let mut fluxo = D3D11_VIDEO_PROCESSOR_STREAM { Enable: true.into(), pInputSurface: std::mem::ManuallyDrop::new(entrada), ..Default::default() };
            let (t, v) = &self.saidas[self.vez];
            self.vez = (self.vez + 1) % self.saidas.len();
            let r = self.ctx.VideoProcessorBlt(&self.proc, v, 0, std::slice::from_ref(&fluxo));
            std::mem::ManuallyDrop::drop(&mut fluxo.pInputSurface);
            r.map(|_| t.clone())
        }
    }
}
