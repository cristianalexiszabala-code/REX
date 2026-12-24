//! rex-memscan: buscador de valores en memoria para el mod menu externo de REX.
//!
//! Funciona con cualquier juego (Unity IL2CPP incluido) **sin inyectar nada**:
//! lee y escribe la memoria del proceso con las APIs documentadas de Windows
//! (`OpenProcess`, `VirtualQueryEx`, `ReadProcessMemory`, `WriteProcessMemory`).
//! Solo para juegos de un jugador sin conexión ni anti-trampas.
//!
//! Flujo típico (como Cheat Engine, pero simple):
//! 1. `Scanner::first_scan(&proc, Value::I32(500))`  → miles de direcciones.
//! 2. Gastas dinero en el juego → `scanner.next_scan(&proc, Filter::Exact(Value::I32(450)))`.
//! 3. Repites hasta quedar con 1–5 direcciones → `write_value` o `Freezer::add`.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ValueType {
    U8,
    U16,
    I32,
    I64,
    F32,
    F64,
}

impl ValueType {
    pub fn size(self) -> usize {
        match self {
            ValueType::U8 => 1,
            ValueType::U16 => 2,
            ValueType::I32 | ValueType::F32 => 4,
            ValueType::I64 | ValueType::F64 => 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum Value {
    U8(u8),
    U16(u16),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

impl Value {
    pub fn ty(self) -> ValueType {
        match self {
            Value::U8(_) => ValueType::U8,
            Value::U16(_) => ValueType::U16,
            Value::I32(_) => ValueType::I32,
            Value::I64(_) => ValueType::I64,
            Value::F32(_) => ValueType::F32,
            Value::F64(_) => ValueType::F64,
        }
    }
    pub fn to_bytes(self) -> Vec<u8> {
        match self {
            Value::U8(v) => vec![v],
            Value::U16(v) => v.to_le_bytes().to_vec(),
            Value::I32(v) => v.to_le_bytes().to_vec(),
            Value::I64(v) => v.to_le_bytes().to_vec(),
            Value::F32(v) => v.to_le_bytes().to_vec(),
            Value::F64(v) => v.to_le_bytes().to_vec(),
        }
    }
    pub fn from_bytes(ty: ValueType, b: &[u8]) -> Option<Value> {
        Some(match ty {
            ValueType::U8 => Value::U8(*b.first()?),
            ValueType::U16 => Value::U16(u16::from_le_bytes(b.get(..2)?.try_into().ok()?)),
            ValueType::I32 => Value::I32(i32::from_le_bytes(b.get(..4)?.try_into().ok()?)),
            ValueType::I64 => Value::I64(i64::from_le_bytes(b.get(..8)?.try_into().ok()?)),
            ValueType::F32 => Value::F32(f32::from_le_bytes(b.get(..4)?.try_into().ok()?)),
            ValueType::F64 => Value::F64(f64::from_le_bytes(b.get(..8)?.try_into().ok()?)),
        })
    }
    fn as_f64(self) -> f64 {
        match self {
            Value::U8(v) => v as f64,
            Value::U16(v) => v as f64,
            Value::I32(v) => v as f64,
            Value::I64(v) => v as f64,
            Value::F32(v) => v as f64,
            Value::F64(v) => v,
        }
    }
    /// Igualdad para búsquedas: exacta en enteros; en decimales, ±0.01 (los juegos
    /// suelen mostrar 12.5 aunque en memoria haya 12.4999). Si se busca un número entero,
    /// también vale el decimal que redondeado o truncado da ese número (12,7 → «12» o «13»),
    /// como el modo «redondeado» de Cheat Engine.
    fn matches(self, other: Value) -> bool {
        match (self, other) {
            (Value::U8(a), Value::U8(b)) => a == b,
            (Value::U16(a), Value::U16(b)) => a == b,
            (Value::I32(a), Value::I32(b)) => a == b,
            (Value::I64(a), Value::I64(b)) => a == b,
            (a, b) => {
                let (a, b) = (a.as_f64(), b.as_f64());
                a.is_finite() && ((a - b).abs() < 0.01 || (b.fract() == 0.0 && (a.trunc() == b || a.round() == b)))
            }
        }
    }
}

/// Una zona de memoria del proceso que se puede leer y escribir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub base: u64,
    pub size: u64,
}

/// Acceso a la memoria de un proceso. En Windows lo implementa `WinProcess`;
/// en las pruebas, `FakeMemory`.
pub trait Memory {
    fn regions(&self) -> Vec<Region>;
    fn read(&self, addr: u64, buf: &mut [u8]) -> bool;
    fn write(&self, addr: u64, data: &[u8]) -> bool;
    /// Todas las zonas que se pueden LEER (también archivos mapeados y DLL), para
    /// el explorador de Unity. Por defecto, las mismas que `regions` (marcadas privadas).
    fn readable_regions(&self) -> Vec<ReadRegion> {
        self.regions().into_iter().map(|r| ReadRegion { base: r.base, size: r.size, private_rw: true }).collect()
    }
}

/// Zona legible. `private_rw` = memoria propia del juego que se puede escribir
/// (montón de il2cpp/Mono y del recolector de basura).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadRegion {
    pub base: u64,
    pub size: u64,
    pub private_rw: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
    Exact(Value),
    Increased,
    Decreased,
    Changed,
    Unchanged,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub addr: u64,
    pub value: Value,
}

pub struct Scanner {
    pub ty: ValueType,
    pub hits: Vec<Hit>,
    /// Límite de resultados para no llenar la RAM en la primera búsqueda.
    pub max_hits: usize,
    /// «Valor desconocido»: copia de la memoria (zona, bytes) hasta el primer filtro.
    /// Mientras exista, `hits` está vacío y cada valor alineado cuenta como resultado.
    pub foto: Option<Vec<(u64, Vec<u8>)>>,
    /// true = se llegó al límite y no se miró toda la memoria (hay que filtrar con «Siguiente»).
    pub recortado: bool,
}

/// Tope de la copia de memoria para «valor desconocido» (no llenar la RAM del PC).
pub const MAX_FOTO: u64 = 1 << 30;

const CHUNK: usize = 1 << 20; // 1 MiB, múltiplo de 8: ningún valor alineado cruza dos bloques
const PAGINA: usize = 4096;

impl Scanner {
    /// Primera búsqueda: recorre todas las zonas escribibles buscando `target`.
    /// `progress(hechos, total)` sirve para la barra de la interfaz.
    pub fn first_scan(mem: &dyn Memory, target: Value, mut progress: impl FnMut(u64, u64)) -> Scanner {
        let ty = target.ty();
        let size = ty.size();
        let regions = mem.regions();
        let total: u64 = regions.iter().map(|r| r.size).sum();
        let mut done = 0u64;
        let mut s = Scanner { ty, hits: Vec::new(), max_hits: 2_000_000, recortado: false, foto: None };
        let mut buf = vec![0u8; CHUNK];
        'outer: for r in regions {
            let mut off = 0u64;
            while off < r.size {
                let len = (r.size - off).min(CHUNK as u64) as usize;
                let addr = r.base + off;
                // Si falla el bloque entero (una página cambió o se liberó), no perderlo:
                // reintentar página por página (4 KiB) y buscar en las que sí se leen.
                let tramos: Vec<(usize, usize)> = if mem.read(addr, &mut buf[..len]) {
                    vec![(0, len)]
                } else {
                    (0..len)
                        .step_by(PAGINA)
                        .map(|p| (p, (p + PAGINA).min(len)))
                        .filter(|&(a, b)| mem.read(addr + a as u64, &mut buf[a..b]))
                        .collect()
                };
                for (a, b) in tramos {
                    let mut i = a;
                    while i + size <= b {
                        if let Some(v) = Value::from_bytes(ty, &buf[i..i + size]).filter(|v| v.matches(target)) {
                            s.hits.push(Hit { addr: addr + i as u64, value: v });
                            if s.hits.len() >= s.max_hits {
                                s.recortado = true;
                                break 'outer;
                            }
                        }
                        i += size; // valores alineados (así los guarda .NET/IL2CPP)
                    }
                }
                off += len as u64;
                done += len as u64;
                progress(done, total);
            }
        }
        s.hits.shrink_to_fit(); // el Vec crece al doble: soltar lo que sobró (hasta ~48 MB)
        s
    }

    /// Primera búsqueda sin número («valor desconocido»): guarda una copia de la memoria
    /// escribible (hasta `MAX_FOTO`) para compararla luego con «subió/bajó/cambió».
    pub fn first_scan_unknown(mem: &dyn Memory, ty: ValueType, mut progress: impl FnMut(u64, u64)) -> Scanner {
        let regions = mem.regions();
        let total: u64 = regions.iter().map(|r| r.size).sum::<u64>().min(MAX_FOTO);
        let (mut done, mut foto) = (0u64, Vec::new());
        'outer: for r in regions {
            let mut off = 0u64;
            while off < r.size {
                if done >= MAX_FOTO {
                    break 'outer;
                }
                let len = (r.size - off).min(CHUNK as u64) as usize;
                let mut buf = vec![0u8; len];
                if mem.read(r.base + off, &mut buf) {
                    foto.push((r.base + off, buf));
                } else {
                    for p in (0..len).step_by(PAGINA) {
                        let mut b = vec![0u8; PAGINA.min(len - p)];
                        if mem.read(r.base + off + p as u64, &mut b) {
                            foto.push((r.base + off + p as u64, b));
                        }
                    }
                }
                off += len as u64;
                done += len as u64;
                progress(done.min(total), total);
            }
        }
        Scanner { ty, hits: Vec::new(), max_hits: 2_000_000, recortado: done >= MAX_FOTO, foto: Some(foto) }
    }

    /// Cuántos resultados hay (con «valor desconocido», todos los valores de la copia).
    pub fn total(&self) -> usize {
        match &self.foto {
            Some(f) => f.iter().map(|(_, b)| b.len() / self.ty.size()).sum(),
            None => self.hits.len(),
        }
    }

    /// Primer filtro tras «valor desconocido»: compara la copia con la memoria de ahora.
    fn filtrar_foto(&mut self, mem: &dyn Memory, filter: Filter) {
        let Some(foto) = self.foto.take() else { return };
        self.recortado = false;
        let (ty, size) = (self.ty, self.ty.size());
        let mut out = Vec::new();
        let mut ahora = Vec::new();
        'outer: for (base, viejo) in &foto {
            let base = *base;
            ahora.resize(viejo.len(), 0);
            // Igual que en la primera búsqueda: una página liberada no debe perder el bloque entero.
            let entero = mem.read(base, &mut ahora);
            let mut i = 0;
            while i + size <= viejo.len() {
                if !entero && i % PAGINA == 0 {
                    let fin = (i + PAGINA).min(viejo.len());
                    if !mem.read(base + i as u64, &mut ahora[i..fin]) {
                        i = fin;
                        continue;
                    }
                }
                if let (Some(a), Some(n)) = (Value::from_bytes(ty, &viejo[i..i + size]), Value::from_bytes(ty, &ahora[i..i + size])) {
                    let (o, v) = (a.as_f64(), n.as_f64());
                    let k = v.is_finite()
                        && match filter {
                            Filter::Exact(t) => n.matches(t),
                            Filter::Increased => v > o,
                            Filter::Decreased => v < o,
                            Filter::Changed => !n.matches(a),
                            Filter::Unchanged => n.matches(a),
                        };
                    if k {
                        out.push(Hit { addr: base + i as u64, value: n });
                        if out.len() >= self.max_hits {
                            self.recortado = true;
                            break 'outer;
                        }
                    }
                }
                i += size;
            }
        }
        // Si no quedó ninguno, la foto sigue valiendo para volver a filtrar.
        if out.is_empty() {
            self.foto = Some(foto);
            return;
        }
        out.shrink_to_fit();
        self.hits = out;
    }

    /// Búsqueda siguiente: filtra los resultados anteriores.
    ///
    /// Optimizado: antes se hacía una lectura del proceso (`ReadProcessMemory`) por cada
    /// resultado; con 2 millones de resultados eran 2 millones de llamadas al sistema y
    /// varios segundos. Ahora se leen bloques de hasta 64 KiB que cubren muchos resultados
    /// seguidos, y solo si un bloque falla se lee uno por uno.
    pub fn next_scan(&mut self, mem: &dyn Memory, filter: Filter) {
        const BLOQUE: u64 = 64 * 1024;
        if self.foto.is_some() {
            return self.filtrar_foto(mem, filter);
        }
        let ty = self.ty;
        let size = ty.size();
        if !self.hits.windows(2).all(|w| w[0].addr < w[1].addr) {
            self.hits.sort_by_key(|h| h.addr);
            self.hits.dedup_by_key(|h| h.addr);
        }
        let keep = |h: &mut Hit, now: Option<Value>| -> bool {
            let Some(now) = now else { return false };
            let (old, new) = (h.value.as_f64(), now.as_f64());
            let k = match filter {
                Filter::Exact(t) => now.matches(t),
                Filter::Increased => new > old,
                Filter::Decreased => new < old,
                Filter::Changed => !now.matches(h.value),
                Filter::Unchanged => now.matches(h.value),
            };
            h.value = now;
            k
        };
        let mut out = Vec::with_capacity(self.hits.len());
        let mut buf = vec![0u8; BLOQUE as usize];
        let mut uno = vec![0u8; size];
        let mut i = 0;
        let hits = std::mem::take(&mut self.hits);
        while i < hits.len() {
            let ini = hits[i].addr;
            let mut j = i;
            while j + 1 < hits.len() && hits[j + 1].addr + size as u64 - ini <= BLOQUE {
                j += 1;
            }
            let len = (hits[j].addr + size as u64 - ini) as usize;
            let bloque_ok = j > i && mem.read(ini, &mut buf[..len]);
            for h in &hits[i..=j] {
                let mut h = h.clone();
                let now = if bloque_ok {
                    let o = (h.addr - ini) as usize;
                    Value::from_bytes(ty, &buf[o..o + size])
                } else if mem.read(h.addr, &mut uno) {
                    Value::from_bytes(ty, &uno)
                } else {
                    None
                };
                if keep(&mut h, now) {
                    out.push(h);
                }
            }
            i = j + 1;
        }
        // `out` se reservó del tamaño de antes; tras filtrar suelen quedar muy pocos.
        out.shrink_to_fit();
        self.hits = out;
    }
}

pub fn read_value(mem: &dyn Memory, addr: u64, ty: ValueType) -> Option<Value> {
    let mut buf = vec![0u8; ty.size()];
    mem.read(addr, &mut buf).then(|| Value::from_bytes(ty, &buf)).flatten()
}

pub fn write_value(mem: &dyn Memory, addr: u64, v: Value) -> bool {
    mem.write(addr, &v.to_bytes())
}

/// Máximo de valores congelados a la vez: cada uno es una escritura en el juego cada 100 ms.
pub const MAX_CONGELADOS: usize = 64;

/// Valores "congelados": se reescriben cada pocos milisegundos (por ejemplo, vida infinita).
#[derive(Default)]
pub struct Freezer {
    pub entries: Vec<(u64, Value)>,
    /// «Huella» de cada dirección: los 16 bytes de antes y los 16 de después del valor,
    /// leídos en la vuelta anterior. Si más de la mitad cambia de golpe, el juego movió
    /// o liberó el objeto y ahí hay otra cosa (aunque sea un número pequeño parecido).
    pub huellas: std::collections::HashMap<u64, [u8; 2 * HUELLA]>,
}

/// Bytes a cada lado del valor que forman la huella.
const HUELLA: usize = 16;

/// Lee los bytes de alrededor del valor (sin el valor). None si no se pudo leer.
fn huella(mem: &dyn Memory, addr: u64, tam: usize) -> Option<[u8; 2 * HUELLA]> {
    let mut h = [0u8; 2 * HUELLA];
    let antes = addr.checked_sub(HUELLA as u64)?;
    let (a, b) = h.split_at_mut(HUELLA);
    (mem.read(antes, a) && mem.read(addr + tam as u64, b)).then_some(h)
}

impl Freezer {
    /// Devuelve false si ya hay demasiados congelados.
    pub fn add(&mut self, addr: u64, v: Value) -> bool {
        self.entries.retain(|(a, _)| *a != addr);
        self.huellas.remove(&addr);
        if self.entries.len() >= MAX_CONGELADOS {
            return false;
        }
        self.entries.push((addr, v));
        true
    }
    pub fn remove(&mut self, addr: u64) {
        self.entries.retain(|(a, _)| *a != addr);
        self.huellas.remove(&addr);
    }
    /// Llamar cada ~100 ms desde un hilo. Antes de reescribir, lee lo que hay: si ya no se
    /// parece a un valor del juego (el juego liberó ese objeto y esa memoria es ahora otra
    /// cosa), suelta esa dirección en vez de escribir encima, porque eso es lo que cuelga
    /// los juegos. Devuelve las direcciones soltadas.
    pub fn apply(&mut self, mem: &dyn Memory) -> Vec<u64> {
        let mut soltar = Vec::new();
        for (a, v) in &self.entries {
            // ¿Se movió el objeto? Se compara con la vuelta anterior (100 ms): los datos
            // vecinos del juego cambian de a poco; otro objeto los cambia casi todos.
            if let Some(nueva) = huella(mem, *a, v.to_bytes().len()) {
                if let Some(vieja) = self.huellas.insert(*a, nueva) {
                    let distintos = vieja.iter().zip(nueva.iter()).filter(|(x, y)| x != y).count();
                    if distintos > HUELLA {
                        soltar.push(*a);
                        continue;
                    }
                }
            }
            match read_value(mem, *a, v.ty()) {
                Some(ahora) if plausible(ahora, *v) => {
                    if !ahora.matches(*v) && !write_value(mem, *a, *v) {
                        soltar.push(*a);
                    }
                }
                _ => soltar.push(*a),
            }
        }
        self.entries.retain(|(a, _)| !soltar.contains(a));
        for a in &soltar {
            self.huellas.remove(a);
        }
        soltar
    }
}

/// ¿Sigue siendo razonable lo que hay en la dirección congelada?
/// Un valor del juego cambia poco a poco (vida, dinero); basura de otro objeto no.
/// Más estricto que antes (que aceptaba hasta 100 veces el valor): Unity no mueve los
/// objetos, pero sí los libera y reutiliza esa memoria para otra cosa.
pub fn plausible(ahora: Value, congelado: Value) -> bool {
    let (x, c) = (ahora.as_f64(), congelado.as_f64());
    if !x.is_finite() {
        return false;
    }
    if matches!(ahora, Value::F32(_) | Value::F64(_)) {
        // Un entero o un puntero leído como decimal da números diminutos (1e-40) o enormes.
        if x != 0.0 && x.abs() < 1e-6 {
            return false;
        }
    }
    let tope = (c.abs() * 10.0).max(100_000.0);
    x.abs() <= tope
}

/// Busca una secuencia de bytes con comodines (AOB, por ejemplo "8B 05 ?? ?? 89")
/// para volver a encontrar un valor después de reiniciar el juego.
pub fn parse_aob(pattern: &str) -> Option<Vec<Option<u8>>> {
    pattern
        .split_whitespace()
        .map(|t| if t == "??" || t == "?" { Some(None) } else { u8::from_str_radix(t, 16).ok().map(Some) })
        .collect()
}

pub fn find_aob(haystack: &[u8], pat: &[Option<u8>]) -> Option<usize> {
    if pat.is_empty() || haystack.len() < pat.len() {
        return None;
    }
    (0..=haystack.len() - pat.len()).find(|&i| pat.iter().enumerate().all(|(j, p)| p.is_none_or(|b| haystack[i + j] == b)))
}

#[cfg(windows)]
pub use win::WinProcess;

#[cfg(windows)]
mod win {
    use super::{Memory, Region};
    use core::ffi::c_void;
    use super::ReadRegion;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
    use windows_sys::Win32::System::Memory::*;
    use windows_sys::Win32::System::Threading::*;

    /// Proceso abierto para leer y escribir memoria. No necesita administrador
    /// si el juego corre con el mismo usuario.
    pub struct WinProcess {
        handle: HANDLE,
        pub pid: u32,
    }

    unsafe impl Send for WinProcess {}
    unsafe impl Sync for WinProcess {}

    impl WinProcess {
        pub fn open(pid: u32) -> Result<Self, String> {
            let access = PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION | PROCESS_QUERY_INFORMATION;
            let handle = unsafe { OpenProcess(access, 0, pid) };
            if handle.is_null() {
                return Err(format!("No pude abrir el juego (error {})", std::io::Error::last_os_error()));
            }
            Ok(Self { handle, pid })
        }
        /// true mientras el proceso siga vivo.
        pub fn vivo(&self) -> bool {
            let mut code = 0u32;
            unsafe { windows_sys::Win32::System::Threading::GetExitCodeProcess(self.handle, &mut code) != 0 && code == 259 }
        }
    }

    impl Drop for WinProcess {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }

    impl Memory for WinProcess {
        fn regions(&self) -> Vec<Region> {
            let mut out = Vec::new();
            let mut addr: usize = 0;
            let mut info: MEMORY_BASIC_INFORMATION = unsafe { core::mem::zeroed() };
            let sz = core::mem::size_of::<MEMORY_BASIC_INFORMATION>();
            while unsafe { VirtualQueryEx(self.handle, addr as *const c_void, &mut info, sz) } == sz {
                let base = info.BaseAddress as usize;
                let size = info.RegionSize;
                let writable = info.Protect == PAGE_READWRITE || info.Protect == PAGE_EXECUTE_READWRITE;
                if info.State == MEM_COMMIT && info.Type == MEM_PRIVATE && writable && (info.Protect & PAGE_GUARD) == 0 {
                    out.push(Region { base: base as u64, size: size as u64 });
                }
                let next = base.saturating_add(size);
                if next <= addr {
                    break;
                }
                addr = next;
            }
            out
        }

        fn readable_regions(&self) -> Vec<ReadRegion> {
            let mut out = Vec::new();
            let mut addr: usize = 0;
            let mut info: MEMORY_BASIC_INFORMATION = unsafe { core::mem::zeroed() };
            let sz = core::mem::size_of::<MEMORY_BASIC_INFORMATION>();
            const LEGIBLE: u32 = PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
            while unsafe { VirtualQueryEx(self.handle, addr as *const c_void, &mut info, sz) } == sz {
                let base = info.BaseAddress as usize;
                let size = info.RegionSize;
                if info.State == MEM_COMMIT && (info.Protect & LEGIBLE) != 0 && (info.Protect & (PAGE_GUARD | PAGE_NOACCESS)) == 0 {
                    let writable = info.Protect == PAGE_READWRITE || info.Protect == PAGE_EXECUTE_READWRITE;
                    out.push(ReadRegion { base: base as u64, size: size as u64, private_rw: info.Type == MEM_PRIVATE && writable });
                }
                let next = base.saturating_add(size);
                if next <= addr {
                    break;
                }
                addr = next;
            }
            out
        }

        fn read(&self, addr: u64, buf: &mut [u8]) -> bool {
            let mut n = 0usize;
            let ok = unsafe { ReadProcessMemory(self.handle, addr as *const c_void, buf.as_mut_ptr() as *mut c_void, buf.len(), &mut n) };
            ok != 0 && n == buf.len()
        }

        fn write(&self, addr: u64, data: &[u8]) -> bool {
            let mut n = 0usize;
            let ok = unsafe { WriteProcessMemory(self.handle, addr as *const c_void, data.as_ptr() as *const c_void, data.len(), &mut n) };
            ok != 0 && n == data.len()
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::LinuxProcess;

/// CAZU (Linux): lo mismo que `WinProcess`, pero con /proc/<pid>/maps para ver las zonas
/// y process_vm_readv / process_vm_writev para leer y escribir (como scanmem o GameConqueror).
/// Funciona también con juegos de Windows abiertos con Proton o Wine.
#[cfg(target_os = "linux")]
mod linux {
    use super::{Memory, Region};

    #[repr(C)]
    struct IoVec {
        base: *mut core::ffi::c_void,
        len: usize,
    }
    extern "C" {
        fn process_vm_readv(pid: i32, local: *const IoVec, liovcnt: u64, remote: *const IoVec, riovcnt: u64, flags: u64) -> isize;
        fn process_vm_writev(pid: i32, local: *const IoVec, liovcnt: u64, remote: *const IoVec, riovcnt: u64, flags: u64) -> isize;
    }

    pub struct LinuxProcess {
        pub pid: u32,
    }

    impl LinuxProcess {
        pub fn open(pid: u32) -> Result<Self, String> {
            if !std::path::Path::new(&format!("/proc/{pid}")).exists() {
                return Err("Ese juego ya no está abierto".into());
            }
            let p = Self { pid };
            // Prueba de permiso: leer un byte de la primera zona.
            if let Some(r) = p.regions().first() {
                let mut b = [0u8; 1];
                if !p.read(r.base, &mut b) {
                    return Err("Linux no me deja leer la memoria del juego. Abre una terminal y escribe:\n\
                        sudo sysctl kernel.yama.ptrace_scope=0\n(vuelve a la normalidad al reiniciar). Más detalles en LEEME_LINUX.md".into());
                }
            }
            Ok(p)
        }
        /// true mientras el proceso siga vivo (y no sea un zombi).
        pub fn vivo(&self) -> bool {
            match std::fs::read_to_string(format!("/proc/{}/stat", self.pid)) {
                Ok(s) => !s.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z'),
                Err(_) => false,
            }
        }
    }

    impl Memory for LinuxProcess {
        fn regions(&self) -> Vec<Region> {
            let Ok(maps) = std::fs::read_to_string(format!("/proc/{}/maps", self.pid)) else { return vec![] };
            let mut out = Vec::new();
            for l in maps.lines() {
                let mut c = l.split_whitespace();
                let (Some(rango), Some(perm)) = (c.next(), c.next()) else { continue };
                // Igual que en Windows: solo memoria privada en la que se escribe (montón y
                // zonas anónimas), sin archivos mapeados ni la pila de las librerías.
                let b = perm.as_bytes();
                if b.len() < 4 || b[0] != b'r' || b[1] != b'w' || b[3] != b'p' {
                    continue;
                }
                let ruta = c.nth(3).unwrap_or("");
                if ruta.starts_with('/') || ruta.starts_with("[v") {
                    continue;
                }
                let Some((a, z)) = rango.split_once('-') else { continue };
                let (Ok(a), Ok(z)) = (u64::from_str_radix(a, 16), u64::from_str_radix(z, 16)) else { continue };
                if z > a {
                    out.push(Region { base: a, size: z - a });
                }
            }
            out
        }

        fn read(&self, addr: u64, buf: &mut [u8]) -> bool {
            let local = IoVec { base: buf.as_mut_ptr().cast(), len: buf.len() };
            let remota = IoVec { base: addr as *mut _, len: buf.len() };
            let n = unsafe { process_vm_readv(self.pid as i32, &local, 1, &remota, 1, 0) };
            n == buf.len() as isize
        }

        fn write(&self, addr: u64, data: &[u8]) -> bool {
            let local = IoVec { base: data.as_ptr() as *mut _, len: data.len() };
            let remota = IoVec { base: addr as *mut _, len: data.len() };
            let n = unsafe { process_vm_writev(self.pid as i32, &local, 1, &remota, 1, 0) };
            n == data.len() as isize
        }
    }
}

/// Memoria falsa para pruebas y para la demo de la interfaz.
pub struct FakeMemory {
    pub base: u64,
    pub data: std::sync::Mutex<Vec<u8>>,
}

impl FakeMemory {
    pub fn new(base: u64, size: usize) -> Self {
        Self { base, data: std::sync::Mutex::new(vec![0; size]) }
    }
}

impl Memory for FakeMemory {
    fn regions(&self) -> Vec<Region> {
        vec![Region { base: self.base, size: self.data.lock().unwrap().len() as u64 }]
    }
    fn read(&self, addr: u64, buf: &mut [u8]) -> bool {
        let d = self.data.lock().unwrap();
        let Some(off) = addr.checked_sub(self.base).map(|o| o as usize) else { return false };
        match d.get(off..off + buf.len()) {
            Some(s) => {
                buf.copy_from_slice(s);
                true
            }
            None => false,
        }
    }
    fn write(&self, addr: u64, data: &[u8]) -> bool {
        let mut d = self.data.lock().unwrap();
        let Some(off) = addr.checked_sub(self.base).map(|o| o as usize) else { return false };
        match d.get_mut(off..off + data.len()) {
            Some(s) => {
                s.copy_from_slice(data);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decimal_redondeado() {
        use super::Value;
        assert!(Value::F32(12.7).matches(Value::F32(12.0)) && Value::F32(12.7).matches(Value::F32(13.0)));
        assert!(!Value::F32(12.7).matches(Value::F32(11.0)) && !Value::F32(12.7).matches(Value::F32(12.5)));
    }

    use super::*;

    fn put(m: &FakeMemory, addr: u64, v: Value) {
        assert!(write_value(m, addr, v));
    }

    #[test]
    fn encuentra_el_dinero_en_tres_pasos() {
        let m = FakeMemory::new(0x1000_0000, 3 * CHUNK + 64); // cruza varios bloques
        let dinero = 0x1000_0000 + 2 * CHUNK as u64 + 16;
        let senuelos = [0x1000_0000 + 8, 0x1000_0000 + CHUNK as u64 + 4];
        put(&m, dinero, Value::I32(500));
        for a in senuelos {
            put(&m, a, Value::I32(500));
        }
        let mut pasos = 0;
        let mut s = Scanner::first_scan(&m, Value::I32(500), |_, _| pasos += 1);
        assert_eq!(s.hits.len(), 3);
        assert!(pasos >= 4);
        // El jugador gasta 50; un señuelo sube por otra razón.
        put(&m, dinero, Value::I32(450));
        put(&m, senuelos[0], Value::I32(900));
        s.next_scan(&m, Filter::Decreased);
        assert_eq!(s.hits.len(), 1);
        assert_eq!(s.hits[0].addr, dinero);
        s.next_scan(&m, Filter::Exact(Value::I32(450)));
        assert_eq!(s.hits.len(), 1);
        assert!(write_value(&m, dinero, Value::I32(999_999)));
        assert_eq!(read_value(&m, dinero, ValueType::I32), Some(Value::I32(999_999)));
    }

    #[test]
    fn valor_desconocido_de_un_byte() {
        let base = 0x2000_0000u64;
        let m = FakeMemory::new(base, CHUNK + 32);
        let vida = base + CHUNK as u64 + 7; // sin alinear a 4: 1 byte cae en cualquier sitio
        put(&m, vida, Value::U8(80));
        put(&m, base + 3, Value::U8(80));
        let mut s = Scanner::first_scan_unknown(&m, ValueType::U8, |_, _| {});
        assert_eq!(s.total(), CHUNK + 32);
        put(&m, vida, Value::U8(65)); // le pegan al jugador
        s.next_scan(&m, Filter::Decreased);
        assert!(s.foto.is_none());
        assert_eq!(s.hits.len(), 1);
        assert_eq!(s.hits[0].addr, vida);
        put(&m, vida, Value::U8(70)); // se cura
        s.next_scan(&m, Filter::Increased);
        assert_eq!(s.total(), 1);
        let mut t = Scanner::first_scan(&m, Value::U16(70), |_, _| {}); // 2 bytes: 70 y el 0 de al lado
        assert!(t.hits.is_empty() || t.hits.iter().all(|h| h.addr % 2 == 0));
        put(&m, base + 100, Value::U16(4000));
        t = Scanner::first_scan(&m, Value::U16(4000), |_, _| {});
        assert_eq!(t.hits.len(), 1);
    }

    /// Memoria con una página "rota": leerla (o un bloque que la incluya) falla.
    struct ConHueco(FakeMemory, u64);
    impl Memory for ConHueco {
        fn regions(&self) -> Vec<Region> { self.0.regions() }
        fn read(&self, addr: u64, buf: &mut [u8]) -> bool {
            let fin = addr + buf.len() as u64;
            if addr < self.1 + PAGINA as u64 && fin > self.1 { return false; }
            self.0.read(addr, buf)
        }
        fn write(&self, addr: u64, data: &[u8]) -> bool { self.0.write(addr, data) }
    }

    #[test]
    fn una_pagina_rota_no_tapa_el_bloque_entero() {
        let base = 0x3000_0000u64;
        let f = FakeMemory::new(base, CHUNK);
        put(&f, base + 64, Value::I32(1234));
        put(&f, base + 3 * PAGINA as u64 + 8, Value::I32(1234)); // dentro de la página rota
        put(&f, base + 200_000, Value::I32(1234));
        let m = ConHueco(f, base + 3 * PAGINA as u64);
        let s = Scanner::first_scan(&m, Value::I32(1234), |_, _| {});
        // Antes: 0 (fallaba el bloque de 1 MiB entero). Ahora: las 2 de páginas sanas.
        assert_eq!(s.hits.len(), 2);
        assert!(s.hits.capacity() <= 4);
    }

    #[test]
    fn decimales_con_tolerancia_y_congelar() {
        let m = FakeMemory::new(0x2000, 4096);
        put(&m, 0x2000 + 100, Value::F32(12.499_99));
        let s = Scanner::first_scan(&m, Value::F32(12.5), |_, _| {});
        assert_eq!(s.hits.len(), 1);
        let mut f = Freezer::default();
        f.add(s.hits[0].addr, Value::F32(100.0));
        put(&m, s.hits[0].addr, Value::F32(3.0)); // el juego baja la vida
        assert!(f.apply(&m).is_empty());
        assert_eq!(read_value(&m, s.hits[0].addr, ValueType::F32), Some(Value::F32(100.0)));
        // Unity movió el objeto: ahí hay basura. REX suelta la dirección y NO escribe encima.
        put(&m, s.hits[0].addr, Value::F32(f32::NAN));
        assert_eq!(f.apply(&m), vec![s.hits[0].addr]);
        assert!(f.entries.is_empty());
        assert!(!plausible(Value::I32(1_900_000_000), Value::I32(100)));
        assert!(plausible(Value::I32(40), Value::I32(100)));
    }

    #[test]
    fn unchanged_changed_y_lectura_fallida() {
        let m = FakeMemory::new(0x3000, 64);
        put(&m, 0x3000, Value::I64(7));
        put(&m, 0x3008, Value::I64(7));
        let mut s = Scanner::first_scan(&m, Value::I64(7), |_, _| {});
        assert_eq!(s.hits.len(), 2);
        put(&m, 0x3008, Value::I64(8));
        s.next_scan(&m, Filter::Unchanged);
        assert_eq!(s.hits.len(), 1);
        s.hits.push(Hit { addr: 0xdead_0000, value: Value::I64(7) }); // dirección que ya no existe
        s.next_scan(&m, Filter::Unchanged);
        assert_eq!(s.hits.len(), 1);
        assert_eq!(Freezer { entries: vec![(0xdead_0000, Value::I64(1))], ..Default::default() }.apply(&m), vec![0xdead_0000]);
    }

    #[test]
    fn aob_con_comodines() {
        let pat = parse_aob("8B 05 ?? ?? 89").unwrap();
        assert_eq!(find_aob(&[0, 0x8B, 0x05, 1, 2, 0x89, 0], &pat), Some(1));
        assert_eq!(find_aob(&[0x8B, 0x06, 1, 2, 0x89], &pat), None);
        assert!(parse_aob("ZZ").is_none());
    }

    #[test]
    fn siguiente_busqueda_por_bloques_y_huecos() {
        // Dos zonas separadas: un bloque que cruza el hueco falla y se lee uno por uno.
        struct DosZonas(FakeMemory, FakeMemory);
        impl Memory for DosZonas {
            fn regions(&self) -> Vec<Region> { [self.0.regions(), self.1.regions()].concat() }
            fn read(&self, a: u64, b: &mut [u8]) -> bool { self.0.read(a, b) || self.1.read(a, b) }
            fn write(&self, a: u64, d: &[u8]) -> bool { self.0.write(a, d) || self.1.write(a, d) }
        }
        let m = DosZonas(FakeMemory::new(0x10000, 4096), FakeMemory::new(0x12000, 4096));
        for a in [0x10000u64, 0x10ff0, 0x12000, 0x12ff8] {
            assert!(write_value(&m, a, Value::I32(77)));
        }
        let mut s = Scanner::first_scan(&m, Value::I32(77), |_, _| {});
        assert_eq!(s.hits.len(), 4);
        put(&m.1, 0x12000, Value::I32(80));
        s.next_scan(&m, Filter::Unchanged);
        let quedan: Vec<u64> = s.hits.iter().map(|h| h.addr).collect();
        assert_eq!(quedan, vec![0x10000, 0x10ff0, 0x12ff8]);
        s.next_scan(&m, Filter::Exact(Value::I32(77)));
        assert_eq!(s.hits.len(), 3);
    }

    #[test]
    fn congelador_suelta_si_el_objeto_se_movio_aunque_quede_un_numero_pequeno() {
        let m = FakeMemory::new(0x4000, 256);
        let dir = 0x4000 + 64;
        put(&m, dir - 8, Value::I32(555)); // un vecino del juego
        put(&m, dir, Value::I32(40));
        let mut f = Freezer::default();
        f.add(dir, Value::I32(100));
        assert!(f.apply(&m).is_empty()); // primera vuelta: guarda la huella y escribe 100
        put(&m, dir - 8, Value::I32(556)); // el juego cambia un vecino poco a poco: sigue
        assert!(f.apply(&m).is_empty());
        assert_eq!(read_value(&m, dir, ValueType::I32), Some(Value::I32(100)));
        // Otro objeto ocupa ese sitio: los vecinos cambian casi todos y el valor es un 3.
        for b in &mut m.data.lock().unwrap()[64 - 20..64 + 20] { *b = 0x5a; }
        put(&m, dir, Value::I32(3));
        assert_eq!(f.apply(&m), vec![dir]);
        assert_eq!(read_value(&m, dir, ValueType::I32), Some(Value::I32(3))); // no lo pisó
    }

    #[test]
    fn congelador_estricto_y_con_tope() {
        assert!(plausible(Value::I32(950), Value::I32(999)));
        assert!(!plausible(Value::I32(5_000_000), Value::I32(999)));
        assert!(!plausible(Value::F32(1e-40), Value::F32(100.0)));
        assert!(plausible(Value::F32(0.0), Value::F32(100.0)));
        let mut f = Freezer::default();
        for i in 0..MAX_CONGELADOS as u64 { assert!(f.add(i * 8, Value::I32(1))); }
        assert!(!f.add(0xffff_0000, Value::I32(1)));
        assert!(f.add(0, Value::I32(2))); // cambiar uno que ya estaba sí se puede
    }
}
