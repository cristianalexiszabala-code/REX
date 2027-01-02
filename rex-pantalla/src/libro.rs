//! Lo que hay que devolver a su sitio si REX se cierra de golpe: (nombre en el mezclador, volumen de antes, volumen puesto).

use std::path::Path;

pub type Apunte = (String, f32, f32);

pub fn leer(libro: &Path) -> Vec<Apunte> {
    let t = std::fs::read_to_string(libro).unwrap_or_default();
    t.lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            let (a, b, id) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?);
            Some((id.to_string(), a, b))
        })
        .collect()
}

/// Vacío = se borra el archivo.
pub fn guardar(libro: &Path, l: &[Apunte]) -> std::io::Result<()> {
    if l.is_empty() {
        return match std::fs::remove_file(libro) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    std::fs::write(libro, l.iter().map(|(id, a, b)| format!("{a}\t{b}\t{id}\n")).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn va_y_vuelve() {
        let f = std::env::temp_dir().join(format!("rex_libro_{}", std::process::id()));
        let l = vec![("{0.0.0}|\\Device\\juego.exe%b{1}".to_string(), 0.8, 0.28), ("otro".into(), 1.0, 0.35)];
        guardar(&f, &l).unwrap();
        assert_eq!(leer(&f), l);
        guardar(&f, &[]).unwrap();
        assert!(!f.exists() && leer(&f).is_empty());
        guardar(&f, &[]).unwrap();
    }
}
