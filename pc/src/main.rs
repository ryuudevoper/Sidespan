#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adb;
mod ajustes;
mod captura;
mod codificador;
mod gerente;
mod gpu;
mod idioma;
mod modo_exato;
mod pecas;
mod protocolo;
mod relogio;
mod tela_virtual;
mod tema;
mod toque;
mod transmissao;
mod ui;

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow};
use windows::core::w;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str).unwrap_or_default();
    match arg(0) {
        modo_exato::ARGUMENTO => {
            let ok = matches!((arg(1).parse(), arg(2).parse()), (Ok(w), Ok(h)) if modo_exato::aplicar(w, h));
            std::process::exit(!ok as i32);
        }
        _ => {
            // Uma janela só: abrir de novo traz a que já existe.
            let _trava = unsafe { CreateMutexW(None, false, w!("Local\\vip.nyxz.sidespan")) };
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                unsafe { if let Ok(j) = FindWindowW(None, w!("Sidespan")) { let _ = ShowWindow(j, SW_RESTORE); let _ = SetForegroundWindow(j); } }
                return;
            }
            let _ = ui::abrir();
        }
    }
}
