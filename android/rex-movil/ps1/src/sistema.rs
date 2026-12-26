//! Lo que cambia entre Android/Linux y Windows: el reloj, leer un archivo en un sitio y la prioridad. Firmado: CAZU
#[cfg(unix)]
pub use std::os::unix::fs::FileExt as EnSitio;

/// Reloj monótono, en ns. En Android es el mismo de `System.nanoTime()`.
#[cfg(unix)]
pub fn ns() -> i64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t); }
    t.tv_sec as i64 * 1_000_000_000 + t.tv_nsec as i64
}
/// Este hilo, después de los del juego.
#[cfg(unix)]
pub fn sin_prisa() { unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10); } }

#[cfg(windows)]
pub fn ns() -> i64 {
    static CERO: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    // Nunca 0: en REX quiere decir «sin hora».
    CERO.get_or_init(std::time::Instant::now).elapsed().as_nanos() as i64 + 1
}
#[cfg(windows)]
pub fn sin_prisa() {
    #[link(name = "kernel32")]
    extern "system" { fn GetCurrentThread() -> isize; fn SetThreadPriority(h: isize, p: i32) -> i32; }
    unsafe { SetThreadPriority(GetCurrentThread(), -1); }
}
#[cfg(windows)]
pub trait EnSitio {
    fn read_at(&self, b: &mut [u8], en: u64) -> std::io::Result<usize>;
    fn write_all_at(&self, b: &[u8], en: u64) -> std::io::Result<()>;
}
#[cfg(windows)]
impl EnSitio for std::fs::File {
    fn read_at(&self, b: &mut [u8], en: u64) -> std::io::Result<usize> { std::os::windows::fs::FileExt::seek_read(self, b, en) }
    fn write_all_at(&self, mut b: &[u8], mut en: u64) -> std::io::Result<()> {
        while !b.is_empty() {
            let n = std::os::windows::fs::FileExt::seek_write(self, b, en)?;
            if n == 0 { return Err(std::io::ErrorKind::WriteZero.into()) }
            (b, en) = (&b[n..], en + n as u64);
        }
        Ok(())
    }
}
