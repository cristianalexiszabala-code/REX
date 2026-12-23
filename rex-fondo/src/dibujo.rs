//! OpenGL: dibuja el shader del fondo una vez y lo copia a cada pantalla.
use crate::config::{Config, recorte};
use crate::escritorio::w;
use glow::HasContext;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::OpenGL::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

const VERTICE: &str = "#version 330 core\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0.,1.);}";

/// Valores que cambian en cada cuadro (los mismos que calcula rex-fondos.js).
#[derive(Default, Clone, Copy)]
pub struct Cuadro {
    pub t: f32,
    pub raton: [f32; 2],
    pub parpadeo: f32,
    pub activo: f32,
}

struct Lienzo { fbo: glow::Framebuffer, tex: glow::Texture, w: i32, h: i32 }

pub struct Dibujo {
    gl: glow::Context,
    rc: HGLRC,
    dc: HDC,
    prog: glow::Program,
    lienzo: Option<Lienzo>,
    /// Lienzo del tamaño de la ventana, solo para el plan B (copiar por GDI).
    copia: Option<Lienzo>,
    pixeles: Vec<u8>,
    foto: Option<(glow::Texture, i32, i32)>,
    reloj: glow::Query,
    reloj_en_uso: bool,
    pub gpu: String,
}

fn formato(dc: HDC) -> bool {
    unsafe {
        let mut p: PIXELFORMATDESCRIPTOR = std::mem::zeroed();
        p.nSize = size_of::<PIXELFORMATDESCRIPTOR>() as u16;
        p.nVersion = 1;
        p.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
        p.iPixelType = PFD_TYPE_RGBA;
        p.cColorBits = 32;
        let f = ChoosePixelFormat(dc, &p);
        f != 0 && SetPixelFormat(dc, f, &p) != 0
    }
}

/// Deja lista una ventana para recibir el dibujo. Devuelve su DC, que se guarda mientras viva la ventana.
pub fn preparar(h: HWND) -> Option<HDC> {
    let dc = unsafe { GetDC(h) };
    (!dc.is_null() && formato(dc)).then_some(dc)
}

impl Dibujo {
    /// `h`: ventana escondida que guarda el contexto aunque el Explorador se reinicie.
    pub fn nuevo(h: HWND, c: &Config, carpeta: &Path) -> Result<Self, String> {
        unsafe {
            let dc = preparar(h).ok_or("La gráfica no acepta OpenGL")?;
            let viejo = wglCreateContext(dc);
            if viejo.is_null() || wglMakeCurrent(dc, viejo) == 0 {
                return Err("No pude abrir OpenGL".into());
            }
            type Crear = unsafe extern "system" fn(HDC, HGLRC, *const i32) -> HGLRC;
            let mut rc = viejo;
            if let Some(f) = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr() as _) {
                let f: Crear = std::mem::transmute(f);
                // OpenGL 3.3 core
                let nuevo = f(dc, null_mut(), [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr());
                if !nuevo.is_null() && wglMakeCurrent(dc, nuevo) != 0 {
                    wglDeleteContext(viejo);
                    rc = nuevo;
                }
            }
            let dll = LoadLibraryW(w("opengl32.dll").as_ptr());
            let gl = glow::Context::from_loader_function_cstr(|n| {
                let p = wglGetProcAddress(n.as_ptr() as _).map_or(0, |f| f as usize);
                // Algunos drivers devuelven 1, 2, 3 o -1 en vez de nulo.
                if p > 3 && p != usize::MAX { return p as *const _; }
                GetProcAddress(dll, n.as_ptr() as _).map_or(null(), |f| f as *const std::ffi::c_void)
            });
            let v = gl.version();
            if (v.major, v.minor) < (3, 3) {
                return Err(format!("La gráfica solo tiene OpenGL {}.{} y hace falta 3.3 (actualiza el controlador)", v.major, v.minor));
            }
            // Sin esperar al monitor: algunos drivers gastan CPU mientras esperan.
            if let Some(f) = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr() as _) {
                let f: unsafe extern "system" fn(i32) -> BOOL = std::mem::transmute(f);
                f(0);
            }
            let gpu = gl.get_parameter_string(glow::RENDERER);
            let prog = programa(&gl, &c.glsl)?;
            let vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(vao));
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            let reloj = gl.create_query()?;
            let foto = match c.ruta_foto(carpeta) {
                Some(r) => Some(subir_foto(&gl, &r)?),
                None => None,
            };
            let d = Self { gl, rc, dc, prog, lienzo: None, copia: None, pixeles: Vec::new(), foto, reloj, reloj_en_uso: false, gpu };
            d.fijos(c);
            Ok(d)
        }
    }

    /// Uniforms que no cambian de un cuadro a otro.
    fn fijos(&self, c: &Config) {
        let (gl, p) = (&self.gl, self.prog);
        unsafe {
            gl.use_program(Some(p));
            let u = |n: &str| gl.get_uniform_location(p, n);
            // rex-fondos.js 1.8: se dibuja directo, sin juntar cuadros.
            gl.uniform_4_f32(u("uFC").as_ref(), 0.0, 0.0, 1.0, 1.0);
            gl.uniform_1_f32(u("uFw").as_ref(), 1.0);
            gl.uniform_1_f32(u("uClick").as_ref(), 99.0);
            gl.uniform_2_f32(u("uClickPos").as_ref(), 0.0, 0.0);
            gl.uniform_1_f32(u("uFade").as_ref(), 1.0);
            gl.uniform_3_f32(u("uTinte").as_ref(), c.tinte[0], c.tinte[1], c.tinte[2]);
            gl.uniform_4_f32(u("uAj").as_ref(), c.brillo, c.contraste, c.saturacion, c.tono.to_radians());
            gl.uniform_4_f32(u("uAj2").as_ref(), c.vineta, c.grano, 0.0, c.luz_cursor);
            if let Some((t, w, h)) = self.foto {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                gl.uniform_1_i32(u("uTex").as_ref(), 0);
                gl.uniform_2_f32(u("uTexRes").as_ref(), w as f32, h as f32);
            }
        }
    }

    pub fn dibujar(&mut self, ancho: i32, alto: i32, escala: f32, q: &Cuadro) -> Result<(), String> {
        let (w, h) = (((ancho as f32 * escala) as i32).max(2), ((alto as f32 * escala) as i32).max(2));
        unsafe {
            wglMakeCurrent(self.dc, self.rc);
            if self.lienzo.as_ref().is_none_or(|l| (l.w, l.h) != (w, h)) {
                soltar(&self.gl, self.lienzo.take());
                self.lienzo = Some(lienzo(&self.gl, w, h)?);
                self.foto_otra_vez();
            }
            self.pintar(self.lienzo.as_ref().map(|l| l.fbo), w, h, escala, q);
        }
        Ok(())
    }

    /// Una sola pantalla a resolución completa: directo en la ventana, sin copia de por medio.
    pub fn directo(&mut self, dc: HDC, w: i32, h: i32, q: &Cuadro) -> Result<(), String> {
        unsafe {
            if wglMakeCurrent(dc, self.rc) == 0 {
                return Err("La ventana del escritorio ya no existe".into());
            }
            self.pintar(None, w, h, 1.0, q);
            SwapBuffers(dc);
        }
        Ok(())
    }

    fn pintar(&mut self, donde: Option<glow::Framebuffer>, w: i32, h: i32, escala: f32, q: &Cuadro) {
        unsafe {
            let gl = &self.gl;
            let medir = !self.reloj_en_uso;
            if medir { gl.begin_query(glow::TIME_ELAPSED, self.reloj) }
            gl.bind_framebuffer(glow::FRAMEBUFFER, donde);
            gl.viewport(0, 0, w, h);
            let u = |n: &str| gl.get_uniform_location(self.prog, n);
            gl.uniform_2_f32(u("uRes").as_ref(), w as f32, h as f32);
            gl.uniform_1_f32(u("uTime").as_ref(), q.t);
            gl.uniform_2_f32(u("uMouse").as_ref(), q.raton[0], q.raton[1]);
            gl.uniform_1_f32(u("uBlink").as_ref(), q.parpadeo);
            gl.uniform_1_f32(u("uQ").as_ref(), ((escala - 0.4) / 0.6).clamp(0.0, 1.0));
            gl.uniform_1_f32(u("uPupil").as_ref(), 1.0 + 0.05 * (q.t * 0.6).sin() - 0.06 * q.activo);
            gl.uniform_1_f32(u("uActive").as_ref(), q.activo);
            gl.uniform_2_f32(u("uOff").as_ref(), ((w as f32 / h as f32 - 1.0) * 0.32).clamp(0.0, 0.3), 0.0);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            if medir {
                gl.end_query(glow::TIME_ELAPSED);
                self.reloj_en_uso = true;
            }
        }
    }

    /// Crear un lienzo deja otra textura puesta: se vuelve a poner la foto.
    fn foto_otra_vez(&self) {
        unsafe { self.gl.bind_texture(glow::TEXTURE_2D, self.foto.map(|f| f.0)) }
    }

    /// Milisegundos de gráfica del último cuadro medido, si ya están.
    pub fn ms(&mut self) -> Option<f32> {
        unsafe {
            if !self.reloj_en_uso || self.gl.get_query_parameter_u32(self.reloj, glow::QUERY_RESULT_AVAILABLE) == 0 {
                return None;
            }
            self.reloj_en_uso = false;
            Some(self.gl.get_query_parameter_u32(self.reloj, glow::QUERY_RESULT) as f32 / 1e6)
        }
    }

    /// Copia el dibujo a una ventana. `gdi`: plan B si el driver no logra mostrarlo directo.
    pub fn mostrar(&mut self, dc: HDC, aw: i32, ah: i32, gdi: bool) -> Result<(), String> {
        let Some((fbo, w, h)) = self.lienzo.as_ref().map(|l| (l.fbo, l.w, l.h)) else { return Ok(()) };
        let r = recorte(w, h, aw, ah);
        unsafe {
            if gdi {
                self.leer(aw, ah)?;
                let b = cabecera(aw, ah);
                SetDIBitsToDevice(dc, 0, 0, aw as u32, ah as u32, 0, 0, 0, ah as u32, self.pixeles.as_ptr() as _, &b, DIB_RGB_COLORS);
                return Ok(());
            }
            if wglMakeCurrent(dc, self.rc) == 0 {
                return Err("La ventana del escritorio ya no existe".into());
            }
            let gl = &self.gl;
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            gl.blit_framebuffer(r.0, r.1, r.2, r.3, 0, 0, aw, ah, glow::COLOR_BUFFER_BIT, glow::LINEAR);
            SwapBuffers(dc);
        }
        Ok(())
    }

    /// Lee el dibujo ampliado a `aw`×`ah` en BGRA, de abajo hacia arriba.
    pub fn leer(&mut self, aw: i32, ah: i32) -> Result<&[u8], String> {
        let Some((fbo, w, h)) = self.lienzo.as_ref().map(|l| (l.fbo, l.w, l.h)) else { return Err("Sin dibujo".into()) };
        let r = recorte(w, h, aw, ah);
        unsafe {
            wglMakeCurrent(self.dc, self.rc);
            if self.copia.as_ref().is_none_or(|l| (l.w, l.h) != (aw, ah)) {
                soltar(&self.gl, self.copia.take());
                self.copia = Some(lienzo(&self.gl, aw, ah)?);
                self.foto_otra_vez();
            }
            let gl = &self.gl;
            let copia = self.copia.as_ref().map(|l| l.fbo);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, copia);
            gl.blit_framebuffer(r.0, r.1, r.2, r.3, 0, 0, aw, ah, glow::COLOR_BUFFER_BIT, glow::LINEAR);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, copia);
            self.pixeles.resize((aw * ah * 4) as usize, 0);
            gl.read_pixels(0, 0, aw, ah, glow::BGRA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut self.pixeles)));
        }
        Ok(&self.pixeles)
    }

    pub fn olvidar_copia(&mut self) {
        unsafe {
            wglMakeCurrent(self.dc, self.rc);
            soltar(&self.gl, self.copia.take());
        }
        self.foto_otra_vez();
        self.pixeles = Vec::new();
    }
}

impl Drop for Dibujo {
    fn drop(&mut self) {
        unsafe {
            wglMakeCurrent(null_mut(), null_mut());
            wglDeleteContext(self.rc);
        }
    }
}

pub fn cabecera(w: i32, h: i32) -> BITMAPINFO {
    let mut b: BITMAPINFO = unsafe { std::mem::zeroed() };
    b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    b.bmiHeader.biWidth = w;
    b.bmiHeader.biHeight = h;
    b.bmiHeader.biPlanes = 1;
    b.bmiHeader.biBitCount = 32;
    b
}

fn lienzo(gl: &glow::Context, w: i32, h: i32) -> Result<Lienzo, String> {
    unsafe {
        let tex = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return Err("La gráfica no pudo crear el lienzo".into());
        }
        Ok(Lienzo { fbo, tex, w, h })
    }
}

fn soltar(gl: &glow::Context, l: Option<Lienzo>) {
    if let Some(l) = l {
        unsafe {
            gl.delete_framebuffer(l.fbo);
            gl.delete_texture(l.tex);
        }
    }
}

fn programa(gl: &glow::Context, glsl: &str) -> Result<glow::Program, String> {
    // El GLSL de WebGL2 (ES 3.00) es válido como GLSL 3.30 cambiando la primera línea.
    let cuerpo = glsl.trim_start().strip_prefix("#version 300 es").ok_or("El fondo no trae un shader de REX")?;
    unsafe {
        let p = gl.create_program()?;
        for (tipo, src) in [(glow::VERTEX_SHADER, VERTICE.to_string()), (glow::FRAGMENT_SHADER, format!("#version 330 core{cuerpo}"))] {
            let s = gl.create_shader(tipo)?;
            gl.shader_source(s, &src);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                return Err(format!("La gráfica no entendió el fondo: {}", gl.get_shader_info_log(s)));
            }
            gl.attach_shader(p, s);
            gl.delete_shader(s);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            return Err(format!("La gráfica no entendió el fondo: {}", gl.get_program_info_log(p)));
        }
        Ok(p)
    }
}

fn subir_foto(gl: &glow::Context, r: &Path) -> Result<(glow::Texture, i32, i32), String> {
    let mal = |e: &dyn std::fmt::Display| format!("No pude abrir la foto del fondo: {e}");
    let mut i = image::ImageReader::open(r).map_err(|e| mal(&e))?.with_guessed_format().map_err(|e| mal(&e))?.decode().map_err(|e| mal(&e))?;
    if i.width().max(i.height()) > 3840 {
        i = i.thumbnail(3840, 3840); // más grande no se nota y gasta memoria
    }
    let i = i.into_rgba8();
    let (w, h) = (i.width() as i32, i.height() as i32);
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&i)));
        gl.generate_mipmap(glow::TEXTURE_2D);
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                       (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
        }
        Ok((t, w, h))
    }
}
