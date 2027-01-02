//! Memoria de traducción en SQLite. La clave es (idioma origen, idioma destino, texto),
//! así sirve aunque cambies de modelo, de proveedor o de versión del juego.

use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

/// El Mutex permite usarla desde la tarea de traducción (que cambia de hilo).
pub struct Memoria(Mutex<Connection>);

/// Lo corregido a mano («manual») solo lo cambia otra corrección a mano.
const GUARDAR: &str = "INSERT INTO tm VALUES(?1,?2,?3,?4,?5,strftime('%s','now')) \
    ON CONFLICT(origen,destino,texto) DO UPDATE SET traduccion=excluded.traduccion, proveedor=excluded.proveedor, fecha=excluded.fecha \
    WHERE tm.proveedor<>'manual' OR excluded.proveedor='manual'";

impl Memoria {
    pub fn abrir(ruta: &Path) -> Result<Self, String> {
        let c = Connection::open(ruta).map_err(|e| e.to_string())?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;
             CREATE TABLE IF NOT EXISTS tm(
               origen TEXT, destino TEXT, texto TEXT, traduccion TEXT, proveedor TEXT, fecha INTEGER,
               PRIMARY KEY(origen, destino, texto));",
        )
        .map_err(|e| e.to_string())?;
        Ok(Memoria(Mutex::new(c)))
    }

    /// Lo que guardó una versión anterior con el traductor repitiendo sin fin, o que se quedó en
    /// japonés, cuenta como no traducido: así se vuelve a hacer solo.
    pub fn buscar(&self, o: &str, d: &str, texto: &str) -> Option<String> {
        self.0
            .lock()
            .ok()?
            .prepare_cached("SELECT traduccion, proveedor FROM tm WHERE origen=?1 AND destino=?2 AND texto=?3")
            .ok()?
            .query_row(params![o, d, texto], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .optional()
            .ok()
            .flatten()
            .filter(|(t, quien)| {
                quien == "manual"
                    || !(super::calidad::en_bucle(texto, t)
                        || !matches!(d.split('-').next(), Some("ja" | "zh" | "ko")) && super::calidad::en_japones(t))
            })
            .map(|(t, _)| t)
    }

    /// Con qué se tradujo un texto («gemini:modelo», «deepl», «local»…).
    pub fn quien(&self, o: &str, d: &str, texto: &str) -> Option<String> {
        self.0
            .lock()
            .ok()?
            .prepare_cached("SELECT proveedor FROM tm WHERE origen=?1 AND destino=?2 AND texto=?3")
            .ok()?
            .query_row(params![o, d, texto], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn guardar(
        &self,
        o: &str,
        d: &str,
        texto: &str,
        traduccion: &str,
        proveedor: &str,
    ) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|e| e.to_string())?
            .execute(
                GUARDAR,
                params![o, d, texto, traduccion, proveedor],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Quita una corrección a mano: la frase vuelve a estar sin traducir.
    pub fn olvidar_manual(&self, o: &str, d: &str, texto: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|e| e.to_string())?
            .execute("DELETE FROM tm WHERE origen=?1 AND destino=?2 AND texto=?3 AND proveedor='manual'", params![o, d, texto])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Borra de estos textos lo que vino de `tipo` («compartida:Ana» → «compartida»).
    pub fn olvidar_de(&self, o: &str, d: &str, textos: &[String], tipo: &str) -> Result<usize, String> {
        let mut c = self.0.lock().map_err(|e| e.to_string())?;
        let tx = c.transaction().map_err(|e| e.to_string())?;
        let mut n = 0;
        {
            let mut st = tx.prepare("DELETE FROM tm WHERE origen=?1 AND destino=?2 AND texto=?3 AND proveedor LIKE ?4").map_err(|e| e.to_string())?;
            for t in textos {
                n += st.execute(params![o, d, t, format!("{tipo}:%")]).map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(n)
    }

    /// Guarda muchas traducciones de una vez (en una sola transacción: miles por segundo).
    pub fn guardar_muchos(
        &self,
        o: &str,
        d: &str,
        pares: &[(String, String)],
        proveedor: &str,
    ) -> Result<usize, String> {
        let mut c = self.0.lock().map_err(|e| e.to_string())?;
        let tx = c.transaction().map_err(|e| e.to_string())?;
        {
            let mut st = tx
                .prepare(GUARDAR)
                .map_err(|e| e.to_string())?;
            for (t, tr) in pares {
                st.execute(params![o, d, t, tr, proveedor]).map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(pares.len())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn guarda_y_encuentra() {
        let ruta = std::env::temp_dir().join("rex_tm_prueba.sqlite");
        let _ = std::fs::remove_file(&ruta);
        let m = Memoria::abrir(&ruta).unwrap();
        m.guardar("en", "es", "Potion", "Poción", "ollama").unwrap();
        assert_eq!(m.buscar("en", "es", "Potion").as_deref(), Some("Poción"));
        assert_eq!(m.buscar("ja", "es", "Potion"), None);
        m.guardar("en", "es", "町に入れない", "町に入れない", "local").unwrap();
        assert_eq!(m.buscar("en", "es", "町に入れない"), None);
        let vueltas = "te amo, ".repeat(20);
        m.guardar("en", "es", "I love you", &vueltas, "local").unwrap();
        assert_eq!(m.buscar("en", "es", "I love you"), None);
        m.guardar("en", "es", "I love you", &vueltas, "manual").unwrap();
        assert!(m.buscar("en", "es", "I love you").is_some());
        let n = m
            .guardar_muchos("en", "es", &[("Sword".into(), "Espada".into()), ("Shield".into(), "Escudo".into())], "catalogo")
            .unwrap();
        assert_eq!(n, 2);
        assert_eq!(m.buscar("en", "es", "Shield").as_deref(), Some("Escudo"));
    }
}
