//! Juegos de Windows que dibujan con DirectX 11 o 9 (Unity, Unreal, GameMaker y otros): la .dll
//! de REX (rex-gancho o rex-gancho9) va junto al .exe, anota las imágenes que el juego usa y pone
//! las mejoradas.
use crate::formato::{bloque, cabeza, clase, fila, guardar as guardar_rxt, leer, Cabeza};
use block_compression::{encode::compress_rgba8, BC7Settings, CompressionVariant};
use image::RgbaImage;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Con qué nombre va la .dll de REX según el DirectX del juego (11 o 9).
pub fn dll(version: u8) -> &'static str { if version == 9 { "d3d9.dll" } else { "d3d11.dll" } }
/// Está en toda .dll de REX y en ninguna otra.
const SENA: &[u8] = b"rex_gancho_buscar";

#[derive(Clone, Debug, PartialEq)]
pub struct Sitio {
    /// La carpeta del .exe que dibuja (en Unreal no es la principal).
    pub carpeta: PathBuf,
    pub exe: String,
    pub de_64: bool,
    /// 11 o 9.
    pub version: u8,
}

fn contiene(p: &Path, que: &[&[u8]]) -> bool {
    let Ok(mut f) = fs::File::open(p) else { return false };
    let (mut b, mut cola) = (vec![0u8; 1 << 20], 0);
    loop {
        let n = match f.read(&mut b[cola..]) { Ok(0) | Err(_) => return false, Ok(n) => n + cola };
        if que.iter().any(|q| b[..n].windows(q.len()).any(|w| w[0] == q[0] && w == *q)) { return true; }
        // Por si la palabra queda partida entre dos trozos.
        cola = n.min(64);
        b.copy_within(n - cola..n, 0);
    }
}

/// Some(true) = programa de 64 bits, Some(false) = de 32.
fn bits(p: &Path) -> Option<bool> {
    let mut b = vec![];
    fs::File::open(p).ok()?.take(4096).read_to_end(&mut b).ok()?;
    let i = u32::from_le_bytes(b.get(0x3c..0x40)?.try_into().ok()?) as usize;
    if b.get(..2)? != b"MZ" || b.get(i..i + 4)? != b"PE\0\0" { return None; }
    match u16::from_le_bytes(b.get(i + 4..i + 6)?.try_into().ok()?) { 0x8664 => Some(true), 0x14c => Some(false), _ => None }
}

/// ¿Ese archivo es la .dll de REX?
pub fn es_nuestra(p: &Path) -> bool { contiene(p, &[SENA]) }

/// Busca el programa del juego que usa DirectX 11 o, si no hay señales de él, 9. Lee los .exe: en un hilo aparte.
pub fn buscar(raiz: &Path) -> Option<Sitio> {
    const AJENOS: &[&str] = &["unins", "crash", "redist", "setup", "install", "dxwebsetup", "launcher", "helper", "subprocess", "update", "config", "notification_helper"];
    const SENALES: [(u8, &[&[u8]]); 2] = [
        (11, &[b"d3d11.dll", b"D3D11.dll", b"D3D11CreateDevice", b"d\x003\0d\x001\x001\0.\0d\0l\0l\0"]),
        (9, &[b"d3d9.dll", b"D3D9.dll", b"D3D9.DLL", b"Direct3DCreate9", b"d\x003\0d\x009\0.\0d\0l\0l\0"]),
    ];
    let mut exes: Vec<(PathBuf, u64, usize)> = vec![];
    let mut cola = vec![(raiz.to_path_buf(), 0)];
    while let Some((d, nivel)) = cola.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let (p, n) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                if nivel < 4 && !n.ends_with("_data") && !matches!(n.as_str(), "engine" | "_commonredist" | "content" | "rex_hd" | "rex_copias") { cola.push((p, nivel + 1)); }
            } else if n.ends_with(".exe") && !AJENOS.iter().any(|a| n.contains(a)) {
                exes.push((p, e.metadata().map_or(0, |m| m.len()), nivel));
            }
        }
    }
    // El de Unreal manda; luego el que tiene el motor al lado; luego el más grande.
    let junto = |p: &Path, n: &str| p.with_file_name(n).is_file();
    exes.sort_by_key(|(p, peso, nivel)| {
        let n = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let clase = if n.ends_with("-shipping.exe") { 0 } else if junto(p, "UnityPlayer.dll") || junto(p, "data.win") { 1 } else { 2 };
        (clase, std::cmp::Reverse(*peso), *nivel)
    });
    for ((version, senales), (p, ..)) in SENALES.iter().flat_map(|s| exes.iter().take(6).map(move |e| (s, e))) {
        let Some(de_64) = bits(p) else { continue };
        let carpeta = p.parent()?.to_path_buf();
        // El motor puede estar en el .exe o en una .dll vecina (la de Windows y la nuestra no cuentan).
        let mira = |p: &Path| contiene(p, senales);
        let si = mira(p) || fs::read_dir(&carpeta).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|v| { let n = v.file_name().unwrap_or_default().to_string_lossy().to_lowercase(); n.ends_with(".dll") && !matches!(n.as_str(), "d3d11.dll" | "d3d9.dll" | "dxgi.dll" | "winhttp.dll" | "libglesv2.dll" | "ffmpeg.dll" | "steam_api64.dll" | "steam_api.dll") })
            .any(|v| mira(&v));
        if si { return Some(Sitio { carpeta, exe: p.file_name()?.to_string_lossy().into_owned(), de_64, version: *version }); }
    }
    None
}

/// Unity y Unreal dibujan a veces con DirectX 12, que el gancho no ve, y saben abrir con 11 si se
/// les pide. Devuelve la marca del juego que hace que REX lo pida (ver `argumento_dx11`).
pub fn marca_dx11(s: &Sitio) -> Option<&'static str> {
    if s.version != 11 { return None; }
    let exe = s.exe.to_lowercase();
    let datos = format!("{}_Data", s.exe.rsplit_once('.').map_or(s.exe.as_str(), |x| x.0));
    if s.carpeta.join("UnityPlayer.dll").is_file() || s.carpeta.join(datos).is_dir() { return Some("dx11_unity"); }
    (exe.ends_with("-shipping.exe") || s.carpeta.components().any(|c| c.as_os_str().eq_ignore_ascii_case("binaries"))).then_some("dx11_unreal")
}

/// El argumento oficial de cada motor para abrir con DirectX 11.
pub fn argumento_dx11(marca: &str) -> Option<&'static str> {
    match marca { "dx11_unity" => Some("-force-d3d11"), "dx11_unreal" => Some("-dx11"), _ => None }
}

/// Cabecera de una imagen sin leerla entera.
pub fn medir(p: &Path) -> Option<Cabeza> {
    let mut b = [0u8; 20];
    fs::File::open(p).ok()?.read_exact(&mut b).ok()?;
    cabeza(&b)
}

/// La imagen como la ve el jugador. None = no es un dibujo (relieves) o viene dañada.
pub fn abrir(p: &Path) -> Option<RgbaImage> {
    let (c, d) = leer(p)?;
    let (w, h) = (c.ancho as usize, c.alto as usize);
    let n = w * h;
    let mut px = match clase(c.formato) {
        28 => d,
        87 | 88 => { let mut d = d; d.chunks_exact_mut(4).for_each(|p| p.swap(0, 2)); d }
        f => {
            let mut s = vec![0u32; n];
            match f {
                71 => texture2ddecoder::decode_bc1a(&d, w, h, &mut s),
                74 => texture2ddecoder::decode_bc2(&d, w, h, &mut s),
                77 => texture2ddecoder::decode_bc3(&d, w, h, &mut s),
                98 => texture2ddecoder::decode_bc7(&d, w, h, &mut s),
                _ => return None,
            }.ok()?;
            s.iter().flat_map(|v| { let b = v.to_le_bytes(); [b[2], b[1], b[0], b[3]] }).collect()
        }
    };
    if clase(c.formato) == 88 { px.chunks_exact_mut(4).for_each(|p| p[3] = 255); }
    let im = RgbaImage::from_raw(c.ancho, c.alto, px)?;
    (!es_relieve(&im)).then_some(im)
}

/// Los mapas de relieve guardan direcciones, no colores: redibujarlos estropea la luz del juego.
fn es_relieve(im: &RgbaImage) -> bool {
    let (mut s, mut mi, mut ma, n) = ([0u64; 4], [255u8; 4], [0u8; 4], im.width() as u64 * im.height() as u64);
    for p in im.pixels() {
        for c in 0..4 { s[c] += p[c] as u64; mi[c] = mi[c].min(p[c]); ma[c] = ma[c].max(p[c]); }
    }
    let m = s.map(|v| (v / n) as i32);
    // Cada punto es una flecha de largo 1: un dibujo azul no cumple eso.
    let flechas = im.pixels().filter(|p| { let l: f32 = (0..3).map(|c| (p[c] as f32 / 127.5 - 1.0).powi(2)).sum(); (0.7..1.35).contains(&l) }).count() as u64;
    let azul = flechas * 10 > n * 9 && m[2] > 200 && (m[0] - 128).abs() < 22 && (m[1] - 128).abs() < 22;
    // El de Unity: rojo fijo, verde con dibujo y el resto en la transparencia, alrededor de la mitad.
    let unity = mi[0] == ma[0] && ma[1] - mi[1] > 20 && ma[3] - mi[3] > 20 && (m[1] - 128).abs() < 30 && (m[3] - 128).abs() < 30;
    azul || unity
}

/// ¿Es para un juego de DirectX 9? Lo dice el gancho.txt de su rex_hd (p = rex_hd/mejoradas/x.rxt).
fn de_9(p: &Path) -> bool {
    p.parent().and_then(Path::parent).and_then(|hd| fs::read_to_string(hd.join("gancho.txt")).ok()).is_some_and(|t| t.lines().any(|l| l.trim() == "directx=9"))
}

/// Guarda la mejorada como la quiere la gráfica: comprimida (BC7; DirectX 9 no lo tiene y usa
/// DXT1 o DXT5) y con sus tamaños chicos.
pub fn guardar(im: &RgbaImage, p: &Path) -> Result<(), String> { guardar_para(im, p, de_9(p)) }

/// Igual, diciendo si el juego es de DirectX 9 (para escribir primero fuera de rex_hd).
pub fn guardar_para(im: &RgbaImage, p: &Path, nueve: bool) -> Result<(), String> {
    let (w, h) = im.dimensions();
    // Los bloques piden múltiplos de 4; las pocas que no lo son van sin comprimir.
    let en_bloques = w % 4 == 0 && h % 4 == 0;
    let niveles = 32 - w.max(h).leading_zeros();
    let opaca = im.pixels().all(|p| p[3] == 255);
    let formato = match (en_bloques, nueve) {
        (true, false) => 98,
        (true, true) => if opaca { 71 } else { 77 },
        (false, false) => 28,
        (false, true) => 87,
    };
    let (mut datos, mut n) = (vec![], im.clone());
    for i in 0..niveles {
        if i > 0 { n = mitad(&n); }
        if en_bloques {
            let (bw, bh) = (n.width().next_multiple_of(4), n.height().next_multiple_of(4));
            let lleno = if (bw, bh) == n.dimensions() { n.clone() } else { RgbaImage::from_fn(bw, bh, |x, y| *n.get_pixel(x.min(n.width() - 1), y.min(n.height() - 1))) };
            // Los rápidos: 4 a 15 veces menos tiempo y la diferencia no se ve (error medio por debajo de 1 en 255).
            let a = match formato {
                71 => CompressionVariant::BC1,
                77 => CompressionVariant::BC3,
                _ => CompressionVariant::BC7(if opaca { BC7Settings::opaque_ultra_fast() } else { BC7Settings::alpha_ultrafast() }),
            };
            comprimir(a, &lleno, &mut datos);
        } else if nueve {
            datos.extend(n.pixels().flat_map(|p| [p[2], p[1], p[0], p[3]]));
        } else { datos.extend_from_slice(n.as_raw()); }
    }
    fs::create_dir_all(p.parent().ok_or("ruta")?).map_err(|e| e.to_string())?;
    guardar_rxt(p, &Cabeza { ancho: w, alto: h, niveles, formato }, &datos).map_err(|e| format!("No pude guardar (¿disco lleno?): {e}"))
}

/// Por franjas, en todos los núcleos: 4K de una sola vez tardaría varios segundos.
fn comprimir(a: CompressionVariant, im: &RgbaImage, datos: &mut Vec<u8>) {
    let (w, desde) = (im.width(), datos.len());
    // Bytes por fila de puntos: BC1 ocupa la mitad que BC3 y BC7.
    let por_fila = if matches!(a, CompressionVariant::BC1) { w / 2 } else { w };
    datos.resize(desde + (por_fila * im.height()) as usize, 0);
    let nucleos = std::thread::available_parallelism().map_or(2, |n| n.get() as u32);
    let alto = im.height().div_ceil(nucleos).next_multiple_of(4).max(64);
    std::thread::scope(|s| {
        for (pintura, bloques) in im.as_raw().chunks((w * alto * 4) as usize).zip(datos[desde..].chunks_mut((por_fila * alto) as usize)) {
            s.spawn(move || compress_rgba8(a, pintura, bloques, w, bloques.len() as u32 / por_fila, w * 4));
        }
    });
}

fn mitad(im: &RgbaImage) -> RgbaImage {
    let (w, h) = im.dimensions();
    RgbaImage::from_fn((w / 2).max(1), (h / 2).max(1), |x, y| {
        let q = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| im.get_pixel((x * 2 + i).min(w - 1), (y * 2 + j).min(h - 1)));
        image::Rgba(std::array::from_fn(|c| ((q.iter().map(|p| p[c] as u32).sum::<u32>() + 2) / 4) as u8))
    })
}

/// Lo que cuenta el gancho después de jugar. None = el juego todavía no lo ha cargado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Estado { pub miradas: u64, pub puestas: u64, pub filtros: u64, pub memoria: u64, pub error: Option<String> }

pub fn estado(hd: &Path) -> Option<Estado> {
    let t = fs::read_to_string(hd.join("estado.txt")).ok()?;
    let v = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('='));
    let n = |k: &str| v(k).and_then(|s| s.parse().ok()).unwrap_or(0);
    Some(Estado { miradas: n("miradas"), puestas: n("puestas"), filtros: n("filtros"), memoria: n("memoria"), error: v("error").map(Into::into) })
}

/// Bytes de una imagen de ese tamaño ya mejorada (para saber si cabe en el disco).
pub fn pesa(c: &Cabeza) -> u64 {
    debug_assert!(bloque(c.formato).is_some());
    fila(c.ancho * 2, c.alto * 2, 98).map_or(0, |(f, n)| (f * n) as u64 * 4 / 3)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use image::Rgba;

    #[test]
    fn ida_y_vuelta_por_bc7_con_sus_niveles() {
        let d = std::env::temp_dir().join(format!("rex_dx_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        for (w, h, f) in [(128, 64, 98), (130, 65, 28)] {
            let im = RgbaImage::from_fn(w, h, |x, y| Rgba([(x * 2) as u8, (y * 3) as u8, 90, if x < 64 { 255 } else { 0 }]));
            guardar(&im, &d.join("a.rxt")).unwrap();
            let c = medir(&d.join("a.rxt")).unwrap();
            assert_eq!((c.ancho, c.alto, c.niveles, c.formato), (w, h, 8, f));
            let (mut c, mut b) = leer(&d.join("a.rxt")).unwrap();
            c.niveles = 1;
            b.truncate(crate::formato::largo(&c).unwrap());
            guardar_rxt(&d.join("b.rxt"), &c, &b).unwrap();
            let v = abrir(&d.join("b.rxt")).unwrap();
            let peor = im.pixels().zip(v.pixels()).filter(|(a, _)| a[3] > 0).flat_map(|(a, b)| (0..4).map(move |c| a[c].abs_diff(b[c]))).max();
            assert!(peor < Some(14), "{peor:?}");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn para_directx_9_va_en_dxt() {
        let d = std::env::temp_dir().join(format!("rex_dx9_{}", std::process::id()));
        fs::create_dir_all(d.join("mejoradas")).unwrap();
        fs::write(d.join("gancho.txt"), "memoria=512\ndirectx=9\n").unwrap();
        for (w, h, alfa, f) in [(128, 64, 255, 71), (128, 64, 120, 77), (130, 65, 255, 87)] {
            let im = RgbaImage::from_fn(w, h, |x, _| Rgba([(x / 2 * 2) as u8, 40, 200, alfa]));
            let p = d.join("mejoradas/a.rxt");
            guardar(&im, &p).unwrap();
            let (mut c, mut b) = leer(&p).unwrap();
            assert_eq!((c.ancho, c.alto, c.niveles, c.formato), (w, h, 8, f));
            c.niveles = 1;
            b.truncate(crate::formato::largo(&c).unwrap());
            guardar_rxt(&p, &c, &b).unwrap();
            let v = abrir(&p).unwrap();
            let peor = im.pixels().zip(v.pixels()).flat_map(|(a, b)| (0..4).map(move |c| a[c].abs_diff(b[c]))).max();
            assert!(peor < Some(16), "{f}: {peor:?}");
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn los_relieves_no_se_tocan_y_los_iconos_blancos_si() {
        assert!(es_relieve(&RgbaImage::from_fn(64, 64, |x, _| Rgba([120 + (x % 16) as u8, 128, 240, 255]))));
        assert!(es_relieve(&RgbaImage::from_fn(64, 64, |x, y| Rgba([255, 100 + (x % 60) as u8, 255, 100 + (y % 60) as u8]))));
        assert!(!es_relieve(&RgbaImage::from_fn(64, 64, |x, _| Rgba([255, 255, 255, if x > 30 { 255 } else { 0 }]))));
    }

    #[test]
    fn encuentra_el_exe_que_dibuja() {
        let d = std::env::temp_dir().join(format!("rex_dx_exe_{}", std::process::id()));
        let exe = |rel: &str, maquina: u16, extra: &[u8]| {
            let p = d.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            let mut b = vec![0u8; 0x100];
            b[..2].copy_from_slice(b"MZ");
            b[0x3c] = 0x80;
            b[0x80..0x84].copy_from_slice(b"PE\0\0");
            b[0x84..0x86].copy_from_slice(&maquina.to_le_bytes());
            b.extend_from_slice(extra);
            fs::write(p, b).unwrap();
        };
        exe("Juego.exe", 0x8664, &[1; 5000]);
        assert_eq!(buscar(&d), None);
        exe("UnityPlayer.dll", 0x8664, b"xx d\x003\0d\x001\x001\0.\0d\0l\0l\0");
        assert_eq!(buscar(&d), Some(Sitio { carpeta: d.clone(), exe: "Juego.exe".into(), de_64: true, version: 11 }));
        exe("Cosa/Binaries/Win32/Cosa-Win32-Shipping.exe", 0x14c, b"D3D11CreateDevice");
        let s = buscar(&d).unwrap();
        assert!(s.carpeta.ends_with("Cosa/Binaries/Win32") && !s.de_64);
        // Sin señales de DirectX 11 se buscan las de 9.
        exe("Cosa/Binaries/Win32/Cosa-Win32-Shipping.exe", 0x14c, b"Direct3DCreate9");
        assert_eq!(buscar(&d).unwrap().version, 11);
        assert_eq!(marca_dx11(&buscar(&d).unwrap()), Some("dx11_unity"));
        fs::remove_file(d.join("UnityPlayer.dll")).unwrap();
        assert_eq!(marca_dx11(&Sitio { carpeta: d.join("Cosa/Binaries/Win32"), exe: "Cosa.exe".into(), de_64: false, version: 11 }), Some("dx11_unreal"));
        assert_eq!(buscar(&d).unwrap().version, 9);
        fs::remove_dir_all(&d).unwrap();
    }
}
