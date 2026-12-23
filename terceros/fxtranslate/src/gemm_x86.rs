// CAZU (REX): archivo nuevo, no viene en fxtranslate original. MPL-2.0, como el resto.
//
// Núcleo int8 en Rust puro para x86_64. Reemplaza al de C++ (gemmology), que con el
// compilador de Windows (MSVC) no compila y dejaba el traductor en el modo lento.
// Elige al arrancar lo mejor que tenga el procesador: AVX-512 VNNI, AVX-VNNI o AVX2.
// Las tres rutas dan exactamente el mismo resultado que `ops::intgemm_affine`.
use std::arch::x86_64::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Nivel {
    Avx512Vnni,
    AvxVnni,
    Avx2,
    Nada,
}

fn nivel() -> Nivel {
    static N: OnceLock<Nivel> = OnceLock::new();
    *N.get_or_init(|| {
        // FXT_NIVEL=avx2|avxvnni|nada: para medir y probar las rutas más viejas.
        let tope = std::env::var("FXT_NIVEL").unwrap_or_default();
        if !is_x86_feature_detected!("avx2") || tope == "nada" {
            Nivel::Nada
        } else if tope == "avx2" {
            Nivel::Avx2
        } else if tope != "avxvnni"
            && is_x86_feature_detected!("avx512f")
            && is_x86_feature_detected!("avx512bw")
            && is_x86_feature_detected!("avx512vnni")
        {
            Nivel::Avx512Vnni
        } else if is_x86_feature_detected!("avxvnni") {
            Nivel::AvxVnni
        } else {
            Nivel::Avx2
        }
    })
}

pub fn prepared_bytes() -> usize {
    0
}

pub fn backend() -> &'static str {
    match nivel() {
        Nivel::Avx512Vnni => "avx512vnni",
        Nivel::AvxVnni => "avxvnni",
        Nivel::Avx2 => "avx2",
        Nivel::Nada => "scalar",
    }
}

pub fn gemm_threads() -> usize {
    1
}

/// Columnas que se calculan a la vez.
const G: usize = 8;

/// Peso `[n, k]` empacado en grupos de 8 columnas, intercaladas por registro:
/// `[grupo][bloque de k][8][V]`. Así cada grupo cabe en la caché L1.
pub struct PreparedB {
    datos: Vec<i8>,
    /// 128·Σ_k W[k,n]: la ruta AVX2 trabaja con la activación sin desplazar.
    corr: Vec<i32>,
    n: usize,
    k: usize,
    v: usize,
}

impl PreparedB {
    pub fn new(b: &[i8], n: usize, k: usize) -> Option<PreparedB> {
        assert_eq!(b.len(), n * k, "B length must be n * k");
        // -128 no existe en estos modelos; si apareciera, la ruta lenta también es exacta.
        if b.contains(&-128) {
            return None;
        }
        let v = match nivel() {
            Nivel::Nada => return None,
            Nivel::Avx512Vnni if k % 64 == 0 => 64,
            _ => 32,
        };
        if k == 0 || k % v != 0 {
            return None;
        }
        let mut datos = vec![0i8; n.div_ceil(G) * G * k];
        for (id, fila) in b.chunks_exact(k).enumerate() {
            for (kb, trozo) in fila.chunks_exact(v).enumerate() {
                let p = ((id / G) * (k / v) + kb) * G * v + (id % G) * v;
                datos[p..p + v].copy_from_slice(trozo);
            }
        }
        let mut corr: Vec<i32> =
            b.chunks_exact(k).map(|f| 128 * f.iter().map(|&w| w as i32).sum::<i32>()).collect();
        corr.resize(n.div_ceil(G) * G, 0);
        Some(PreparedB { datos, corr, n, k, v })
    }

    pub fn matmul(&self, a: &[u8], m: usize, unquant: f32, bias: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        self.matmul_into(a, m, unquant, bias, &mut out);
        out
    }

    pub fn matmul_into(&self, a: &[u8], m: usize, unquant: f32, bias: &[f32], out: &mut Vec<f32>) {
        assert_eq!(a.len(), m * self.k, "A length must be m * k");
        assert_eq!(bias.len(), self.n, "bias length must be n");
        out.clear();
        out.resize(m * self.n, 0.0);
        let (n, k) = (self.n, self.k);
        // AVX2 usa |a-128| y el signo aparte: así `maddubs` nunca se satura (exacto).
        let (mut abs, mut sig) = (Vec::new(), Vec::new());
        let avx2 = nivel() == Nivel::Avx2;
        if avx2 {
            abs.extend(a.iter().map(|&x| x.abs_diff(128)));
            sig.extend(a.iter().map(|&x| x.wrapping_sub(128) as i8));
        }
        // Columnas por fuera y filas por dentro: el grupo de pesos se queda en la L1.
        for g in 0..n.div_ceil(G) {
            let w = &self.datos[g * G * k..(g + 1) * G * k];
            let corr: &[i32; G] = self.corr[g * G..(g + 1) * G].try_into().unwrap();
            let c = g * G;
            let ancho = G.min(n - c);
            let mut b8 = [0f32; G];
            b8[..ancho].copy_from_slice(&bias[c..c + ancho]);
            for f in 0..m {
                let r = f * k..(f + 1) * k;
                // SAFETY: `nivel()` comprobó las instrucciones; `w` mide 8·k y cada fila k,
                // y k es múltiplo del ancho del registro.
                let s = unsafe {
                    if avx2 {
                        fila_avx2(&abs[r.clone()], &sig[r], w, corr, unquant, &b8)
                    } else if self.v == 64 {
                        fila_512(&a[r], w, unquant, &b8)
                    } else if nivel() == Nivel::AvxVnni {
                        fila_vnni(&a[r], w, unquant, &b8)
                    } else {
                        fila_256(&a[r], w, unquant, &b8)
                    }
                };
                out[f * n + c..f * n + c + ancho].copy_from_slice(&s[..ancho]);
            }
        }
    }

    pub fn read_row(&self, id: usize, out: &mut [i8]) {
        assert_eq!(out.len(), self.k, "out length must be k");
        assert!(id < self.n, "row id {id} out of range (n = {})", self.n);
        let v = self.v;
        for (kb, trozo) in out.chunks_exact_mut(v).enumerate() {
            let p = ((id / G) * (self.k / v) + kb) * G * v + (id % G) * v;
            trozo.copy_from_slice(&self.datos[p..p + v]);
        }
    }
}

/// Suma cada registro de 8 i32 y deja los 8 totales en uno.
#[inline]
#[target_feature(enable = "avx2")]
fn sumar(s: [__m256i; 8]) -> __m256i {
    let a = _mm256_hadd_epi32(_mm256_hadd_epi32(s[0], s[1]), _mm256_hadd_epi32(s[2], s[3]));
    let b = _mm256_hadd_epi32(_mm256_hadd_epi32(s[4], s[5]), _mm256_hadd_epi32(s[6], s[7]));
    _mm256_add_epi32(_mm256_permute2x128_si256::<0x20>(a, b), _mm256_permute2x128_si256::<0x31>(a, b))
}

#[inline]
#[target_feature(enable = "avx2")]
fn final_(t: __m256i, unquant: f32, bias: &[f32; 8]) -> [f32; 8] {
    let mut r = [0f32; 8];
    // SAFETY: ambos arreglos miden 8 f32.
    unsafe {
        let x = _mm256_mul_ps(_mm256_cvtepi32_ps(t), _mm256_set1_ps(unquant));
        _mm256_storeu_ps(r.as_mut_ptr(), _mm256_add_ps(x, _mm256_loadu_ps(bias.as_ptr())));
    }
    r
}

#[target_feature(enable = "avx2")]
unsafe fn fila_avx2(abs: &[u8], sig: &[i8], w: &[i8], corr: &[i32; 8], unquant: f32, bias: &[f32; 8]) -> [f32; 8] {
    let mut s = [_mm256_setzero_si256(); 8];
    let unos = _mm256_set1_epi16(1);
    for b in 0..abs.len() / 32 {
        let a = _mm256_loadu_si256(abs.as_ptr().add(b * 32).cast());
        let g = _mm256_loadu_si256(sig.as_ptr().add(b * 32).cast());
        let p = w.as_ptr().add(b * 256);
        for j in 0..8 {
            let x = _mm256_sign_epi8(_mm256_loadu_si256(p.add(j * 32).cast()), g);
            s[j] = _mm256_add_epi32(s[j], _mm256_madd_epi16(_mm256_maddubs_epi16(a, x), unos));
        }
    }
    let t = _mm256_add_epi32(sumar(s), _mm256_loadu_si256(corr.as_ptr().cast()));
    final_(t, unquant, bias)
}

#[target_feature(enable = "avx2,avxvnni")]
unsafe fn fila_vnni(a: &[u8], w: &[i8], unquant: f32, bias: &[f32; 8]) -> [f32; 8] {
    let mut s = [_mm256_setzero_si256(); 8];
    for b in 0..a.len() / 32 {
        let x = _mm256_loadu_si256(a.as_ptr().add(b * 32).cast());
        let p = w.as_ptr().add(b * 256);
        for j in 0..8 {
            s[j] = _mm256_dpbusd_avx_epi32(s[j], x, _mm256_loadu_si256(p.add(j * 32).cast()));
        }
    }
    final_(sumar(s), unquant, bias)
}

/// k múltiplo de 32 pero no de 64 en un procesador con AVX-512.
#[target_feature(enable = "avx2,avx512f,avx512bw,avx512vnni")]
unsafe fn fila_256(a: &[u8], w: &[i8], unquant: f32, bias: &[f32; 8]) -> [f32; 8] {
    let mut s = [_mm256_setzero_si256(); 8];
    for b in 0..a.len() / 32 {
        let x = _mm512_zextsi256_si512(_mm256_loadu_si256(a.as_ptr().add(b * 32).cast()));
        let p = w.as_ptr().add(b * 256);
        for j in 0..8 {
            let y = _mm512_zextsi256_si512(_mm256_loadu_si256(p.add(j * 32).cast()));
            s[j] = _mm512_castsi512_si256(_mm512_dpbusd_epi32(_mm512_zextsi256_si512(s[j]), x, y));
        }
    }
    final_(sumar(s), unquant, bias)
}

#[target_feature(enable = "avx2,avx512f,avx512bw,avx512vnni")]
unsafe fn fila_512(a: &[u8], w: &[i8], unquant: f32, bias: &[f32; 8]) -> [f32; 8] {
    let mut s = [_mm512_setzero_si512(); 8];
    for b in 0..a.len() / 64 {
        let x = _mm512_loadu_si512(a.as_ptr().add(b * 64).cast());
        let p = w.as_ptr().add(b * 512);
        for j in 0..8 {
            s[j] = _mm512_dpbusd_epi32(s[j], x, _mm512_loadu_si512(p.add(j * 64).cast()));
        }
    }
    let mut h = [_mm256_setzero_si256(); 8];
    for j in 0..8 {
        h[j] = _mm256_add_epi32(_mm512_castsi512_si256(s[j]), _mm512_extracti64x4_epi64::<1>(s[j]));
    }
    final_(sumar(h), unquant, bias)
}

/// Igual que el camino normal de `ops::prepare_a_into`, de 32 en 32 números.
/// Devuelve cuántos hizo (el resto lo termina quien llama).
pub fn cuantizar(input: &[f32], q: f32, out: &mut Vec<u8>) -> usize {
    if nivel() == Nivel::Nada {
        return 0;
    }
    // SAFETY: hay AVX2.
    unsafe { cuantizar_avx2(input, q, out) }
}

#[target_feature(enable = "avx2")]
unsafe fn cuantizar_avx2(input: &[f32], q: f32, out: &mut Vec<u8>) -> usize {
    let n = input.len() / 32 * 32;
    out.reserve(input.len());
    let m = _mm256_set1_ps(q);
    let (lo, hi) = (_mm256_set1_ps(-127.0), _mm256_set1_ps(127.0));
    let orden = _mm256_setr_epi32(0, 4, 1, 5, 2, 6, 3, 7);
    let mas = _mm256_set1_epi8(127);
    let base = out.as_mut_ptr().add(out.len());
    for i in (0..n).step_by(32) {
        let c = |j: usize| {
            let x = _mm256_mul_ps(_mm256_loadu_ps(input.as_ptr().add(i + j * 8)), m);
            // cvtps redondea al par más cercano, igual que round_ties_even.
            _mm256_cvtps_epi32(_mm256_min_ps(_mm256_max_ps(x, lo), hi))
        };
        let x = _mm256_packs_epi16(_mm256_packs_epi32(c(0), c(1)), _mm256_packs_epi32(c(2), c(3)));
        let x = _mm256_add_epi8(_mm256_permutevar8x32_epi32(x, orden), mas);
        _mm256_storeu_si256(base.add(i).cast(), x);
    }
    out.set_len(out.len() + n);
    n
}
