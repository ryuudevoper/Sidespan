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

#[cfg(target_os = "linux")]
pub fn agora() -> i64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static INICIO: OnceLock<Instant> = OnceLock::new();
    INICIO.get_or_init(Instant::now).elapsed().as_nanos() as i64 / 100
}
