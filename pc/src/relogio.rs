//! Relógio monotônico em unidades de 100 ns, o mesmo usado pela captura.

#[cfg(windows)]
pub fn agora() -> i64 {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let (mut t, mut f) = (0i64, 0i64);
    unsafe {
        let _ = QueryPerformanceCounter(&mut t);
        let _ = QueryPerformanceFrequency(&mut f);
    }
    (t as i128 * 10_000_000 / f.max(1) as i128) as i64
}

/// Enquanto existe, o Windows acorda este programa na hora pedida. Sem isso ele economiza energia de programas
/// fora da frente e arredonda toda espera para 15,6 ms, inclusive as do codificador: no máximo 64 quadros por segundo.
#[cfg(windows)]
pub struct Pontual;

#[cfg(windows)]
impl Pontual {
    pub fn ligar() -> Pontual {
        use windows::Win32::System::Threading::*;
        unsafe { windows::Win32::Media::timeBeginPeriod(1); }
        // O Windows 10 não conhece a segunda opção e recusa o pedido inteiro.
        if !economia(PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION) {
            economia(PROCESS_POWER_THROTTLING_EXECUTION_SPEED);
        }
        Pontual
    }
}

#[cfg(windows)]
impl Drop for Pontual {
    fn drop(&mut self) {
        economia(0);
        unsafe { windows::Win32::Media::timeEndPeriod(1); }
    }
}

/// Desliga as economias de energia em `quais`; as outras voltam a ficar por conta do Windows.
#[cfg(windows)]
fn economia(quais: u32) -> bool {
    use windows::Win32::System::Threading::*;
    let e = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: quais, StateMask: 0 };
    unsafe { SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &e as *const _ as _, size_of_val(&e) as u32) }.is_ok()
}

#[cfg(target_os = "linux")]
pub fn agora() -> i64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static INICIO: OnceLock<Instant> = OnceLock::new();
    INICIO.get_or_init(Instant::now).elapsed().as_nanos() as i64 / 100
}
