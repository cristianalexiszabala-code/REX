//! Textos de los plugins de RPG Maker MV/MZ (js/plugins.js): menús, misiones, ayudas y avisos
//! que no están en data/. Solo parámetros cuyo nombre dice que se ven y que parecen una frase.
//! Lo cambiado se anota en js/rex_plugins_original.json, y con eso «Deshacer» lo devuelve sin
//! tocar los demás plugins (ni los que pone REX).
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const ANOTADO: &str = "rex_plugins_original.json";

static SE_VE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)text|message|\bmsg|title|label|caption|desc|help|vocab|command ?name|menu ?name|display ?name|テキスト|メッセージ|表示名|表示名称|説明|タイトル|ヘルプ|用語|文言").unwrap()
});
static NO_SE_VE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)file|image|img|picture|font|symbol|switch|variable|sound|\bse\b|bgm|folder|path|script|code|eval|tag|\bkey|class|colou?r|align|position|style|size|width|height|speed|mode|type|plugin|ファイル|画像|フォント|シンボル|スイッチ|変数|タグ|色|揃え|位置|サイズ|幅|速度|スクリプト").unwrap()
});

#[derive(Serialize, Deserialize)]
struct Cambio {
    plugin: String,
    ruta: String,
    original: String,
    nuevo: String,
}

fn plugins_js(data: &Path) -> Option<PathBuf> {
    let p = data.parent()?.join("js").join("plugins.js");
    p.is_file().then_some(p)
}

fn visible(clave: &str, s: &str) -> bool {
    SE_VE.is_match(clave)
        && !NO_SE_VE.is_match(clave)
        && super::rpgmaker::frase(s)
        && !s.contains(['{', '}', '=', '$', ';'])
}

/// Recorre un parámetro. Los de tipo lista o estructura vienen como JSON dentro de un texto.
fn recorrer(v: &mut Value, clave: &str, ruta: &str, f: &mut dyn FnMut(&str, &str, &str) -> Option<String>) -> bool {
    match v {
        Value::String(s) => {
            if s.starts_with(['[', '{', '"']) {
                if let Ok(mut dentro) = serde_json::from_str::<Value>(s) {
                    if recorrer(&mut dentro, clave, ruta, f) {
                        *s = dentro.to_string();
                        return true;
                    }
                    return false;
                }
            }
            match f(clave, ruta, s) {
                Some(t) if &t != s => {
                    *s = t;
                    true
                }
                _ => false,
            }
        }
        Value::Array(a) => a.iter_mut().enumerate().fold(false, |c, (i, x)| recorrer(x, clave, &format!("{ruta}/{i}"), f) | c),
        Value::Object(o) => o.iter_mut().fold(false, |c, (k, x)| recorrer(x, k, &format!("{ruta}/{k}"), f) | c),
        _ => false,
    }
}

/// Textos visibles de los plugins encendidos. Vacío si no hay plugins.js o no se entiende.
pub fn textos(data: &Path) -> Vec<String> {
    let mut v = Vec::new();
    let Some((_, mut lista, _)) = plugins_js(data).and_then(|p| crate::plugins_js::leer_plugins(&p).ok()) else { return v };
    // Si ya se aplicó una traducción, lo que cuenta es el original.
    let anotado = leer_anotado(data);
    for p in lista.iter_mut().filter(|p| p["status"] == true) {
        let nombre = p["name"].as_str().unwrap_or("").to_string();
        recorrer(&mut p["parameters"], "", "", &mut |clave, ruta, s| {
            let s = anotado.iter().find(|c| c.plugin == nombre && c.ruta == ruta && c.nuevo == s).map_or(s, |c| &c.original);
            if visible(clave, s) {
                v.push(s.to_string());
            }
            None
        });
    }
    v
}

fn leer_anotado(data: &Path) -> Vec<Cambio> {
    plugins_js(data)
        .and_then(|p| fs::read_to_string(p.with_file_name(ANOTADO)).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Escribe las traducciones. Parte siempre del original, aunque ya estuviera traducido.
pub fn aplicar(data: &Path, buscar: &dyn Fn(&str) -> Option<String>) -> Result<usize, String> {
    let Some(pj) = plugins_js(data) else { return Ok(0) };
    deshacer(data)?;
    let Ok((antes, mut lista, despues)) = crate::plugins_js::leer_plugins(&pj) else { return Ok(0) };
    let mut cambios = Vec::new();
    for p in lista.iter_mut().filter(|p| p["status"] == true) {
        let plugin = p["name"].as_str().unwrap_or("").to_string();
        recorrer(&mut p["parameters"], "", "", &mut |clave, ruta, s| {
            let t = visible(clave, s).then(|| buscar(s)).flatten().filter(|t| t != s)?;
            cambios.push(Cambio { plugin: plugin.clone(), ruta: ruta.into(), original: s.into(), nuevo: t.clone() });
            Some(t)
        });
    }
    if !cambios.is_empty() {
        // Primero la nota: si algo falla a mitad, se puede deshacer igual.
        let nota = serde_json::to_string(&cambios).map_err(|e| e.to_string())?;
        super::escribir_juego(&pj.with_file_name(ANOTADO), nota)?;
        crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues)?;
    }
    Ok(cambios.len())
}

/// Devuelve los textos originales. Lo que haya cambiado otra persona después no se toca.
pub fn deshacer(data: &Path) -> Result<(), String> {
    let cambios = leer_anotado(data);
    let Some(pj) = plugins_js(data) else { return Ok(()) };
    if !cambios.is_empty() {
        let (antes, mut lista, despues) = crate::plugins_js::leer_plugins(&pj)?;
        let mut hubo = false;
        for p in lista.iter_mut() {
            let nombre = p["name"].as_str().unwrap_or("").to_string();
            hubo |= recorrer(&mut p["parameters"], "", "", &mut |_, ruta, s| {
                cambios.iter().find(|c| c.plugin == nombre && c.ruta == ruta && c.nuevo == s).map(|c| c.original.clone())
            });
        }
        if hubo {
            crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues)?;
        }
    }
    let _ = fs::remove_file(pj.with_file_name(ANOTADO));
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn traduce_y_deshace_plugins() {
        let raiz = std::env::temp_dir().join(format!("rex_plugtxt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = raiz.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(raiz.join("js")).unwrap();
        let misiones = json!([json!({"Title": "Find the ring", "Icon File": "my ring file"}).to_string()]).to_string();
        let lista = [
            json!({"name": "Quest", "status": true, "description": "The quest plugin", "parameters": {
                "Help Text": "Press OK to continue", "Text Color": "dark red one", "Menu Text": "Quests",
                "Quest List Text": misiones, "Open Script Text": "SceneManager.push(Scene_Quest)", "Note Text": "\"Two words\""}}),
            json!({"name": "Off", "status": false, "description": "", "parameters": {"Help Text": "Not used at all"}}),
        ];
        let pj = raiz.join("js").join("plugins.js");
        crate::plugins_js::escribir_plugins(&pj, "var $plugins =\n", &lista, ";\n").unwrap();
        let antes = fs::read_to_string(&pj).unwrap();
        assert_eq!(textos(&data), ["Press OK to continue", "Find the ring", "Two words"]);
        let tr = |t: &str| Some(format!("ES «{t}»"));
        for _ in 0..2 {
            assert_eq!(aplicar(&data, &tr).unwrap(), 3);
            assert_eq!(textos(&data), ["Press OK to continue", "Find the ring", "Two words"]);
        }
        let (_, l, _) = crate::plugins_js::leer_plugins(&pj).unwrap();
        assert_eq!(l[0]["parameters"]["Help Text"], "ES «Press OK to continue»");
        assert_eq!(l[0]["parameters"]["Text Color"], "dark red one");
        let q: Vec<String> = serde_json::from_str(l[0]["parameters"]["Quest List Text"].as_str().unwrap()).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&q[0]).unwrap(), json!({"Title": "ES «Find the ring»", "Icon File": "my ring file"}));
        deshacer(&data).unwrap();
        assert_eq!(fs::read_to_string(&pj).unwrap(), antes);
        assert!(!raiz.join("js").join(ANOTADO).exists());
        let _ = fs::remove_dir_all(&raiz);
    }
}
