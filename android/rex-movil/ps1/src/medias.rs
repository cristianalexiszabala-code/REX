//! Imágenes intermedias: entre dos imágenes del juego se pinta otra con cada cosa a mitad de camino. El juego no
//! va más rápido; solo se ve más suave. Todo es propio y corre en la gráfica (OpenGL ES 3.0).
//!
//! 1. Se guardan las dos últimas imágenes y su versión en grises, en cuatro tamaños.
//! 2. De la más pequeña a la más grande se busca, para cada punto de la imagen NUEVA, qué trozo de la anterior y qué
//!    trozo de la actual se parecen más si se movieron lo mismo a cada lado. Así no quedan huecos.
//! 3. Cada punto toma los dos trozos. Si no se parecen (algo se destapó) se queda con un valor seguro, y si toda la
//!    imagen cambió (otra cámara) no se inventa nada.
//! Firmado: CAZU
use super::*;

const NIVELES: usize = 4;
const GRIS: &str = "uniform highp sampler2D t; out vec4 sale;
void main() {
  vec2 paso = 1. / vec2(textureSize(t, 0)), k = gl_FragCoord.xy * u.xy; float s = 0.;
  for (int j = 0; j < 4; j++) for (int i = 0; i < 4; i++) s += dot(textureLod(t, (k + (vec2(i, j) - 1.5) * .25 * u.xy) * paso, 0.).rgb, u.z > .5 ? vec3(1., 0., 0.) : vec3(.299, .587, .114));
  sale = vec4(s / 16.);
}";
/// Para cada punto de una imagen (`p`), cuánto se movió hasta la otra (`c`), siempre contado de la anterior a la actual.
/// `u.x` = cuánto mide un punto de este tamaño en el más grande; `u.y` = 1 en el primero (busca lejos), 2 en el último;
/// `u.z` = 1 si `p` es la anterior, -1 si es la actual.
const BUSCA: &str = "uniform highp sampler2D p, c; uniform highp isampler2D g; out ivec4 sale;
vec2 x, tam, mejor; float menor, mio[9];
void prueba(vec2 v) {
  float s = 0.; int n = 0;
  for (int j = -1; j < 2; j++) for (int i = -1; i < 2; i++) s += abs(mio[n++] - textureLod(c, (x + vec2(i, j) * 1.5 + u.z * v) * tam, 0.).r);
  s = s / 9. + .0004 * length(v) * u.x;
  if (s < menor) { menor = s; mejor = v; }
}
void main() {
  x = gl_FragCoord.xy; tam = 1. / vec2(textureSize(p, 0)); int n = 0;
  for (int j = -1; j < 2; j++) for (int i = -1; i < 2; i++) mio[n++] = textureLod(p, (x + vec2(i, j) * 1.5) * tam, 0.).r;
  menor = 9.; prueba(vec2(0.));
  if (u.y == 1.) { for (int j = -5; j < 6; j++) for (int i = -5; i < 6; i++) prueba(vec2(i, j)); }
  else {
    ivec2 q = ivec2(x) / 2, fin = textureSize(g, 0) - 1, lado = (ivec2(x) & 1) * 2 - 1;
    ivec2 vecinos[5] = ivec2[5](ivec2(0), ivec2(lado.x, 0), ivec2(0, lado.y), ivec2(-lado.x, 0), ivec2(0, -lado.y));
    for (int i = 0; i < 5; i++) prueba(vec2(texelFetch(g, clamp(q + vecinos[i], ivec2(0), fin), 0).xy) / (16. * u.x));
  }
  // Algo pequeño y rápido (el balón) se pierde en los tamaños chicos: si nada cuadra, se busca aquí más lejos.
  if (u.x == 2. && menor > .035) for (int j = -7; j < 8; j++) for (int i = -7; i < 8; i++) prueba(vec2(i, j));
  for (float paso = 1.; paso > (u.y == 2. ? .2 : .9); paso *= .5) {
    vec2 m = mejor;
    prueba(m + vec2(paso, 0.)); prueba(m - vec2(paso, 0.)); prueba(m + vec2(0., paso)); prueba(m - vec2(0., paso));
  }
  sale = ivec4(ivec2(round(mejor * 16. * u.x)), int(min(menor, 1.) * 10000.), 0);
}";
/// El movimiento visto desde la imagen del medio. Vale el que confirman las dos imágenes: si no, un jugador que pasa por
/// delante del césped desaparecería, porque el césped de un lado y del otro se parece. Si algo solo está en una de las
/// dos (se tapa o se destapa), `w` dice en cuál: 100 = la anterior, -100 = la actual.
/// `m` = en qué parte del camino va la imagen que se pinta: .5 es la mitad.
const CENTRO: &str = "uniform highp float m; uniform highp sampler2D p, c; uniform highp isampler2D g, k, l; out ivec4 sale;
vec2 x, tam, fondo; ivec2 fin; float menor; vec4 r;
vec2 de(highp isampler2D t, vec2 q) { return vec2(texelFetch(t, clamp(ivec2(floor(q)), ivec2(0), fin), 0).xy) / 16.; }
void prueba(vec2 v, float castigo) {
  vec2 a = x - v * m, b = x + v * (1. - m); float d = 0.;
  for (int n = 0; n < 5; n++) { vec2 e = vec2(n == 1 ? 1 : n == 2 ? -1 : 0, n == 3 ? 1 : n == 4 ? -1 : 0); d += abs(textureLod(p, (a + e) * tam, 0.).r - textureLod(c, (b + e) * tam, 0.).r); }
  float ca = min(length(de(k, a) - v), 4.), cb = min(length(de(g, b) - v), 4.);
  float s = d * .2 * (ca + cb > 3. ? .5 : 1.) + .02 * (ca + cb) + castigo;
  // Si dos movimientos cuadran, va delante el que no es el del fondo.
  if (ca + cb < 1.) s -= .02 * min(length(v - fondo), 1.);
  if (s < menor) { menor = s; r = vec4(v * 16., d * 2000., clamp((cb - ca) * 40., -100., 100.)); }
}
void main() {
  x = gl_FragCoord.xy; tam = 1. / vec2(textureSize(p, 0)); fin = textureSize(g, 0) - 1; menor = 99.; r = vec4(0.);
  fondo = vec2(texelFetch(l, clamp(ivec2(x) / 4, ivec2(0), textureSize(l, 0) - 1), 0).xy) / 16.;
  for (int i = 0; i < 9; i++) { vec2 o = x + vec2(i % 3 - 1, i / 3 - 1) * 2.; float f = i == 4 ? 0. : .004; prueba(de(g, o), f); prueba(de(k, o), f); }
  // Lo que viene de más lejos solo cuenta si a mitad de camino pasa justo por aquí.
  for (int j = -4; j < 5; j++) for (int i = -4; i < 5; i++) {
    vec2 o = vec2(i, j) * 2., v = de(g, x + o), z = o - v * (1. - m);
    if (dot(z, z) < 2.3) prueba(v, .002);
    v = de(k, x + o); z = o + v * m;
    if (dot(z, z) < 2.3) prueba(v, .002);
  }
  sale = ivec4(round(r));
}";
/// El vértice mira si la imagen cambió entera: entonces no hay nada en medio.
const VERTICE_MEZCLA: &str = "uniform highp isampler2D g; flat out float corte;
void main() {
  vec2 q = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.); gl_Position = vec4(q, 0., 1.);
  float s = 0.; ivec2 n = textureSize(g, 0);
  for (int j = 0; j < 8; j++) for (int i = 0; i < 12; i++) s += min(float(texelFetch(g, (ivec2(i, j) * 2 + 1) * n / ivec2(24, 16), 0).z), 2500.);
  corte = s / 96. > 200. ? 1. : 0.;
}";
/// `u.xy` = tamaño del dibujo / destino; `u.zw` = un punto de `g` en puntos del dibujo.
const MEZCLA: &str = "uniform highp float m; uniform highp sampler2D p, c; uniform highp isampler2D g; flat in float corte; out vec4 sale;
void main() {
  vec2 uno = 1. / vec2(textureSize(p, 0)), x = gl_FragCoord.xy * u.xy;
  if (corte > .5) { sale = vec4(textureLod(c, x * uno, 0.).rgb, 1.); return; }
  vec2 q = x / u.zw - .5; ivec2 b = ivec2(floor(q)), fin = textureSize(g, 0) - 1; vec2 f = q - vec2(b);
  float menor = 99., lado = 0.; vec3 a, z;
  for (int i = 0; i < 4; i++) {
    ivec2 o = ivec2(i & 1, i >> 1); vec4 e = vec4(texelFetch(g, clamp(b + o, ivec2(0), fin), 0));
    vec2 v = e.xy / 16. * u.zw, lejos = abs(vec2(o) - f);
    vec3 a1 = textureLod(p, (x - v * m) * uno, 0.).rgb, z1 = textureLod(c, (x + v * (1. - m)) * uno, 0.).rgb, d = abs(a1 - z1);
    float k = (d.r + d.g + d.b) * (abs(e.w) > 60. ? .3 : 1.) + .5 * (lejos.x + lejos.y);
    if (k < menor) { menor = k; a = a1; z = z1; lado = e.w / 100.; }
  }
  vec3 d = abs(a - z);
  float k = clamp(lado * 1.5, -1., 1.) * smoothstep(.05, .25, d.r + d.g + d.b), y = 1. - m;
  sale = vec4(mix(z, a, k > 0. ? mix(y, 1., k) : y * (1. + k)), 1.);
}";

pub(super) struct Medias {
    pub w: u32, pub h: u32,
    /// Las dos últimas imágenes, ya con nitidez y color.
    pub imagen: [c_uint; 2], gris: [[c_uint; NIVELES]; 2], /// Movimiento visto desde la actual y desde la anterior, y el de la imagen del medio.
    mov: [[c_uint; NIVELES]; 2], medio: c_uint, tam: [(c_int, c_int); NIVELES],
    pub fbo: c_uint, vao: c_uint, programas: [(c_uint, c_int, c_int); 4],
    /// Dónde está la actual, y si la otra es la anterior de verdad.
    pub cual: usize, pub hay: bool,
}
impl Medias {
    pub unsafe fn nueva(w: u32, h: u32) -> R<Self> { unsafe {
        let lleno = |n: &str| format!("precision highp float;\nprecision highp int;\nuniform vec4 u;\n{n}");
        let mut programas = [(0, 0, 0); 4];
        for (i, (v, f)) in [(VERTICE, GRIS), (VERTICE, BUSCA), (VERTICE, CENTRO), (VERTICE_MEZCLA, MEZCLA)].into_iter().enumerate() {
            let p = programa(&format!("precision highp float;\nprecision highp int;\n{v}"), &lleno(f)).ok_or(format!("la gráfica no aceptó las imágenes intermedias ({i})"))?;
            gl!("glUseProgram" (c_uint); p);
            for (k, n) in [(0, c"t"), (0, c"p"), (1, c"c"), (2, c"g"), (3, c"k"), (4, c"l")] {
                let d = gl!("glGetUniformLocation" (c_uint, *const c_char) -> c_int; p, n.as_ptr());
                if d >= 0 { gl!("glUniform1i" (c_int, c_int); d, k) }
            }
            programas[i] = (p, gl!("glGetUniformLocation" (c_uint, *const c_char) -> c_int; p, c"u".as_ptr()), gl!("glGetUniformLocation" (c_uint, *const c_char) -> c_int; p, c"m".as_ptr()));
        }
        let base = (w.max(h) as f32 / 256.0).max(1.0);
        let tam = std::array::from_fn(|i| { let k = base * (1 << i) as f32; (((w as f32 / k).round() as c_int).max(8), ((h as f32 / k).round() as c_int).max(8)) });
        let mut yo = Medias { w, h, imagen: [0; 2], gris: [[0; NIVELES]; 2], mov: [[0; NIVELES]; 2], medio: 0, tam, fbo: 0, vao: 0, programas, cual: 0, hay: false };
        gl!("glGenFramebuffers" (c_int, *mut c_uint); 1, &mut yo.fbo);
        gl!("glGenVertexArrays" (c_int, *mut c_uint); 1, &mut yo.vao);
        let nueva = |f: c_uint, (w, h): (c_int, c_int), suave: c_int| -> R<c_uint> {
            let mut t = 0;
            gl!("glGenTextures" (c_int, *mut c_uint); 1, &mut t);
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, t);
            gl!("glTexStorage2D" (c_uint, c_int, c_uint, c_int, c_int); 0x0DE1, 1, f, w, h);
            for (k, v) in [(0x2801, suave), (0x2800, suave), (0x2802, 0x812F), (0x2803, 0x812F)] { gl!("glTexParameteri" (c_uint, c_uint, c_int); 0x0DE1, k, v) }
            Ok(t)
        };
        for i in 0..2 {
            yo.imagen[i] = nueva(0x8058, (w as c_int, h as c_int), 0x2601)?;
            for n in 0..NIVELES { yo.gris[i][n] = nueva(0x8229, tam[n], 0x2601)? }
        }
        // RGBA16I: enteros, que toda gráfica con ES 3.0 deja pintar.
        for i in 0..2 { for n in 0..NIVELES { yo.mov[i][n] = nueva(0x8D88, tam[n], 0x2600)? } }
        yo.medio = nueva(0x8D88, tam[0], 0x2600)?;
        Ok(yo)
    } }
    pub unsafe fn soltar(&self) -> R<()> { unsafe {
        let t: Vec<c_uint> = self.imagen.into_iter().chain(self.gris.into_iter().flatten()).chain(self.mov.into_iter().flatten()).chain([self.medio]).collect();
        gl!("glDeleteTextures" (c_int, *const c_uint); t.len() as c_int, t.as_ptr());
        gl!("glDeleteFramebuffers" (c_int, *const c_uint); 1, &self.fbo);
        gl!("glDeleteVertexArrays" (c_int, *const c_uint); 1, &self.vao);
        for (p, ..) in self.programas { gl!("glDeleteProgram" (c_uint); p) }
        Ok(())
    } }
    pub unsafe fn destino(&self, t: c_uint) -> R<()> { unsafe {
        gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, self.fbo);
        gl!("glFramebufferTexture2D" (c_uint, c_uint, c_uint, c_uint, c_int); 0x8CA9, 0x8CE0, 0x0DE1, t, 0);
        Ok(())
    } }
    unsafe fn pase(&self, cual: usize, texturas: &[c_uint], u: [f32; 4], (w, h): (c_int, c_int)) -> R<()> { unsafe {
        for (i, t) in texturas.iter().enumerate() {
            gl!("glActiveTexture" (c_uint); 0x84C0 + i as c_uint);
            gl!("glBindSampler" (c_uint, c_uint); i as c_uint, 0);
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, *t);
        }
        gl!("glBindVertexArray" (c_uint); self.vao);
        gl!("glUseProgram" (c_uint); self.programas[cual].0);
        gl!("glUniform4f" (c_int, f32, f32, f32, f32); self.programas[cual].1, u[0], u[1], u[2], u[3]);
        gl!("glViewport" (c_int, c_int, c_int, c_int); 0, 0, w, h);
        gl!("glDrawArrays" (c_uint, c_int, c_int); 4, 0, 3);
        Ok(())
    } }
    /// Tras poner la imagen nueva en `imagen[cual]`: sus grises y, si hay anterior, cómo se movió todo.
    pub unsafe fn mirar(&self) -> R<()> { unsafe {
        let (c, p) = (self.cual, 1 - self.cual);
        for n in 0..NIVELES {
            let (de, (a, b)) = if n == 0 { (self.imagen[c], (self.w as c_int, self.h as c_int)) } else { (self.gris[c][n - 1], self.tam[n - 1]) };
            let (w, h) = self.tam[n];
            self.destino(self.gris[c][n])?;
            self.pase(0, &[de], [a as f32 / w as f32, b as f32 / h as f32, (n > 0) as u8 as f32, 0.0], (w, h))?;
        }
        if !self.hay { return Ok(()) }
        for (i, (este, otro, signo)) in [(c, p, -1.0), (p, c, 1.0)].into_iter().enumerate() {
            for n in (0..NIVELES).rev() {
                self.destino(self.mov[i][n])?;
                let g = if n + 1 < NIVELES { self.mov[i][n + 1] } else { self.mov[1 - i][0] };
                self.pase(1, &[self.gris[este][n], self.gris[otro][n], g], [(1 << n) as f32, if n + 1 == NIVELES { 1.0 } else if n == 0 { 2.0 } else { 0.0 }, signo, 0.0], self.tam[n])?;
            }
        }
        Ok(())
    } }
    unsafe fn parte(&self, cual: usize, t: f32) -> R<()> { unsafe {
        gl!("glUseProgram" (c_uint); self.programas[cual].0);
        gl!("glUniform1f" (c_int, f32); self.programas[cual].2, t);
        Ok(())
    } }
    /// Pinta en `destino` (a×b) la imagen que va en la parte `t` del camino (0 = la anterior, 1 = la actual).
    pub unsafe fn pintar(&self, destino: c_uint, t: f32, a: c_int, b: c_int) -> R<()> { unsafe {
        let (c, p) = (self.cual, 1 - self.cual);
        self.destino(self.medio)?;
        self.parte(2, t)?;
        self.pase(2, &[self.gris[p][0], self.gris[c][0], self.mov[0][0], self.mov[1][0], self.mov[0][2]], [0.0; 4], self.tam[0])?;
        self.parte(3, t)?;
        gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, destino);
        let (w, h, k) = (self.w as f32, self.h as f32, self.tam[0]);
        self.pase(3, &[self.imagen[1 - self.cual], self.imagen[self.cual], self.medio], [w / a as f32, h / b as f32, w / k.0 as f32, h / k.1 as f32], (a, b))
    } }
}
