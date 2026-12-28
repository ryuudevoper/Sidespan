#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod adb;
mod ajustes;
#[cfg(windows)]
mod captura;
#[cfg(target_os = "linux")]
#[path = "captura_linux.rs"]
mod captura;
#[cfg(windows)]
mod codificador;
#[cfg(target_os = "linux")]
#[path = "codificador_linux.rs"]
mod codificador;
mod gerente;
#[cfg(windows)]
mod gpu;
#[cfg(target_os = "linux")]
#[path = "gpu_linux.rs"]
mod gpu;
mod idioma;
#[cfg(windows)]
mod modo_exato;
#[cfg(target_os = "linux")]
#[path = "modo_exato_linux.rs"]
mod modo_exato;
mod pecas;
mod protocolo;
mod relogio;
#[cfg(windows)]
mod tela_virtual;
#[cfg(target_os = "linux")]
#[path = "tela_virtual_linux.rs"]
mod tela_virtual;
mod tema;
#[cfg(windows)]
mod toque;
#[cfg(target_os = "linux")]
#[path = "toque_linux.rs"]
mod toque;
mod transmissao;
mod ui;

#[cfg(windows)]
fn uma_instancia() -> bool {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow};
    use windows::core::w;
    // Uma janela só: abrir de novo traz a que já existe.
    let _trava = unsafe { CreateMutexW(None, false, w!("Local\\vip.nyxz.sidespan")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { if let Ok(j) = FindWindowW(None, w!("Sidespan")) { let _ = ShowWindow(j, SW_RESTORE); let _ = SetForegroundWindow(j); } }
        return false;
    }
    true
}

#[cfg(target_os = "linux")]
fn uma_instancia() -> bool {
    use std::os::fd::AsRawFd;
    // Uma janela só: um segundo Sidespan vê a trava ocupada e sai.
    let pasta = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let caminho = pasta.join("sidespan.lock");
    let Ok(arquivo) = std::fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&caminho) else { return true };
    if unsafe { libc::flock(arquivo.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return false;
    }
    std::mem::forget(arquivo);
    true
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str).unwrap_or_default();
    match arg(0) {
        modo_exato::ARGUMENTO => {
            let ok = matches!((arg(1).parse(), arg(2).parse()), (Ok(w), Ok(h)) if modo_exato::aplicar(w, h));
            std::process::exit(!ok as i32);
        }
        _ => {
            if !uma_instancia() { return; }
            if let Err(e) = ui::abrir() { eprintln!("{e}"); }
        }
    }
}
