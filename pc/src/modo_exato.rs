//! Ensina ao driver a resolução exata do celular. O driver só lê isso do registro da máquina,
//! então esta é a única parte que pede permissão de administrador, uma vez, e só quando o usuário clica.

use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::core::{PCWSTR, w};

use crate::idioma::t;

pub const ARGUMENTO: &str = "--ativar-resolucao";

fn largo(t: &str) -> Vec<u16> { t.encode_utf16().chain([0]).collect() }

/// Abre uma cópia elevada deste programa para fazer a mudança e espera ela terminar.
pub fn pedir((w, h): (u32, u32)) -> Result<(), String> {
    let exe = largo(&std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy());
    let args = largo(&format!("{ARGUMENTO} {w} {h}"));
    unsafe {
        let mut i = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: w!("runas"),
            lpFile: PCWSTR(exe.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), ..Default::default()
        };
        ShellExecuteExW(&mut i).map_err(|_| t("A permissão não foi concedida, então a resolução continua como estava.", "Permission was not granted, so the resolution stays as it was.", "No se concedió el permiso, así que la resolución sigue igual.").to_string())?;
        WaitForSingleObject(i.hProcess, INFINITE);
        let mut codigo = 1;
        let _ = GetExitCodeProcess(i.hProcess, &mut codigo);
        let _ = CloseHandle(i.hProcess);
        if codigo == 0 { Ok(()) } else { Err(t("O Windows não aceitou a nova resolução. Reinicie o PC e tente de novo.", "Windows did not accept the new resolution. Restart the PC and try again.", "Windows no aceptó la nueva resolución. Reinicia el PC e inténtalo de nuevo.").into()) }
    }
}

fn ler(chave: HKEY, vaga: u32, nome: PCWSTR) -> Option<u32> {
    let sub = largo(&vaga.to_string());
    let (mut v, mut n) = (0u32, 4u32);
    (unsafe { RegGetValueW(chave, PCWSTR(sub.as_ptr()), nome, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) } == ERROR_SUCCESS).then_some(v)
}

/// O driver tem 5 vagas. Reaproveita a do mesmo modo, depois uma livre; só então troca as duas primeiras.
fn vaga(ocupadas: &[Option<(u32, u32, u32)>], modo: (u32, u32, u32), reserva: u32) -> u32 {
    ocupadas.iter().position(|o| *o == Some(modo)).or_else(|| ocupadas.iter().position(Option::is_none)).map_or(reserva, |i| i as u32)
}

/// Roda na cópia elevada.
pub fn aplicar(w: u32, h: u32) -> bool {
    if !(640..=7680).contains(&w) || !(480..=4320).contains(&h) { return false; }
    unsafe {
        let mut raiz = HKEY::default();
        if RegCreateKeyExW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Parsec\\vdd"), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_READ | KEY_WRITE, None, &mut raiz, None) != ERROR_SUCCESS { return false; }
        let mut ok = true;
        for (reserva, hz) in [(0, 120), (1, 60)] {
            let ocupadas: Vec<_> = (0..5).map(|v| Some((ler(raiz, v, w!("width"))?, ler(raiz, v, w!("height"))?, ler(raiz, v, w!("hz"))?))).collect();
            let mut k = HKEY::default();
            let sub = largo(&vaga(&ocupadas, (w, h, hz), reserva).to_string());
            ok &= RegCreateKeyExW(raiz, PCWSTR(sub.as_ptr()), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut k, None) == ERROR_SUCCESS;
            for (nome, v) in [(w!("width"), w), (w!("height"), h), (w!("hz"), hz)] {
                ok &= RegSetValueExW(k, nome, None, REG_DWORD, Some(&v.to_le_bytes())) == ERROR_SUCCESS;
            }
            let _ = RegCloseKey(k);
        }
        let _ = RegCloseKey(raiz);
        // O driver só lê as vagas quando inicia.
        ok && Command::new("pnputil").args(["/restart-device", "/deviceid", "Root\\Parsec\\VDA"]).creation_flags(0x08000000).status().is_ok_and(|s| s.success())
    }
}
