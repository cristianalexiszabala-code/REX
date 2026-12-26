//! Lo que la página tiene guardado (ajustes, llave del PC, logros). El navegador de Android lo pasa al disco cuando
//! quiere, a veces minutos después: si REX se cierra solo para dejarle la memoria a un juego, se perdería.
//! Antes de cerrarse deja aquí una copia y, al volver, se pone antes de que arranque la página.
//! Firmado: CAZU
use std::path::PathBuf;
use tauri::{plugin::Plugin, AppHandle, Manager, Runtime};

fn archivo<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> { app.path().app_data_dir().ok().map(|d| d.join("pagina.json")) }

pub fn guardar(app: &AppHandle, datos: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let f = archivo(app).ok_or("sin carpeta")?;
    rex_ps1::partidas::escribir(&f, &serde_json::to_vec(datos).map_err(|e| e.to_string())?)
}

/// La marca «rex.copia» se guarda junto con lo demás: si está, el navegador sí alcanzó a escribir esa copia o algo más nuevo.
fn guion(texto: &str) -> Option<String> {
    let v: serde_json::Map<String, serde_json::Value> = serde_json::from_str(texto).ok()?;
    let marca = v.get("rex.copia")?.as_str()?.to_string();
    // En WebView viejos esto va dentro del HTML: un «</script>» en un dato lo cortaría.
    let seguro = |s: String| s.replace('<', "\\u003c").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    let (datos, marca) = (seguro(serde_json::to_string(&v).ok()?), seguro(serde_json::to_string(&marca).ok()?));
    Some(format!("(()=>{{try{{if(location.hostname!=='tauri.localhost'||localStorage.getItem('rex.copia')==={marca})return;const d={datos};localStorage.clear();for(const k in d)localStorage.setItem(k,d[k])}}catch(e){{}}}})();"))
}

#[derive(Default)]
pub struct Pagina(Option<String>);
impl<R: Runtime> Plugin<R> for Pagina {
    fn name(&self) -> &'static str { "rex-pagina" }
    fn initialize(&mut self, app: &AppHandle<R>, _: serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
        self.0 = archivo(app).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| guion(&t));
        Ok(())
    }
    fn initialization_script(&self) -> Option<String> { self.0.clone() }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn guion_sin_cortar_el_html() {
        let g = super::guion(r#"{"a":"</script>","rex.copia":"7"}"#).unwrap();
        assert!(!g.contains("</script>") && g.contains("\\u003c/script>") && g.contains("==='7'") == false && g.contains("===\"7\""));
        assert!(super::guion(r#"{"a":"1"}"#).is_none());
        assert!(super::guion("roto").is_none());
    }
}
