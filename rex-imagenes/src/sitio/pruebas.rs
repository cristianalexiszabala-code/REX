use super::*;
use crate::Caja;
use image::Rgba;
use std::io::Write;

/// En vez de escribir letras, pinta de rojo la caja de cada texto traducido.
fn pintor(im: &RgbaImage, bloques: &[Bloque], escala: u32) -> RgbaImage {
    let mut r = im.clone();
    for b in bloques.iter().filter(|b| !b.traduccion.is_empty()) {
        for y in 0..b.caja.h as u32 * escala {
            for x in 0..b.caja.w as u32 * escala {
                r.put_pixel(b.caja.x as u32 * escala + x, b.caja.y as u32 * escala + y, Rgba([255, 0, 0, 255]));
            }
        }
    }
    r
}

fn bloques(t: &str) -> Vec<Bloque> {
    vec![Bloque { texto: "Start".into(), traduccion: t.into(), caja: Caja { x: 2, y: 2, w: 8, h: 6 }, ..Default::default() }]
}

fn carpeta(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rex_imagenes_{n}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn pon(d: &Path, rel: &str, b: &[u8]) {
    let p = d.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, b).unwrap();
}

fn imagen(formato: ImageFormat, gris: u8) -> Vec<u8> {
    let im = image::RgbImage::from_pixel(32, 32, image::Rgb([gris, gris, gris]));
    let mut b = Cursor::new(vec![]);
    im.write_to(&mut b, formato).unwrap();
    b.into_inner()
}

/// Todos los archivos del juego menos lo de REX en rex_img.
fn foto(d: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn andar(d: &Path, m: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for e in fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                if e.file_name() != "rex_img" { m.insert(p.clone(), vec![]); andar(&p, m); }
            } else {
                m.insert(p.clone(), fs::read(&p).unwrap());
            }
        }
    }
    let mut m = BTreeMap::new();
    andar(d, &mut m);
    m
}

fn abrir(d: &Path) -> Sitio { Sitio::con_pintor(juego::abrir_para_texto(d).unwrap(), pintor).unwrap() }

/// Lee todas y les pone un texto, como hace la búsqueda.
fn buscar(s: &mut Sitio, t: &str) {
    for c in s.juego.texturas.iter().map(|t| t.clave.clone()).collect::<Vec<_>>() {
        let (_, h) = s.leer(&c).unwrap();
        s.anotar(&c, bloques(t), h, false);
    }
    s.guardar().unwrap();
}

/// Poner dos veces, mirar, quitar: queda como estaba.
fn ida_y_vuelta(d: &Path, n: usize) {
    let antes = foto(d);
    let mut s = abrir(d);
    buscar(&mut s, "Inicio");
    assert_eq!(s.poner().unwrap(), n);
    let puesto = foto(d);
    assert_ne!(puesto, antes);
    // Otra vez, y desde cero: lo mismo, porque se pinta desde el original.
    let mut s = abrir(d);
    assert_eq!(s.puestas(), n);
    assert_eq!(s.poner().unwrap(), n);
    assert_eq!(foto(d), puesto);
    let mut s = abrir(d);
    s.quitar().unwrap();
    assert_eq!(s.puestas(), 0);
    assert_eq!(foto(d), antes);
}

#[test]
fn renpy_suelta_en_su_formato() {
    let d = carpeta("rp");
    pon(&d, "renpy/x.py", b"");
    pon(&d, "game/images/a.png", &imagen(ImageFormat::Png, 10));
    pon(&d, "game/images/b.jpg", &imagen(ImageFormat::Jpeg, 20));
    pon(&d, "game/images/c.webp", &imagen(ImageFormat::WebP, 30));
    ida_y_vuelta(&d, 3);
    let mut s = abrir(&d);
    s.poner().unwrap();
    for (n, f) in [("a.png", ImageFormat::Png), ("b.jpg", ImageFormat::Jpeg), ("c.webp", ImageFormat::WebP)] {
        let b = fs::read(d.join("game/images").join(n)).unwrap();
        assert_eq!(image::guess_format(&b).unwrap(), f);
        assert!(decodificar(&b).unwrap().get_pixel(5, 5)[0] > 200);
    }
    // Las copias no se cuelan como imágenes del juego.
    assert_eq!(s.juego.texturas.len(), 3);
    assert_eq!(abrir(&d).juego.texturas.len(), 3);
    // Desactivar una la devuelve.
    s.textos.imagenes.get_mut("images/a.png").unwrap().usar = false;
    assert!(!s.poner_una("images/a.png").unwrap());
    assert_eq!(fs::read(d.join("game/images/a.png")).unwrap(), imagen(ImageFormat::Png, 10));
    assert_eq!(s.puestas(), 2);
}

#[test]
fn nada_que_traducir_no_escribe() {
    let d = carpeta("nada");
    pon(&d, "renpy/x.py", b"");
    pon(&d, "game/images/a.png", &imagen(ImageFormat::Png, 10));
    let antes = foto(&d);
    let mut s = abrir(&d);
    buscar(&mut s, "");
    assert_eq!(s.poner().unwrap(), 0);
    buscar(&mut s, "Start");
    assert_eq!(s.poner().unwrap(), 0);
    assert_eq!(foto(&d), antes);
}

#[test]
fn renpy_dentro_de_un_rpa() {
    use serde_pickle::{HashableValue as H, Value as V};
    let d = carpeta("rpa");
    pon(&d, "renpy/x.py", b"");
    let rpa = |gris| {
        let png = imagen(ImageFormat::Png, gris);
        let cabeza = 25u64;
        let indice = V::Dict([(H::String("images/menu/a.png".into()), V::List(vec![V::Tuple(vec![V::I64(cabeza as i64), V::I64(png.len() as i64)])]))].into());
        let mut z = flate2::write::ZlibEncoder::new(vec![], Default::default());
        z.write_all(&serde_pickle::value_to_vec(&indice, Default::default()).unwrap()).unwrap();
        let mut f = format!("RPA-2.0 {:016x}\n", cabeza + png.len() as u64).into_bytes();
        assert_eq!(f.len() as u64, cabeza);
        f.extend(png);
        f.extend(z.finish().unwrap());
        f
    };
    pon(&d, "game/arte.rpa", &rpa(10));
    ida_y_vuelta(&d, 1);
    assert!(!d.join("game/images").exists());
    // El juego se actualiza con la imagen puesta: el suelto de REX se va y se vuelve a leer.
    abrir(&d).poner().unwrap();
    pon(&d, "game/arte.rpa", &rpa(99));
    let mut s = abrir(&d);
    assert_eq!(s.poner().unwrap(), 0);
    assert!(s.textos.imagenes.is_empty() && !d.join("game/images").exists());
}

fn tapar(png: &[u8]) -> Vec<u8> {
    let mut t = b"RPGMV\0\0\0\0\x03\x01\0\0\0\0\0".to_vec();
    t.extend(png.iter().enumerate().map(|(i, b)| if i < 16 { b ^ 0x5a } else { *b }));
    t
}

#[test]
fn rpg_maker_normal_y_tapada() {
    let d = carpeta("mv");
    pon(&d, "www/js/rpg_core.js", b"");
    pon(&d, "www/js/plugins.js", b"var $plugins =\n[];\n");
    let png = imagen(ImageFormat::Png, 10);
    pon(&d, "www/img/pictures/a.png", &png);
    pon(&d, "www/img/system/GameOver.rpgmvp", &tapar(&png));
    for n in ["Window", "IconSet", "Shadow2", "Weapons1", "States", "ButtonSet", "Balloon"] {
        pon(&d, &format!("www/img/system/{n}.png"), &png);
    }
    assert_eq!(abrir(&d).juego.texturas.iter().map(|t| t.clave.as_str()).collect::<Vec<_>>(), ["img/pictures/a.png", "img/system/GameOver.png"]);
    ida_y_vuelta(&d, 2);
    abrir(&d).poner().unwrap();
    let b = fs::read(d.join("www/img/system/GameOver.rpgmvp")).unwrap();
    assert_eq!(b[..32], tapar(&png)[..32]);
    assert!(decodificar(&destapar(b)).unwrap().get_pixel(5, 5)[0] > 200);
}

#[test]
fn borra_la_mejorada_vieja() {
    let d = carpeta("hd");
    pon(&d, "index.html", b"<html><body>\n</body></html>\n");
    pon(&d, "tyrano/libs.js", b"");
    pon(&d, "data/scenario/first.ks", b"");
    pon(&d, "data/image/a.png", &imagen(ImageFormat::Png, 10));
    ida_y_vuelta(&d, 1);
    let mut s = abrir(&d);
    s.juego.preparar().unwrap();
    pon(&d, "rex_hd/data/image/a.png.webp", &imagen(ImageFormat::WebP, 10));
    s.juego.poner().unwrap();
    assert!(fs::read_to_string(d.join("data/others/REX_Texturas_tyrano.js")).unwrap().contains("a.png.webp"));
    s.poner().unwrap();
    assert!(!d.join("rex_hd/data/image/a.png.webp").exists());
    assert!(!fs::read_to_string(d.join("data/others/REX_Texturas_tyrano.js")).unwrap().contains("a.png.webp"));
}

#[test]
fn el_juego_actualizado_no_se_pisa() {
    let d = carpeta("act");
    pon(&d, "renpy/x.py", b"");
    pon(&d, "game/images/a.png", &imagen(ImageFormat::Png, 10));
    let mut s = abrir(&d);
    buscar(&mut s, "Inicio");
    s.poner().unwrap();
    let nueva = imagen(ImageFormat::Png, 200);
    // Con REX abierto (sin revisar): quitar no la toca.
    pon(&d, "game/images/a.png", &nueva);
    s.quitar().unwrap();
    assert_eq!(fs::read(d.join("game/images/a.png")).unwrap(), nueva);
    // Al abrir se descartan los textos viejos y la copia se aparta.
    let mut s = abrir(&d);
    assert!(s.textos.imagenes.is_empty());
    buscar(&mut s, "Inicio");
    s.poner().unwrap();
    s.quitar().unwrap();
    assert_eq!(fs::read(d.join("game/images/a.png")).unwrap(), nueva);
}

#[test]
fn poner_sin_haber_guardado_antes() {
    let d = carpeta("singuardar");
    pon(&d, "renpy/x.py", b"");
    pon(&d, "game/images/a.png", &imagen(ImageFormat::Png, 10));
    let mut s = abrir(&d);
    let (_, h) = s.leer("images/a.png").unwrap();
    s.anotar("images/a.png", bloques("Inicio"), h, false);
    assert_eq!(s.poner().unwrap(), 1);
}

#[test]
fn rex_img_ajena() {
    let d = carpeta("ajena");
    pon(&d, "renpy/x.py", b"");
    pon(&d, "game/rex_img/mio.txt", b"x");
    assert!(Sitio::abrir(juego::abrir_para_texto(&d).unwrap()).is_err());
}

#[test]
fn godot_en_rex_hd() {
    let d = carpeta("godot");
    pon(&d, "juego.pck", b"GDPC\x02\0\0\0\x04\0\0\0resto");
    pon(&d, "rex_hd/rex.json", b"{}");
    pon(&d, "rex_hd/lista.json", br#"{"res://a.png":{}}"#);
    pon(&d, "rex_hd/originales/a.png.png", &imagen(ImageFormat::Png, 10));
    let antes = foto(&d);
    let mut s = abrir(&d);
    buscar(&mut s, "Inicio");
    assert_eq!(s.poner().unwrap(), 1);
    assert!(s.juego.puesto() && d.join("rex_hd/rex_img.txt").is_file());
    let w = decodificar(&fs::read(d.join("rex_hd/a.png.webp")).unwrap()).unwrap();
    assert_eq!((w.width(), w.get_pixel(5, 5)[0]), (64, 255));
    abrir(&d).quitar().unwrap();
    assert!(!d.join("override.cfg").exists() && !d.join("rex_hd/a.png.webp").exists());
    // El guion queda en rex_hd, como con las texturas.
    let mut despues = foto(&d);
    despues.remove(&d.join("rex_hd/rex_texturas.gd"));
    assert_eq!(despues, antes);
    // Con texturas mejoradas puestas: se pinta sobre ellas y al quitar vuelven igual.
    pon(&d, "rex_hd/a.png.webp", &{
        let mut v = vec![];
        WebPEncoder::new_lossless(&mut v).write_image(&[7u8; 64 * 64 * 4], 64, 64, image::ExtendedColorType::Rgba8).unwrap();
        v
    });
    let mejorada = fs::read(d.join("rex_hd/a.png.webp")).unwrap();
    let mut s = abrir(&d);
    s.juego.poner().unwrap();
    s.poner().unwrap();
    assert_eq!(decodificar(&fs::read(d.join("rex_hd/a.png.webp")).unwrap()).unwrap().get_pixel(40, 40)[0], 7);
    s.quitar().unwrap();
    assert_eq!(fs::read(d.join("rex_hd/a.png.webp")).unwrap(), mejorada);
    assert!(s.juego.puesto(), "las texturas siguen puestas");
}

#[test]
fn directx_en_mejoradas() { en_directx(11, "d3d11.dll", 98); }

/// DirectX 9 no entiende BC7: la traducida va en DXT1 o DXT5.
#[test]
fn directx9_en_mejoradas() { en_directx(9, "d3d9.dll", 77); }

fn en_directx(version: u8, dll: &str, formato: u32) {
    let d = carpeta(&format!("dx{version}"));
    pon(&d, "dll/gancho.dll", b"....rex_gancho_buscar....");
    let dibujo = RgbaImage::from_fn(32, 32, |x, y| Rgba([(x * 8) as u8, (y * 8) as u8, 40, 255]));
    directx::guardar(&dibujo, &d.join("juego/rex_hd/vistas/aa.rxt")).unwrap();
    pon(&d, "juego/rex_hd/rex.json", b"{}");
    let sitio = || {
        let s = directx::Sitio { carpeta: d.join("juego"), exe: "j.exe".into(), de_64: true, version };
        Sitio::con_pintor(juego::abrir_directx(s, Some(d.join("dll/gancho.dll"))), pintor).unwrap()
    };
    let mut s = sitio();
    buscar(&mut s, "Inicio");
    assert_eq!(s.poner().unwrap(), 1);
    let m = d.join("juego/rex_hd/mejoradas/aa.rxt");
    assert_eq!(directx::medir(&m).map(|c| (c.ancho, c.alto, c.formato)), Some((64, 64, formato)));
    assert!(d.join("juego").join(dll).is_file());
    let puesta = fs::read(&m).unwrap();
    // Sin la vista y desde cero: se sigue leyendo un original, nunca la traducida.
    sitio().poner().unwrap();
    assert_eq!(fs::read(&m).unwrap(), puesta);
    sitio().quitar().unwrap();
    assert!(!m.exists() && !d.join("juego").join(dll).exists());
    // Sobre una mejorada de las texturas: vuelve byte a byte.
    directx::guardar(&imageops::resize(&dibujo, 64, 64, FilterType::Triangle), &m).unwrap();
    let mejorada = fs::read(&m).unwrap();
    fs::remove_file(d.join("juego/rex_hd/vistas/aa.rxt")).unwrap();
    let mut s = sitio();
    assert_eq!(s.poner().unwrap(), 1);
    assert_ne!(fs::read(&m).unwrap(), mejorada);
    assert_eq!(sitio().poner().unwrap(), 1);
    sitio().quitar().unwrap();
    assert_eq!(fs::read(&m).unwrap(), mejorada);
}
