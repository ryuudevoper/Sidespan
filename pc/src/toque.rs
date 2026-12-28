//! Transforma os dedos no celular em toque de verdade no Windows: rolagem, pinça e segurar funcionam.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::Pointer::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::protocolo::{Dedo, Fase};

/// Canto superior esquerdo da área de trabalho inteira. Fica negativo com uma tela à esquerda ou acima da principal.
fn origem() -> POINT {
    unsafe { POINT { x: GetSystemMetrics(SM_XVIRTUALSCREEN), y: GetSystemMetrics(SM_YVIRTUALSCREEN) } }
}

/// O Windows conta a posição do toque injetado a partir da `origem`, e não do monitor principal.
fn ponto(d: &Dedo, a: RECT, origem: POINT) -> POINT {
    let em = |v: u16, ini: i32, fim: i32| ini + (v as i64 * (fim - ini - 1) as i64 / 65535) as i32;
    POINT { x: em(d.x, a.left, a.right) - origem.x, y: em(d.y, a.top, a.bottom) - origem.y }
}

fn contato(d: &Dedo, area: RECT, origem: POINT) -> POINTER_TYPE_INFO {
    let p = ponto(d, area, origem);
    let marcas = match d.fase {
        Fase::Desceu => POINTER_FLAG_DOWN | POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT,
        Fase::Moveu => POINTER_FLAG_UPDATE | POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT,
        Fase::Subiu => POINTER_FLAG_UP,
        Fase::Cancelou => POINTER_FLAG_UP | POINTER_FLAG_CANCELED,
    };
    let info = POINTER_INFO { pointerType: PT_TOUCH, pointerId: d.id as u32, pointerFlags: marcas, ptPixelLocation: p, ..Default::default() };
    POINTER_TYPE_INFO { r#type: PT_TOUCH, Anonymous: POINTER_TYPE_INFO_0 { touchInfo: POINTER_TOUCH_INFO { pointerInfo: info, ..Default::default() } } }
}

/// Atende os toques até o canal fechar. O Windows larga um dedo parado se não for lembrado dele,
/// por isso os contatos ativos são repetidos.
pub fn atender(fila: Receiver<Vec<Dedo>>, area: RECT) {
    let Ok(aparelho) = (unsafe { CreateSyntheticPointerDevice(PT_TOUCH, 10, POINTER_FEEDBACK_DEFAULT) }) else { return };
    let injetar = |d: &[Dedo]| {
        let o = origem();
        let v: Vec<_> = d.iter().map(|d| contato(d, area, o)).collect();
        if !v.is_empty() { unsafe { let _ = InjectSyntheticPointerInput(aparelho, &v); } }
    };
    let mut ativos: Vec<Dedo> = Vec::new();
    loop {
        match fila.recv_timeout(Duration::from_millis(if ativos.is_empty() { 1000 } else { 40 })) {
            Ok(novos) => {
                let quadro = juntar(&mut ativos, &novos);
                injetar(&quadro);
            }
            Err(RecvTimeoutError::Timeout) => injetar(&ativos),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // A conexão caiu com um dedo na tela: solta, para nada ficar "pressionado" no PC.
    for d in &mut ativos { d.fase = Fase::Cancelou; }
    injetar(&ativos);
    unsafe { DestroySyntheticPointerDevice(aparelho) };
}

/// Atualiza os dedos ativos e devolve o quadro a injetar, que precisa conter todos os contatos.
fn juntar(ativos: &mut Vec<Dedo>, novos: &[Dedo]) -> Vec<Dedo> {
    let mut quadro = Vec::new();
    for n in novos {
        let conhecido = ativos.iter().position(|a| a.id == n.id);
        let mut d = *n;
        match (n.fase, conhecido) {
            (Fase::Desceu, Some(_)) => d.fase = Fase::Moveu,
            (Fase::Moveu, None) => d.fase = Fase::Desceu,
            (Fase::Subiu | Fase::Cancelou, None) => continue,
            _ => {}
        }
        quadro.push(d);
        if let Some(i) = conhecido { ativos.remove(i); }
        if matches!(d.fase, Fase::Desceu | Fase::Moveu) { ativos.push(Dedo { fase: Fase::Moveu, ..d }); }
    }
    let faltam: Vec<_> = ativos.iter().filter(|a| !quadro.iter().any(|q| q.id == a.id)).copied().collect();
    quadro.extend(faltam);
    quadro
}
