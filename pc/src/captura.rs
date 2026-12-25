//! Captura de um monitor pela Windows.Graphics.Capture. O Windows só entrega quadro quando algo muda,
//! então uma tela parada não custa nada.

use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::time::Duration;

use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::core::{Interface, Result, factory};

use crate::gpu::Gpu;

pub enum Quadro {
    /// `tempo` é o relógio do Windows (100 ns) no instante em que a imagem foi composta.
    Novo { tempo: i64 },
    Parado,
    /// O monitor mudou de tamanho ou sumiu: é preciso remontar a captura.
    Mudou,
}

pub struct Captura {
    pub tamanho: (u32, u32),
    /// Último quadro. É cópia nossa para poder reenviar com a tela parada e devolver logo o do Windows.
    pub textura: ID3D11Texture2D,
    ctx: ID3D11DeviceContext,
    pool: Direct3D11CaptureFramePool,
    sessao: GraphicsCaptureSession,
    sinal: Receiver<bool>,
}

impl Captura {
    pub fn abrir(gpu: &Gpu, monitor: HMONITOR, fps: u32) -> Result<Captura> {
        unsafe {
            let fabrica = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
            let item: GraphicsCaptureItem = fabrica.CreateForMonitor(monitor)?;
            let tam = item.Size()?;
            let dev: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&gpu.dev.cast::<IDXGIDevice>()?)?.cast()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&dev, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, tam)?;

            let (avisa, sinal) = sync_channel::<bool>(4);
            let fechou = avisa.clone();
            pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
                let _ = avisa.try_send(true);
                Ok(())
            }))?;
            item.Closed(&TypedEventHandler::new(move |_, _| {
                let _ = fechou.try_send(false);
                Ok(())
            }))?;

            let sessao = pool.CreateCaptureSession(&item)?;
            // Recursos que dependem da versão do Windows: se faltarem, a captura funciona igual.
            let _ = sessao.SetIsBorderRequired(false);
            let _ = sessao.SetIsCursorCaptureEnabled(true);
            // Meio quadro de folga: pedir o intervalo exato faria o Windows pular quadros por arredondamento.
            let _ = sessao.SetMinUpdateInterval(TimeSpan::from_ticks(5_000_000 / fps as i64));

            let tamanho = (tam.Width as u32, tam.Height as u32);
            let textura = gpu.textura(tamanho.0, tamanho.1, DXGI_FORMAT_B8G8R8A8_UNORM, (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32)?;
            sessao.StartCapture()?;
            Ok(Captura { tamanho, textura, ctx: gpu.ctx.clone(), pool, sessao, sinal })
        }
    }

    pub fn esperar(&self, prazo: Duration) -> Result<Quadro> {
        match self.sinal.recv_timeout(prazo) {
            Ok(true) => {}
            Ok(false) | Err(RecvTimeoutError::Disconnected) => return Ok(Quadro::Mudou),
            Err(RecvTimeoutError::Timeout) => return Ok(Quadro::Parado),
        }
        // Se acumulou, só o mais recente interessa.
        let mut ultimo = None;
        while let Ok(q) = self.pool.TryGetNextFrame() {
            ultimo = Some(q);
        }
        let Some(q) = ultimo else { return Ok(Quadro::Parado) };
        let SizeInt32 { Width, Height } = q.ContentSize()?;
        if (Width as u32, Height as u32) != self.tamanho {
            return Ok(Quadro::Mudou);
        }
        let tempo = q.SystemRelativeTime()?.ticks();
        unsafe {
            let t: ID3D11Texture2D = q.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
            self.ctx.CopyResource(&self.textura, &t);
        }
        let _ = q.Close();
        Ok(Quadro::Novo { tempo })
    }
}

impl Drop for Captura {
    fn drop(&mut self) {
        let _ = self.sessao.Close();
        let _ = self.pool.Close();
    }
}
