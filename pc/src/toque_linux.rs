//! Transforma os dedos no celular em toque de verdade no Linux, pelo RemoteDesktop do portal:
//! o mesmo stream do monitor virtual recebe o toque, sem root e sem /dev/uinput.
//! No KDE 6.x o portal não envia o evento de "frame" dos toques e nada chega ao app;
//! nesse caso o dedo principal vira ponteiro com botão esquerdo, que funciona igual para clicar e arrastar.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use crate::protocolo::{Dedo, Fase};
use crate::tela_virtual::Portal;

fn posicao(d: &Dedo, tamanho: (u32, u32)) -> (f64, f64) {
    let x = d.x as f64 * (tamanho.0.saturating_sub(1)) as f64 / 65535.0;
    let y = d.y as f64 * (tamanho.1.saturating_sub(1)) as f64 / 65535.0;
    (x.max(0.0), y.max(0.0))
}

/// Atende os toques até o canal fechar.
pub fn atender(fila: Receiver<Vec<Dedo>>, portal: Arc<Portal>) {
    let tamanho = portal.tamanho;
    let mut apertado = false;
    let mut pontos: HashMap<u32, (f64, f64)> = HashMap::new();
    loop {
        match fila.recv_timeout(Duration::from_millis(if pontos.is_empty() { 1000 } else { 40 })) {
            Ok(novos) => {
                for d in &novos {
                    let slot = d.id as u32;
                    let (x, y) = posicao(d, tamanho);
                    let anterior = pontos.get(&slot).copied();
                    match d.fase {
                        Fase::Desceu | Fase::Moveu => { pontos.insert(slot, (x, y)); }
                        Fase::Subiu | Fase::Cancelou => { pontos.remove(&slot); }
                    }
                    if pontos.len() >= 2 {
                        // Dois dedos: rolagem. O dedo principal deixa de mover o ponteiro.
                        if apertado {
                            portal.botao_ponteiro(false);
                            apertado = false;
                        }
                        if d.fase == Fase::Moveu
                            && let Some((_, ay)) = anterior
                        {
                            let dy = y - ay;
                            if dy.abs() >= 0.5 { portal.rolar(0.0, dy * 2.0); }
                        }
                        continue;
                    }
                    if slot != 0 { continue; }
                    match d.fase {
                        Fase::Desceu => {
                            portal.mover_ponteiro(x, y);
                            portal.botao_ponteiro(true);
                            apertado = true;
                        }
                        Fase::Moveu => portal.mover_ponteiro(x, y),
                        Fase::Subiu | Fase::Cancelou => {
                            if apertado {
                                portal.botao_ponteiro(false);
                                apertado = false;
                            }
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // A conexão caiu com um dedo na tela: solta, para nada ficar "pressionado" no PC.
    if apertado {
        portal.botao_ponteiro(false);
    }
}
