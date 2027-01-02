//! Proveedores de traducción. Todos reciben {id: texto} y devuelven {id: traducción}.
//! - ollama: IA local.
//! - openai: cualquier API compatible (Gemini, Groq…).
//! - mistral, cerebras, openrouter: API compatibles con OpenAI, con su dirección por defecto.
//! - azure:  Azure Translator (sin IA generativa).
//! - deepl:  DeepL API (sin IA generativa; claves gratis terminan en ":fx").
//! - google: Google Cloud Translation v2 (sin IA generativa; v0.36).
//! - libre:  LibreTranslate, en el propio PC o en un servidor (sin IA generativa; v0.36).
//! - local:  Firefox Translations (fxtranslate, MPL-2.0): sin IA generativa, sin internet tras bajar el modelo.
//! Las claves solo viven en memoria mientras REX está abierto: nunca se escriben en disco ni en registros.

use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    /// ollama | openai | mistral | cerebras | openrouter | azure | deepl | local
    pub tipo: String,
    pub url: String,
    pub modelo: String,
    #[serde(default)]
    pub clave: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    /// Frases por solicitud.
    pub lote: usize,
    /// Modo híbrido: lo que el revisor de calidad marca como dudoso se manda a este otro
    /// proveedor (normalmente uno de la nube). Si falla, se sigue solo con el principal.
    #[serde(default)]
    pub nube: Option<Box<Config>>,
}

impl Config {
    pub fn nombre(&self) -> String {
        if matches!(self.tipo.as_str(), "azure" | "local" | "deepl" | "google" | "libre") {
            self.tipo.clone()
        } else {
            format!("{}:{}", self.tipo, self.modelo)
        }
    }
    /// ¿Es una IA que entiende instrucciones (glosario y contexto en el mensaje)?
    pub fn es_ia(&self) -> bool {
        // Hy-MT3 y TranslateGemma solo traducen: el glosario les llega como marcas, no en el mensaje.
        matches!(self.tipo.as_str(), "ollama" | "openai" | "mistral" | "cerebras" | "openrouter")
            && !(self.tipo == "ollama" && especial(&self.modelo).is_some())
    }
    /// Pedidos a la vez como mucho (lotes.rs baja solo si el proveedor pide calma).
    pub fn paralelo(&self) -> usize {
        match self.tipo.as_str() {
            // Ya usa varios núcleos por dentro.
            "local" => 1,
            // Ollama atiende los que pueda y pone el resto en fila: así nunca queda esperando.
            "ollama" => 3,
            "libre" => 2,
            "deepl" => 3,
            "azure" => 4,
            _ => 6,
        }
    }
    /// Tope de caracteres por solicitud: en local el modelo tiene poco contexto.
    pub fn tope_caracteres(&self) -> usize {
        match self.tipo.as_str() {
            "ollama" => 1600,
            "azure" | "deepl" | "google" => 9000,
            "libre" => 5000,
            "local" => 120_000,
            // v0.36: hasta 150 frases por envío en las IA de la nube.
            _ => 12000,
        }
    }
}

pub fn nombre_idioma(codigo: &str) -> &str {
    match codigo {
        "en" => "English",
        "ja" => "Japanese",
        "es" => "Spanish (Latin America)",
        "zh-Hans" => "Simplified Chinese",
        "ko" => "Korean",
        "pt" => "Portuguese",
        "fr" => "French",
        "ru" => "Russian",
        "de" => "German",
        "zh" => "Chinese",
        "zh-Hant" => "Traditional Chinese",
        "it" => "Italian",
        "uk" => "Ukrainian",
        "pl" => "Polish",
        "nl" => "Dutch",
        "tr" => "Turkish",
        "ar" => "Arabic",
        "id" => "Indonesian",
        "vi" => "Vietnamese",
        "th" => "Thai",
        otro => otro,
    }
}

/// Modelos de razonamiento de OpenAI: solo aceptan la temperatura por defecto.
fn sin_temperatura(modelo: &str) -> bool {
    let m = modelo.rsplit('/').next().unwrap_or(modelo).to_lowercase();
    m.starts_with("gpt-5") || (m.starts_with('o') && m[1..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Modelos que «piensan» antes de responder y aceptan bajar el esfuerzo.
fn piensa(modelo: &str) -> bool {
    let m = modelo.rsplit('/').next().unwrap_or(modelo).to_lowercase();
    (sin_temperatura(modelo) && !m.contains("chat") && !m.contains("pro")) || m.starts_with("gpt-oss")
}

/// Dirección base de los proveedores compatibles con OpenAI que REX conoce.
/// Si el usuario escribe otra en la configuración, se usa la suya.
fn base_compatible(cfg: &Config) -> Option<String> {
    if !cfg.url.trim().is_empty() {
        return Some(cfg.url.trim().trim_end_matches('/').to_string());
    }
    match cfg.tipo.as_str() {
        "mistral" => Some("https://api.mistral.ai/v1".into()),
        "cerebras" => Some("https://api.cerebras.ai/v1".into()),
        "openrouter" => Some("https://openrouter.ai/api/v1".into()),
        _ => None,
    }
}

/// DeepL: las claves gratis terminan en ":fx" y van a otro servidor.
fn base_deepl(cfg: &Config, clave: &str) -> String {
    if !cfg.url.trim().is_empty() {
        return cfg.url.trim().trim_end_matches('/').to_string();
    }
    if clave.ends_with(":fx") {
        "https://api-free.deepl.com".into()
    } else {
        "https://api.deepl.com".into()
    }
}

/// Códigos de idioma de DeepL. En destino, inglés, portugués y chino necesitan variante.
fn idioma_deepl(codigo: &str, destino: bool) -> String {
    match (codigo, destino) {
        ("en", true) => "EN-US".into(),
        ("pt", true) => "PT-BR".into(),
        ("zh-Hans" | "zh", true) => "ZH-HANS".into(),
        ("zh-Hant", true) => "ZH-HANT".into(),
        ("zh-Hans" | "zh-Hant", false) => "ZH".into(),
        (otro, _) => otro.split('-').next().unwrap_or(otro).to_uppercase(),
    }
}

/// DeepL acepta hasta 50 textos por solicitud.
const DEEPL_MAX_TEXTOS: usize = 50;
/// Google Cloud acepta hasta 128 textos por solicitud.
const GOOGLE_MAX_TEXTOS: usize = 128;

pub enum Fallo {
    /// Límite de peticiones (429): esperar estos segundos.
    Esperar(u64),
    /// Error que no se arregla reintentando (clave mala, modelo no existe…).
    Grave(String),
    /// Fallo pasajero (red, servidor caído): se puede reintentar.
    Leve(String),
    /// Respondió, pero sin nada que sirva: se reintenta con menos texto.
    Rota(String),
}

/// Pistas para la IA (v0.36): glosario fijo del juego y contexto por id de línea.
#[derive(Default, Clone)]
pub struct Pistas {
    pub glosario: BTreeMap<String, String>,
    pub contexto: BTreeMap<String, String>,
}

/// Modelos de Ollama hechos solo para traducir. No siguen órdenes en JSON:
/// van frase por frase, con el formato de su ficha oficial.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Especial {
    /// Tencent Hy-MT3 / Hy-MT2 (Apache-2.0). Ej.: hf.co/tencent/Hy-MT3-7B-GGUF:Q4_K_M
    HyMt,
    /// Google TranslateGemma (4b, 12b, 27b). Ej.: translategemma:4b
    TranslateGemma,
}

pub fn especial(modelo: &str) -> Option<Especial> {
    let m = modelo.to_lowercase();
    if m.contains("hy-mt") || m.contains("hymt") || m.contains("hunyuan-mt") {
        Some(Especial::HyMt)
    } else if m.contains("translategemma") {
        Some(Especial::TranslateGemma)
    } else {
        None
    }
}

/// Nombre del idioma en chino (Hy-MT pide nombres chinos en sus órdenes chinas).
fn nombre_chino(codigo: &str) -> Option<&'static str> {
    Some(match codigo {
        "zh" | "zh-Hans" => "简体中文",
        "zh-Hant" => "繁体中文",
        "en" => "英语",
        "ja" => "日语",
        "ko" => "韩语",
        "es" => "西班牙语",
        "pt" => "葡萄牙语",
        "fr" => "法语",
        "de" => "德语",
        "ru" => "俄语",
        "it" => "意大利语",
        _ => return None,
    })
}

/// La orden para un modelo especial, con el texto ya dentro.
pub fn indicacion(e: Especial, origen: &str, destino: &str, texto: &str) -> String {
    let marcas = texto.contains('⟦');
    match e {
        Especial::HyMt => {
            let chino = origen.starts_with("zh") || destino.starts_with("zh");
            match (chino, nombre_chino(destino), marcas) {
                (true, Some(d), false) => {
                    format!("将以下文本翻译为{d}，注意只需要输出翻译后的结果，不要额外解释：\n\n{texto}")
                }
                (true, Some(d), true) => format!("请将以下文本准确翻译为{d}。\n你必须在译文中保留等量的分隔符，绝对不可遗漏、转义或翻译该符号，并注意分隔符的位置。\n\n{texto}"),
                (_, _, false) => format!(
                    "Translate the following text into {}. Note that you should only output the translated result without any additional explanation:\n\n{texto}",
                    nombre_idioma(destino)
                ),
                (_, _, true) => format!(
                    "Please accurately translate the following text into {}.\nYou must retain the exact same number of delimiters in the translation. Strictly do not omit, escape, or translate these symbols, and pay close attention to their placement.\n\n{texto}",
                    nombre_idioma(destino)
                ),
            }
        }
        Especial::TranslateGemma => {
            let (o, d) = (nombre_idioma(origen), nombre_idioma(destino));
            format!(
                "You are a professional {o} ({origen}) to {d} ({destino}) translator. Your goal is to accurately convey the meaning and nuances of the original {o} text while adhering to {d} grammar, vocabulary, and cultural sensitivities.\nProduce only the {d} translation, without any additional explanations or commentary. Please translate the following {o} text into {d}:\n\n\n{texto}"
            )
        }
    }
}

/// Opciones recomendadas por cada ficha oficial.
fn opciones_especial(e: Especial, modelo: &str) -> Value {
    match e {
        Especial::HyMt if modelo.to_lowercase().contains("30b") => {
            json!({"temperature": 0.7, "top_p": 1.0, "num_ctx": 8192, "num_predict": 1024})
        }
        Especial::HyMt => json!({"temperature": 0.7, "top_p": 0.6, "top_k": 20, "repeat_penalty": 1.05,
            "num_ctx": 8192, "num_predict": 1024}),
        Especial::TranslateGemma => json!({"temperature": 0.1, "num_ctx": 4096, "num_predict": 1024}),
    }
}

/// Tope de palabras de la respuesta en Ollama: sin él, un modelo que se queda repitiendo no para
/// hasta agotar el tiempo (4 minutos) y la traducción parece congelada.
fn tope_respuesta(lineas: usize, bytes: usize) -> usize {
    (200 + 24 * lineas + 2 * bytes).min(3000)
}

fn instrucciones(origen: &str, destino: &str, pistas: &Pistas) -> String {
    let mut s = format!(
        "You are a professional video game translator. Translate every value of the JSON object \"lines\" from {} to {}. \
Keep the meaning, tone and line breaks. Keep every token like ⟦0⟧ ⟦1⟧ exactly once and in a natural position. \
Do not translate or add ids. Answer only with JSON: {{\"translations\": {{\"<id>\": \"<translation>\"}}}}.",
        nombre_idioma(origen),
        nombre_idioma(destino)
    );
    if !pistas.glosario.is_empty() {
        s.push_str(" \"glossary\" gives the fixed translation of names in this game: always use exactly those.");
    }
    if !pistas.contexto.is_empty() {
        s.push_str(" \"context\" says what some lines are (type, speaker, previous line): use it only to choose words, gender and tone; never translate it or put it in the answer.");
    }
    s
}

/// Mensaje con las líneas y, si hay, el glosario y el contexto.
fn mensaje(lineas: &BTreeMap<String, String>, pistas: &Pistas) -> String {
    let mut m = json!({"lines": lineas});
    if !pistas.glosario.is_empty() {
        m["glossary"] = json!(pistas.glosario);
    }
    if !pistas.contexto.is_empty() {
        m["context"] = json!(pistas.contexto);
    }
    m.to_string()
}

static PAR: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r#""(\d+)"\s*:\s*("(?:[^"\\]|\\.)*")"#).unwrap());

fn leer_traducciones(contenido: &str) -> Result<BTreeMap<String, String>, Fallo> {
    let limpio = contenido
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```");
    let v: Value = match serde_json::from_str(limpio) {
        Ok(v) => v,
        Err(_) => {
            // Respuesta cortada o con una coma de más: se rescatan las líneas que llegaron enteras.
            let buenas: BTreeMap<String, String> = PAR
                .captures_iter(limpio)
                .filter_map(|c| Some((c[1].to_string(), serde_json::from_str::<String>(&c[2]).ok()?)))
                .collect();
            return if buenas.is_empty() { Err(Fallo::Rota("la IA no respondió JSON válido".into())) } else { Ok(buenas) };
        }
    };
    let obj = v
        .get("translations")
        .unwrap_or(&v)
        .as_object()
        .ok_or(Fallo::Rota("faltan las traducciones".into()))?;
    Ok(obj
        .iter()
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
        .collect())
}

/// El modelo del PC no terminó a tiempo (casi siempre, porque se quedó repitiendo).
pub const TARDO: &str = "tardó demasiado";

async fn revisar(r: reqwest::Response) -> Result<Value, Fallo> {
    let estado = r.status();
    if estado.as_u16() == 429 {
        let s = r
            .headers()
            .get("retry-after")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        return Err(Fallo::Esperar(s));
    }
    let cuerpo = r.text().await.unwrap_or_default();
    if estado.as_u16() == 456 {
        return Err(Fallo::Grave(
            "se acabó la cuota de caracteres de DeepL de este mes".into(),
        ));
    }
    // El filtro de contenido del servicio rechazó algún texto: no es culpa de la clave. Se repite en
    // trozos más pequeños y solo se queda sin traducir la línea rechazada.
    if matches!(estado.as_u16(), 400 | 403)
        && ["content_filter", "content_policy", "content management policy", "moderation", "flagged"]
            .iter()
            .any(|x| cuerpo.to_lowercase().contains(x))
    {
        return Err(Fallo::Rota("el servicio rechazó el contenido de algún texto".into()));
    }
    if estado.as_u16() == 401 || estado.as_u16() == 403 {
        return Err(Fallo::Grave(
            "la clave no es válida o no tiene permiso".into(),
        ));
    }
    if estado.as_u16() == 404 {
        if cuerpo.contains("not found, try pulling") {
            return Err(Fallo::Grave("Ollama no encuentra los archivos de ese modelo. Instálalo de nuevo con «ollama pull NOMBRE» o elige otro".into()));
        }
        return Err(Fallo::Grave(
            "no existe ese modelo o dirección; revisa el nombre".into(),
        ));
    }
    if !estado.is_success() {
        let corto: String = cuerpo.chars().take(200).collect();
        return Err(if estado.is_server_error() {
            Fallo::Leve(format!("el servidor falló ({estado})"))
        } else {
            Fallo::Grave(format!("error {estado}: {corto}"))
        });
    }
    serde_json::from_str(&cuerpo).map_err(|_| Fallo::Leve("respuesta ilegible".into()))
}

pub async fn traducir(
    cliente: &reqwest::Client,
    cfg: &Config,
    origen: &str,
    destino: &str,
    lineas: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, Fallo> {
    traducir_con(cliente, cfg, origen, destino, lineas, &Pistas::default()).await
}

/// Igual que `traducir`, con glosario y contexto (solo las IA los usan).
pub async fn traducir_con(
    cliente: &reqwest::Client,
    cfg: &Config,
    origen: &str,
    destino: &str,
    lineas: &BTreeMap<String, String>,
    pistas: &Pistas,
) -> Result<BTreeMap<String, String>, Fallo> {
    let red = |e: reqwest::Error| {
        if e.is_timeout() && cfg.tipo == "ollama" {
            // Repetir el mismo lote daría lo mismo: se parte y cada línea gasta un intento.
            Fallo::Rota(TARDO.into())
        } else if e.is_timeout() {
            Fallo::Leve(TARDO.into())
        } else if e.is_connect() && cfg.tipo == "ollama" {
            Fallo::Grave(format!(
                "no pude conectar con Ollama ({}). ¿Está abierto?",
                cfg.url
            ))
        } else if e.is_connect() {
            Fallo::Leve("sin conexión".into())
        } else {
            Fallo::Leve(e.to_string())
        }
    };
    match cfg.tipo.as_str() {
        "ollama" if especial(&cfg.modelo).is_some() => {
            let e = especial(&cfg.modelo).unwrap();
            let url = format!("{}/api/chat", cfg.url.trim_end_matches('/'));
            let mut salida = BTreeMap::new();
            // Frase por frase: estos modelos traducen un texto por pedido.
            for (id, texto) in lineas {
                let mut opciones = opciones_especial(e, &cfg.modelo);
                opciones["num_predict"] = json!(tope_respuesta(1, texto.len()).min(1024));
                let cuerpo = json!({
                    "model": cfg.modelo, "stream": false, "keep_alive": "30m",
                    "options": opciones,
                    "messages": [{"role": "user", "content": indicacion(e, origen, destino, texto)}]
                });
                let r = cliente.post(&url).json(&cuerpo).send().await.map_err(red)?;
                let v = revisar(r).await?;
                let t = v["message"]["content"].as_str().unwrap_or("").trim();
                if !t.is_empty() {
                    salida.insert(id.clone(), t.to_string());
                }
            }
            Ok(salida)
        }
        "ollama" => {
            // Esquema JSON: obliga a devolver exactamente estos id.
            let props: Map<String, Value> = lineas
                .keys()
                .map(|k| (k.clone(), json!({"type": "string"})))
                .collect();
            let esquema = json!({"type": "object", "properties": {"translations": {"type": "object", "properties": props,
                "required": lineas.keys().collect::<Vec<_>>()}}, "required": ["translations"]});
            let cuerpo = json!({
                "model": cfg.modelo, "stream": false, "think": false, "keep_alive": "30m", "format": esquema,
                "options": {"temperature": 0.1, "num_ctx": 4096,
                    "num_predict": tope_respuesta(lineas.len(), lineas.values().map(String::len).sum())},
                "messages": [
                    {"role": "system", "content": instrucciones(origen, destino, pistas)},
                    {"role": "user", "content": mensaje(lineas, pistas)}
                ]
            });
            let r = cliente
                .post(format!("{}/api/chat", cfg.url.trim_end_matches('/')))
                .json(&cuerpo)
                .send()
                .await
                .map_err(red)?;
            let v = revisar(r).await?;
            leer_traducciones(v["message"]["content"].as_str().unwrap_or(""))
        }
        "openai" | "mistral" | "cerebras" | "openrouter" => {
            let clave = cfg
                .clave
                .as_deref()
                .filter(|c| !c.is_empty())
                .ok_or(Fallo::Grave("falta la clave de la API".into()))?;
            let base = base_compatible(cfg)
                .ok_or(Fallo::Grave("falta la dirección de la API".into()))?;
            let mut cuerpo = json!({
                "model": cfg.modelo, "temperature": 0.1, "response_format": {"type": "json_object"},
                "messages": [
                    {"role": "system", "content": instrucciones(origen, destino, pistas)},
                    {"role": "user", "content": mensaje(lineas, pistas)}
                ]
            });
            // ChatGPT (gpt-5…, o3…) rechaza «temperature» distinta de 1: se deja la suya.
            if sin_temperatura(&cfg.modelo) {
                cuerpo.as_object_mut().map(|o| o.remove("temperature"));
            }
            // Traducir no necesita pensar largo: con esfuerzo bajo responde mucho antes.
            if piensa(&cfg.modelo) {
                if cfg.tipo == "openrouter" {
                    cuerpo["reasoning"] = json!({"effort": "low"});
                } else {
                    cuerpo["reasoning_effort"] = json!("low");
                }
            }
            let mut pedido = cliente
                .post(format!("{base}/chat/completions"))
                .bearer_auth(clave);
            if cfg.tipo == "openrouter" {
                // Opcional: así REX aparece con su nombre en el panel de OpenRouter.
                pedido = pedido.header("X-Title", "REX");
            }
            let otra = pedido.try_clone();
            let r = pedido.json(&cuerpo).send().await.map_err(red)?;
            let v = match (revisar(r).await, otra) {
                // Algún modelo no acepta bajar el esfuerzo: se repite sin esa opción.
                (Err(Fallo::Grave(e)), Some(otra)) if piensa(&cfg.modelo) && e.contains("reasoning") => {
                    cuerpo.as_object_mut().map(|o| (o.remove("reasoning"), o.remove("reasoning_effort")));
                    revisar(otra.json(&cuerpo).send().await.map_err(red)?).await?
                }
                (r, _) => r?,
            };
            leer_traducciones(v["choices"][0]["message"]["content"].as_str().unwrap_or(""))
        }
        "azure" => {
            let clave = cfg
                .clave
                .as_deref()
                .filter(|c| !c.is_empty())
                .ok_or(Fallo::Grave("falta la clave de Azure".into()))?;
            let ids: Vec<&String> = lineas.keys().collect();
            // Las marcas ⟦n⟧ se envuelven para que Azure no las toque.
            let cuerpo: Vec<Value> = ids
                .iter()
                .map(|k| {
                    // Los saltos de línea se mandan como <br/> para que Azure no los junte.
                    let t = html_escape(&lineas[*k]).replace('\n', "<br/>");
                    json!({"Text": MARCA.replace_all(&t, "<span class=\"notranslate\">$0</span>")})
                })
                .collect();
            let azure = |c: &str| {
                if c == "zh" {
                    "zh-Hans".to_string()
                } else {
                    c.to_string()
                }
            };
            let desde = if origen == "auto" {
                String::new()
            } else {
                format!("&from={}", azure(origen))
            };
            let url = format!("https://api.cognitive.microsofttranslator.com/translate?api-version=3.0{desde}&to={}&textType=html", azure(destino));
            let r = cliente
                .post(url)
                .header("Ocp-Apim-Subscription-Key", clave)
                .header(
                    "Ocp-Apim-Subscription-Region",
                    cfg.region.as_deref().unwrap_or("global"),
                )
                .json(&cuerpo)
                .send()
                .await
                .map_err(red)?;
            let v = revisar(r).await?;
            Ok(ids
                .iter()
                .zip(v.as_array().into_iter().flatten())
                .filter_map(|(k, r)| {
                    r["translations"][0]["text"].as_str().map(|t| {
                        (
                            (*k).clone(),
                            html_unescape(&BR.replace_all(&QUITAR.replace_all(t, "$1"), "\n")),
                        )
                    })
                })
                .collect())
        }
        "deepl" => {
            let clave = cfg
                .clave
                .as_deref()
                .filter(|c| !c.is_empty())
                .ok_or(Fallo::Grave("falta la clave de DeepL".into()))?;
            let url = format!("{}/v2/translate", base_deepl(cfg, clave));
            let ids: Vec<&String> = lineas.keys().collect();
            let mut salida = BTreeMap::new();
            for grupo in ids.chunks(DEEPL_MAX_TEXTOS) {
                // Igual que con Azure: las marcas ⟦n⟧ van en <span translate="no"> y los saltos como <br/>.
                let textos: Vec<String> = grupo
                    .iter()
                    .map(|k| {
                        let t = html_escape(&lineas[*k]).replace('\n', "<br/>");
                        MARCA
                            .replace_all(&t, "<span translate=\"no\">$0</span>")
                            .into_owned()
                    })
                    .collect();
                let mut cuerpo = json!({
                    "text": textos,
                    "target_lang": idioma_deepl(destino, true),
                    "tag_handling": "html",
                });
                if origen != "auto" {
                    cuerpo["source_lang"] = json!(idioma_deepl(origen, false));
                }
                let r = cliente
                    .post(&url)
                    .header("Authorization", format!("DeepL-Auth-Key {clave}"))
                    .json(&cuerpo)
                    .send()
                    .await
                    .map_err(red)?;
                let v = revisar(r).await?;
                for (k, t) in grupo
                    .iter()
                    .zip(v["translations"].as_array().into_iter().flatten())
                {
                    if let Some(t) = t["text"].as_str() {
                        salida.insert(
                            (*k).clone(),
                            html_unescape(&BR.replace_all(&QUITAR.replace_all(t, "$1"), "\n")),
                        );
                    }
                }
            }
            Ok(salida)
        }
        // v0.36: Google Cloud Translation (sin IA generativa; 500 000 caracteres gratis al mes).
        "google" => {
            let clave = cfg
                .clave
                .as_deref()
                .filter(|c| !c.is_empty())
                .ok_or(Fallo::Grave("falta la clave de Google Cloud".into()))?;
            let g = |c: &str| match c {
                "zh" | "zh-Hans" => "zh-CN".to_string(),
                "zh-Hant" => "zh-TW".to_string(),
                otro => otro.to_string(),
            };
            let ids: Vec<&String> = lineas.keys().collect();
            let mut salida = BTreeMap::new();
            for grupo in ids.chunks(GOOGLE_MAX_TEXTOS) {
                let textos: Vec<String> = grupo
                    .iter()
                    .map(|k| {
                        let t = html_escape(&lineas[*k]).replace('\n', "<br/>");
                        MARCA
                            .replace_all(&t, "<span translate=\"no\">$0</span>")
                            .into_owned()
                    })
                    .collect();
                let mut cuerpo = json!({"q": textos, "target": g(destino), "format": "html"});
                if origen != "auto" {
                    cuerpo["source"] = json!(g(origen));
                }
                let r = cliente
                    .post(format!(
                        "{}/language/translate/v2",
                        if cfg.url.is_empty() { "https://translation.googleapis.com" } else { cfg.url.trim_end_matches('/') }
                    ))
                    .header("X-Goog-Api-Key", clave)
                    .json(&cuerpo)
                    .send()
                    .await
                    .map_err(red)?;
                let v = revisar(r).await?;
                for (k, t) in grupo
                    .iter()
                    .zip(v["data"]["translations"].as_array().into_iter().flatten())
                {
                    if let Some(t) = t["translatedText"].as_str() {
                        salida.insert(
                            (*k).clone(),
                            html_unescape(&BR.replace_all(&QUITAR.replace_all(t, "$1"), "\n")),
                        );
                    }
                }
            }
            Ok(salida)
        }
        // v0.36: LibreTranslate (código abierto, se puede tener en el propio PC). Solo se envía
        // el texto entre códigos y saltos de línea, así no puede romper las marcas.
        "libre" => {
            let base = if cfg.url.trim().is_empty() {
                "http://127.0.0.1:5000".to_string()
            } else {
                cfg.url.trim_end_matches('/').to_string()
            };
            let l = |c: &str| match c {
                "zh" => "zh-Hans".to_string(),
                otro => otro.to_string(),
            };
            let partes: Vec<(&String, Vec<local::Pieza>)> =
                lineas.iter().map(|(k, t)| (k, local::piezas(t))).collect();
            let textos: Vec<&str> = partes
                .iter()
                .flat_map(|(_, ps)| ps.iter())
                .filter_map(|p| match p {
                    local::Pieza::Traducir { texto, .. } => Some(texto.as_str()),
                    _ => None,
                })
                .collect();
            let mut cuerpo = json!({"q": textos, "source": if origen == "auto" { "auto".into() } else { l(origen) },
                "target": l(destino), "format": "text"});
            if let Some(c) = cfg.clave.as_deref().filter(|c| !c.is_empty()) {
                cuerpo["api_key"] = json!(c);
            }
            let r = cliente
                .post(format!("{base}/translate"))
                .json(&cuerpo)
                .send()
                .await
                .map_err(|e| {
                    if e.is_connect() {
                        Fallo::Grave(format!("no pude conectar con LibreTranslate ({base}). ¿Está abierto?"))
                    } else {
                        red(e)
                    }
                })?;
            let v = revisar(r).await?;
            let mut hechas = v["translatedText"]
                .as_array()
                .ok_or(Fallo::Leve("LibreTranslate no devolvió la lista".into()))?
                .iter()
                .map(|t| t.as_str().unwrap_or("").to_string());
            Ok(partes
                .into_iter()
                .map(|(k, ps)| {
                    let t: String = ps
                        .into_iter()
                        .map(|p| match p {
                            local::Pieza::Fija(f) => f,
                            local::Pieza::Traducir { antes, texto, despues } => {
                                let h = hechas.next().filter(|h| !h.trim().is_empty()).unwrap_or(texto);
                                format!("{antes}{h}{despues}")
                            }
                        })
                        .collect();
                    (k.clone(), t)
                })
                .collect())
        }
        #[cfg(feature = "local")]
        "local" => {
            let (o, d, l) = (origen.to_string(), destino.to_string(), lineas.clone());
            tauri::async_runtime::spawn_blocking(move || local::traducir(&o, &d, &l))
                .await
                .map_err(|e| Fallo::Leve(e.to_string()))?
        }
        otro => Err(Fallo::Grave(format!("proveedor desconocido: {otro}"))),
    }
}

/// Traductor local sin IA generativa. Los modelos (decenas de MB) se bajan una vez por par de idiomas
/// y quedan en la caché del sistema. Las marcas ⟦n⟧ no pasan por el modelo: se traduce cada trozo
/// de texto entre códigos y luego se vuelven a pegar en su sitio.
/// Al jugar, el traductor sin IA suelta sus modelos (ver `local::soltar`).
#[cfg_attr(not(feature = "local"), allow(dead_code))]
pub fn soltar_local() {
    #[cfg(feature = "local")]
    local::soltar();
}

/// Sin la función "local" (celular) solo quedan las piezas y el pulido, que usa Google.
#[cfg_attr(not(feature = "local"), allow(dead_code, unused_imports))]
mod local {
    use super::Fallo;
    #[cfg(feature = "local")]
    use fxtranslate::{
        cache::Cache,
        engine::Translation,
        fetch::{DownloadOutcome, Fetch, FetchError, NetworkFetch, Sink},
        loader::load_translation,
    };
    use std::collections::{BTreeMap, HashMap};
    use std::sync::{Arc, LazyLock, Mutex};

    /// El motor solo se lee al traducir (cada hilo tiene su propia memoria de trabajo), así que
    /// varios hilos lo comparten sin turnarse.
    #[cfg(feature = "local")]
    pub(super) struct Motor {
        t: Translation,
        hilos: usize,
    }
    #[cfg(feature = "local")]
    impl Motor {
        fn traducir(&self, bloque: &[&str]) -> Vec<String> {
            match &self.t {
                Translation::Direct(e) => e.translate_batch(bloque),
                Translation::Pivot { first, second, .. } => {
                    let medio = first.translate_batch(bloque);
                    second.translate_batch(&medio.iter().map(String::as_str).collect::<Vec<_>>())
                }
            }
        }
    }

    #[cfg(feature = "local")]
    static MOTORES: LazyLock<Mutex<HashMap<String, Arc<Motor>>>> =
        LazyLock::new(Default::default);
    static TROZOS: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"⟦\d+⟧|\n").unwrap());

    /// Igual que la descarga normal, pero avisa a la pantalla de cuánto lleva.
    #[cfg(feature = "local")]
    struct ConAvance(NetworkFetch);
    #[cfg(feature = "local")]
    impl Fetch for ConAvance {
        fn get(&self, url: &str) -> Result<Vec<u8>, String> {
            self.0.get(url)
        }
        fn get_to(
            &self,
            url: &str,
            desde: u64,
            sink: &mut dyn Sink,
            avance: &mut dyn FnMut(u64, Option<u64>),
        ) -> Result<DownloadOutcome, FetchError> {
            let nombre = url.rsplit('/').next().unwrap_or("modelo").to_string();
            let que = if nombre.contains("vocab") || nombre.contains(".spm") {
                "vocabulario"
            } else if nombre.contains("lex") {
                "lista de palabras"
            } else {
                "modelo"
            };
            crate::traduccion::consola(format!("⬇ Descargando {que} ({nombre})…"));
            let mut ultimo = std::time::Instant::now();
            let r = self.0.get_to(url, desde, sink, &mut |h, t| {
                avance(h, t);
                if ultimo.elapsed().as_millis() > 150 {
                    ultimo = std::time::Instant::now();
                    crate::traduccion::descarga(que, h, t, false);
                }
            });
            crate::traduccion::descarga(que, 0, None, true);
            r
        }
    }

    /// Suelta los modelos cargados (decenas de MB por par de idiomas). Si alguno se está
    /// usando, se libera al terminar; la próxima vez se cargan del disco en ~1 s.
    #[cfg(feature = "local")]
    pub(crate) fn soltar() {
        if let Ok(mut m) = MOTORES.lock() {
            m.clear();
        }
    }

    #[cfg(feature = "local")]
    fn motor(o: &str, d: &str) -> Result<Arc<Motor>, Fallo> {
        let clave = format!("{o}-{d}");
        // Uno a la vez: dos pedidos juntos no bajan ni cargan el mismo modelo dos veces.
        static CARGANDO: Mutex<()> = Mutex::new(());
        let _turno = CARGANDO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = MOTORES.lock().unwrap().get(&clave) {
            return Ok(m.clone());
        }
        let o2 = if o == "zh-Hans" { "zh" } else { o };
        crate::traduccion::consola(format!(
            "Preparando el traductor sin IA {o}→{d} (la primera vez descarga el modelo)…"
        ));
        let inicio = std::time::Instant::now();
        let m = load_translation(&ConAvance(NetworkFetch::new()), &Cache::locate(), o2, d)
            .map_err(|e| {
                Fallo::Grave(format!("no pude preparar el traductor local {o}→{d}: {e}"))
            })?;
        // Varios núcleos a la vez; se dejan libres algunos para Windows y la ventana.
        let hilos = std::thread::available_parallelism()
            // v0.36: 3 de cada 4 núcleos (antes la mitad, máx. 6).
            .map(|n| (n.get() * 3 / 4).clamp(1, 16))
            .unwrap_or(2);
        crate::traduccion::consola(format!(
            "Traductor sin IA listo en {:.1} s · usa {hilos} núcleos",
            inicio.elapsed().as_secs_f64()
        ));
        let m = Arc::new(Motor { t: m, hilos });
        MOTORES.lock().unwrap().insert(clave, m.clone());
        Ok(m)
    }

    /// Términos típicos de menús de juego: el modelo general los traduce mal sin contexto
    /// (por ejemplo «Save» → «Ahorrar», «セーブ» → «ahorrar»).
    fn glosario(d: &str, t: &str) -> Option<&'static str> {
        if d != "es" {
            return None;
        }
        Some(match t.trim().to_lowercase().as_str() {
            "save" | "セーブ" => "Guardar",
            "load" | "ロード" => "Cargar",
            "items" | "item" | "アイテム" => "Objetos",
            "skill" | "skills" | "スキル" => "Habilidades",
            "equip" | "装備" => "Equipar",
            "status" | "ステータス" => "Estado",
            "options" | "オプション" => "Opciones",
            "game end" | "ゲーム終了" => "Salir del juego",
            "fight" | "戦う" => "Luchar",
            "escape" | "逃げる" => "Huir",
            "attack" | "攻撃" => "Atacar",
            "guard" | "防御" => "Defender",
            "new game" | "ニューゲーム" => "Nueva partida",
            "continue" | "コンティニュー" => "Continuar",
            "level" | "レベル" => "Nivel",
            "hp" => "PV",
            "mp" => "PM",
            "tp" => "PT",
            "max hp" => "PV máx.",
            "max mp" => "PM máx.",
            "exp" => "EXP",
            "to title" | "タイトルへ" => "Ir al título",
            "cancel" | "やめる" => "Cancelar",
            "buy" | "購入する" => "Comprar",
            "sell" | "売却する" => "Vender",
            "weapon" | "武器" => "Arma",
            "armor" | "防具" => "Armadura",
            "key items" | "大事なもの" => "Objetos clave",
            _ => return None,
        })
    }

    /// Frases por bloque: cada bloque espera a su frase más larga, así que se agrupan por largo.
    const BLOQUE: usize = 16;

    /// Traduce muchos trozos de una vez, sin repetidos y ordenados por largo. Cada núcleo toma
    /// el siguiente bloque apenas termina el suyo (antes todos esperaban al más lento).
    #[cfg(feature = "local")]
    fn en_lote(m: &Motor, trozos: &[&str]) -> Vec<String> {
        let mut unicos: Vec<&str> = trozos.to_vec();
        unicos.sort_by_key(|t| (t.chars().count(), *t));
        unicos.dedup();
        // Los largos primero, para que al final no quede un núcleo solo con el más pesado.
        let bloques: Vec<&[&str]> = unicos.chunks(BLOQUE).rev().collect();
        let siguiente = std::sync::atomic::AtomicUsize::new(0);
        let hechos: Mutex<HashMap<&str, String>> = Mutex::new(HashMap::with_capacity(unicos.len()));
        std::thread::scope(|s| {
            for _ in 0..m.hilos.min(bloques.len()) {
                s.spawn(|| loop {
                    let i = siguiente.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(bloque) = bloques.get(i) else { break };
                    let r = m.traducir(bloque);
                    hechos.lock().unwrap_or_else(|e| e.into_inner()).extend(bloque.iter().copied().zip(r));
                });
            }
        });
        let hechos = hechos.into_inner().unwrap_or_else(|e| e.into_inner());
        trozos.iter().map(|t| hechos.get(t).cloned().unwrap_or_default()).collect()
    }

    /// Parte un texto largo por frases: el modelo solo ve unas 127 piezas y lo que pasa de ahí se
    /// pierde o sale repetido.
    pub(super) fn trocear(texto: &str) -> Vec<&str> {
        // El japonés y el chino gastan más piezas por letra.
        let tope = if texto.chars().any(|c| c as u32 >= 0x3040) { 60 } else { 280 };
        let (mut v, mut resto) = (Vec::new(), texto.trim());
        while resto.chars().count() > tope {
            let (mut frase, mut coma, mut fin) = (0, 0, 0);
            let mut previo = ' ';
            for (i, c) in resto.char_indices().take(tope) {
                fin = i + c.len_utf8();
                match c {
                    '。' | '！' | '？' => frase = fin,
                    '、' => coma = fin,
                    _ if c.is_whitespace() && matches!(previo, '.' | '!' | '?' | '…' | '"' | '”') => frase = fin,
                    _ if c.is_whitespace() => coma = fin,
                    _ => {}
                }
                previo = c;
            }
            let corte = [frase, coma, fin].into_iter().find(|x| *x > 0).unwrap_or(resto.len());
            v.push(resto[..corte].trim());
            resto = resto[corte..].trim_start();
        }
        if !resto.is_empty() || v.is_empty() {
            v.push(resto);
        }
        v
    }

    /// Parte un texto en piezas: códigos ⟦n⟧ y saltos de línea quedan tal cual;
    /// el texto entre ellos se traduce (o se toma del glosario).
    pub(super) enum Pieza {
        Fija(String),
        Traducir {
            antes: String,
            texto: String,
            despues: String,
        },
    }
    pub(super) fn piezas(texto: &str) -> Vec<Pieza> {
        let mut v = Vec::new();
        let mut ultimo = 0;
        let trozo = |t: &str, v: &mut Vec<Pieza>| {
            let r = t.trim();
            if r.chars().any(char::is_alphabetic) {
                v.push(Pieza::Traducir {
                    antes: t[..t.len() - t.trim_start().len()].into(),
                    texto: r.into(),
                    despues: t[t.trim_end().len()..].into(),
                });
            } else if !t.is_empty() {
                v.push(Pieza::Fija(t.into()));
            }
        };
        for c in TROZOS.find_iter(texto) {
            trozo(&texto[ultimo..c.start()], &mut v);
            v.push(Pieza::Fija(c.as_str().into()));
            ultimo = c.end();
        }
        trozo(&texto[ultimo..], &mut v);
        v
    }

    static BYTES: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?:<0x[0-9A-Fa-f]{2}>)+").unwrap());

    /// Arregla detalles del modelo: letras sueltas en bytes (<0xC3><0x81> → Á) y signos ¡ ¿ sin cerrar.
    pub(super) fn pulir(t: &str) -> String {
        let mut t = BYTES
            .replace_all(t, |c: &regex::Captures| {
                let b: Vec<u8> = c[0]
                    .split('>')
                    .filter_map(|x| x.strip_prefix("<0x"))
                    .filter_map(|h| u8::from_str_radix(h, 16).ok())
                    .collect();
                String::from_utf8_lossy(&b).into_owned()
            })
            .into_owned();
        let fin = t.trim_end().chars().last();
        if let Some(rest) = t.strip_prefix('¿') {
            if fin == Some('!') {
                t = format!("¡{rest}");
            } else if fin != Some('?') {
                t = rest.to_string();
            }
        } else if let Some(rest) = t.strip_prefix('¡') {
            if fin == Some('?') {
                t = format!("¿{rest}");
            } else if fin != Some('!') {
                t = rest.to_string();
            }
        }
        t
    }

    #[cfg(feature = "local")]
    pub fn traducir(
        o: &str,
        d: &str,
        lineas: &BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, String>, Fallo> {
        // Juegos que mezclan idiomas (o «De: Inglés» en uno japonés): lo que viene en japonés va con
        // el modelo japonés; con el otro saldría igual o repetido.
        if !matches!(o, "ja" | "zh" | "zh-Hans" | "zh-Hant") && d != "ja" {
            let (ja, resto): (BTreeMap<_, _>, BTreeMap<_, _>) =
                lineas.iter().map(|(k, t)| (k.clone(), t.clone())).partition(|(_, t)| super::super::calidad::en_japones(t));
            if !ja.is_empty() {
                let mut salida = if resto.is_empty() { BTreeMap::new() } else { traducir(o, d, &resto)? };
                // Sin el modelo japonés (no hay internet), esas líneas quedan sin traducir y lo demás sigue.
                match traducir("ja", d, &ja) {
                    Ok(r) => salida.extend(r),
                    Err(Fallo::Grave(e)) => crate::traduccion::consola(format!("⚠ {} frase(s) en japonés se quedan sin traducir: {e}", ja.len())),
                    Err(e) => return Err(e),
                }
                return Ok(salida);
            }
        }
        let m = motor(o, d)?;
        let partes: Vec<(&String, Vec<Pieza>)> =
            lineas.iter().map(|(k, t)| (k, piezas(t))).collect();
        // Juntar todo lo que hay que traducir (sin lo del glosario) y mandarlo en un solo lote.
        let pendientes: Vec<&str> = partes
            .iter()
            .flat_map(|(_, ps)| ps.iter())
            .filter_map(|p| match p {
                Pieza::Traducir { texto, .. } if glosario(d, texto).is_none() => {
                    Some(texto.as_str())
                }
                _ => None,
            })
            .collect();
        let trozos: Vec<Vec<&str>> = pendientes
            .iter()
            .map(|t| if super::super::calidad::sonido(t, d).is_some() { Vec::new() } else { trocear(t) })
            .collect();
        let mut listos = en_lote(&m, &trozos.concat()).into_iter();
        let union = if matches!(d.split('-').next(), Some("ja" | "zh")) { "" } else { " " };
        let mut hechas = pendientes.iter().zip(&trozos).map(|(t, v)| {
            use super::super::calidad;
            if v.is_empty() {
                return calidad::sonido(t, d).unwrap_or_default();
            }
            let partes: Vec<String> = v.iter().zip(listos.by_ref())
                .map(|(o, r)| calidad::recortar(o, &pulir(&r)))
                .collect();
            partes.join(union)
        })
        .collect::<Vec<_>>()
        .into_iter();
        let mut salida = BTreeMap::new();
        for (k, ps) in partes {
            let mut t = String::new();
            for p in ps {
                match p {
                    Pieza::Fija(f) => t.push_str(&f),
                    Pieza::Traducir {
                        antes,
                        texto,
                        despues,
                    } => {
                        t.push_str(&antes);
                        match glosario(d, &texto) {
                            Some(g) => t.push_str(g),
                            None => t.push_str(&hechas.next().unwrap_or(texto)),
                        }
                        t.push_str(&despues);
                    }
                }
            }
            salida.insert(k.clone(), t);
        }
        Ok(salida)
    }
}

static MARCA: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"⟦\d+⟧").unwrap());
static QUITAR: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r#"<span (?:class="notranslate"|translate="no")>\s*(⟦\d+⟧)\s*</span>"#).unwrap()
});
static BR: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\s?<br\s*/?>\s?").unwrap());

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn html_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Prueba rápida de conexión: traduce una palabra.
pub async fn probar(cfg: &Config, origen: &str, destino: &str) -> Result<String, String> {
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;
    let mut l = BTreeMap::new();
    l.insert("1".to_string(), "Hello, adventurer!".to_string());
    match traducir(&cliente, cfg, origen, destino, &l).await {
        Ok(m) => m
            .get("1")
            .cloned()
            .ok_or("respondió sin la traducción".into()),
        Err(Fallo::Esperar(_)) => Err("límite de peticiones alcanzado; espera un minuto".into()),
        Err(Fallo::Grave(e) | Fallo::Leve(e) | Fallo::Rota(e)) => Err(e),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_respuestas_con_y_sin_envoltura() {
        let a = leer_traducciones(r#"{"translations":{"1":"Hola"}}"#)
            .ok()
            .unwrap();
        assert_eq!(a["1"], "Hola");
        let b = leer_traducciones("```json\n{\"1\":\"Hola\"}\n```")
            .ok()
            .unwrap();
        assert_eq!(b["1"], "Hola");
        assert!(leer_traducciones("no es json").is_err());
        let c = leer_traducciones(r#"{"translations":{"1":"Dijo \"hola\"","2":"Adiós","3":"Se cor"#).ok().unwrap();
        assert_eq!((c.len(), c["1"].as_str()), (2, "Dijo \"hola\""));
    }

    #[test]
    fn ollama_lleva_tope_de_respuesta() {
        let (url, rx) = servidor(vec![(200, json!({"message": {"content": "{\"translations\":{\"1\":\"Hola\"}}"}}).to_string())]);
        let r = correr(&cfg("ollama", &url, None), "en", "es", &lineas(&[("1", "Hello")])).ok().unwrap();
        assert_eq!(r["1"], "Hola");
        assert!(rx.recv().unwrap().contains(r#""num_predict":234"#));
    }

    #[test]
    fn textos_largos_por_frases() {
        let f = "The old man told me that the castle was built long ago. ";
        let largo = f.repeat(12);
        let v = local::trocear(&largo);
        assert!(v.len() > 1 && v.iter().all(|x| x.len() <= 280 && x.ends_with("ago.")));
        assert_eq!(v.join(" "), largo.trim());
        let j = "彼女は城へ行った。".repeat(12);
        assert_eq!(local::trocear(&j).concat(), j);
        assert!(local::trocear(&"あ".repeat(200)).len() == 4);
        assert_eq!(local::trocear("Hi. You."), ["Hi. You."]);
    }

    #[test]
    fn pule_el_traductor_local() {
        assert_eq!(local::pulir("¡<0xC3><0x81>brelo"), "Ábrelo");
        assert_eq!(
            local::pulir("¿Encontraste 5 pociones!"),
            "¡Encontraste 5 pociones!"
        );
        assert_eq!(local::pulir("¡Váyanse"), "Váyanse");
        assert_eq!(local::pulir("¿Guardar?"), "¿Guardar?");
        assert!(matches!(local::piezas("Hola ⟦0⟧mundo\n!").len(), 5));
    }

    // ---------- proveedores nuevos: servidor falso local, sin internet ----------
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::mpsc;

    /// Servidor HTTP mínimo: responde en orden las respuestas dadas y devuelve cada petición recibida.
    fn servidor(respuestas: Vec<(u16, String)>) -> (String, mpsc::Receiver<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for (estado, cuerpo) in respuestas {
                let (mut s, _) = l.accept().unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut pedido, mut largo) = (String::new(), 0usize);
                loop {
                    let mut linea = String::new();
                    r.read_line(&mut linea).unwrap();
                    if let Some(v) = linea.to_lowercase().strip_prefix("content-length:") {
                        largo = v.trim().parse().unwrap();
                    }
                    pedido.push_str(&linea);
                    if linea == "\r\n" {
                        break;
                    }
                }
                let mut b = vec![0; largo];
                r.read_exact(&mut b).unwrap();
                pedido.push_str(&String::from_utf8(b).unwrap());
                tx.send(pedido).unwrap();
                write!(s, "HTTP/1.1 {estado} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{cuerpo}", cuerpo.len()).unwrap();
            }
        });
        (url, rx)
    }

    #[test]
    fn modelos_especiales() {
        assert_eq!(especial("hf.co/tencent/Hy-MT3-7B-GGUF:Q4_K_M"), Some(Especial::HyMt));
        assert_eq!(especial("translategemma:4b"), Some(Especial::TranslateGemma));
        assert_eq!(especial("qwen3.5:4b"), None);
        let h = indicacion(Especial::HyMt, "ja", "es", "こんにちは");
        assert!(h.starts_with("Translate the following text into Spanish") && h.ends_with("\n\nこんにちは"));
        assert!(indicacion(Especial::HyMt, "ja", "es", "⟦0⟧はい").contains("delimiters"));
        assert!(indicacion(Especial::HyMt, "zh", "es", "你好").starts_with("将以下文本翻译为西班牙语"));
        let g = indicacion(Especial::TranslateGemma, "en", "es", "Hi");
        assert!(g.contains("English (en) to Spanish (Latin America) (es)") && g.ends_with(":\n\n\nHi"));
    }

    fn cfg(tipo: &str, url: &str, clave: Option<&str>) -> Config {
        Config { tipo: tipo.into(), url: url.into(), modelo: "m1".into(), clave: clave.map(Into::into), region: None, lote: 10, nube: None }
    }

    fn correr(c: &Config, o: &str, d: &str, l: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, Fallo> {
        let cliente = reqwest::Client::new();
        tauri::async_runtime::block_on(traducir(&cliente, c, o, d, l))
    }

    fn lineas(v: &[(&str, &str)]) -> BTreeMap<String, String> {
        v.iter().map(|(k, t)| (k.to_string(), t.to_string())).collect()
    }

    #[test]
    fn google_protege_marcas_y_saltos() {
        let resp = r#"{"data":{"translations":[{"translatedText":"¡Hola, <span translate=\"no\">⟦0⟧</span>!<br/>A &amp; B"}]}}"#;
        let (url, rx) = servidor(vec![(200, resp.into())]);
        let r = correr(&cfg("google", &url, Some("g1")), "zh", "es", &lineas(&[("1", "你好，⟦0⟧!\nA & B")])).ok().unwrap();
        assert_eq!(r["1"], "¡Hola, ⟦0⟧!\nA & B");
        let p = rx.recv().unwrap();
        assert!(p.starts_with("POST /language/translate/v2 ") && p.contains("x-goog-api-key: g1"));
        let cuerpo: Value = serde_json::from_str(&p[p.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!((cuerpo["source"].as_str(), cuerpo["target"].as_str()), (Some("zh-CN"), Some("es")));
    }

    #[test]
    fn libre_solo_manda_el_texto_entre_codigos() {
        let resp = r#"{"translatedText":["Hola","¿Cómo estás?","Guardar"]}"#;
        let (url, rx) = servidor(vec![(200, resp.into())]);
        let r = correr(&cfg("libre", &url, None), "en", "es", &lineas(&[("1", "Hello ⟦0⟧\nHow are you?"), ("2", "Save")])).ok().unwrap();
        assert_eq!(r["1"], "Hola ⟦0⟧\n¿Cómo estás?");
        assert_eq!(r["2"], "Guardar");
        let p = rx.recv().unwrap();
        let cuerpo: Value = serde_json::from_str(&p[p.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(cuerpo["q"], json!(["Hello", "How are you?", "Save"]));
        assert!(cuerpo.get("api_key").is_none());
    }

    #[test]
    fn chatgpt_sin_temperatura() {
        assert!(sin_temperatura("gpt-5-mini") && sin_temperatura("openai/gpt-5.2") && sin_temperatura("o4-mini"));
        assert!(!sin_temperatura("deepseek-chat") && !sin_temperatura("openai/gpt-oss-20b") && !sin_temperatura("openrouter/free"));
    }

    #[test]
    fn direcciones_por_defecto() {
        assert_eq!(base_compatible(&cfg("mistral", "", None)).unwrap(), "https://api.mistral.ai/v1");
        assert_eq!(base_compatible(&cfg("cerebras", "", None)).unwrap(), "https://api.cerebras.ai/v1");
        assert_eq!(base_compatible(&cfg("openrouter", "", None)).unwrap(), "https://openrouter.ai/api/v1");
        assert_eq!(base_compatible(&cfg("mistral", "https://otro/v1/", None)).unwrap(), "https://otro/v1");
        assert!(base_compatible(&cfg("openai", "", None)).is_none());
        assert_eq!(base_deepl(&cfg("deepl", "", None), "abc:fx"), "https://api-free.deepl.com");
        assert_eq!(base_deepl(&cfg("deepl", "", None), "abc"), "https://api.deepl.com");
        assert_eq!(idioma_deepl("es", true), "ES");
        assert_eq!(idioma_deepl("en", true), "EN-US");
        assert_eq!(idioma_deepl("en", false), "EN");
        assert_eq!(idioma_deepl("zh-Hans", false), "ZH");
        assert_eq!(idioma_deepl("zh-Hans", true), "ZH-HANS");
        assert_eq!(idioma_deepl("ja", false), "JA");
        assert_eq!(cfg("deepl", "", None).nombre(), "deepl");
        assert_eq!(cfg("mistral", "", None).nombre(), "mistral:m1");
    }

    #[test]
    fn compatibles_openai_mandan_la_clave_y_leen_la_respuesta() {
        for tipo in ["mistral", "cerebras", "openrouter"] {
            let resp = r#"{"choices":[{"message":{"content":"{\"translations\":{\"1\":\"Hola ⟦0⟧\"}}"}}]}"#;
            let (url, rx) = servidor(vec![(200, resp.into())]);
            let c = cfg(tipo, &url, Some("clave-prueba"));
            let r = correr(&c, "en", "es", &lineas(&[("1", "Hello ⟦0⟧")])).ok().unwrap();
            assert_eq!(r["1"], "Hola ⟦0⟧");
            let p = rx.recv().unwrap();
            assert!(p.starts_with("POST /chat/completions "), "{tipo}: {p}");
            assert!(p.contains("authorization: Bearer clave-prueba"), "{tipo}");
            assert!(p.contains(r#""model":"m1""#));
            assert!(p.contains(r#""response_format":{"type":"json_object"}"#));
            assert_eq!(p.contains("x-title: REX"), tipo == "openrouter");
        }
    }

    #[test]
    fn sin_clave_es_grave_y_no_llama() {
        for tipo in ["mistral", "cerebras", "openrouter", "deepl"] {
            let r = correr(&cfg(tipo, "http://127.0.0.1:9", None), "en", "es", &lineas(&[("1", "Hi")]));
            assert!(matches!(r, Err(Fallo::Grave(_))), "{tipo}");
        }
    }

    #[test]
    fn deepl_protege_marcas_y_saltos() {
        let resp = r#"{"translations":[{"detected_source_language":"JA","text":"¡Hola, <span translate=\"no\">⟦0⟧</span>!<br/>Tienes 5 &amp; 6"},{"text":"Guardar"}]}"#;
        let (url, rx) = servidor(vec![(200, resp.into())]);
        let r = correr(&cfg("deepl", &url, Some("k:fx")), "ja", "es", &lineas(&[("1", "こんにちは、⟦0⟧!\n5 & 6"), ("2", "セーブ")]))
            .ok()
            .unwrap();
        assert_eq!(r["1"], "¡Hola, ⟦0⟧!\nTienes 5 & 6");
        assert_eq!(r["2"], "Guardar");
        let p = rx.recv().unwrap();
        assert!(p.starts_with("POST /v2/translate "));
        assert!(p.contains("authorization: DeepL-Auth-Key k:fx"));
        let cuerpo: Value = serde_json::from_str(&p[p.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(cuerpo["target_lang"], "ES");
        assert_eq!(cuerpo["source_lang"], "JA");
        assert_eq!(cuerpo["tag_handling"], "html");
        assert_eq!(cuerpo["text"][0], "こんにちは、<span translate=\"no\">⟦0⟧</span>!<br/>5 &amp; 6");
    }

    #[test]
    fn deepl_parte_en_grupos_de_50_y_detecta_idioma() {
        let n = 120;
        let grupo = |k: usize| format!(r#"{{"translations":[{}]}}"#, (0..k).map(|_| r#"{"text":"ok"}"#).collect::<Vec<_>>().join(","));
        let (url, rx) = servidor(vec![(200, grupo(50)), (200, grupo(50)), (200, grupo(20))]);
        let l: BTreeMap<String, String> = (0..n).map(|i| (format!("{i:03}"), format!("t{i}"))).collect();
        let r = correr(&cfg("deepl", &url, Some("k")), "auto", "en", &l).ok().unwrap();
        assert_eq!(r.len(), n);
        let pedidos: Vec<String> = rx.iter().take(3).collect();
        assert!(pedidos.iter().all(|p| !p.contains("source_lang") && p.contains(r#""target_lang":"EN-US""#)));
    }

    #[test]
    fn deepl_cuota_y_limite() {
        let (url, _rx) = servidor(vec![(456, "{}".into())]);
        assert!(matches!(correr(&cfg("deepl", &url, Some("k")), "en", "es", &lineas(&[("1", "Hi")])), Err(Fallo::Grave(e)) if e.contains("cuota")));
        let (url, _rx) = servidor(vec![(403, "{}".into())]);
        assert!(matches!(correr(&cfg("deepl", &url, Some("k")), "en", "es", &lineas(&[("1", "Hi")])), Err(Fallo::Grave(_))));
        let (url, _rx) = servidor(vec![(429, "{}".into())]);
        assert!(matches!(correr(&cfg("mistral", &url, Some("k")), "en", "es", &lineas(&[("1", "Hi")])), Err(Fallo::Esperar(_))));
    }
}

/// CAZU (Linux): traductor sin IA de punta a punta y desde varios hilos a la vez
/// (baja el modelo la primera vez). cargo test --release -- --ignored local_varios_hilos
#[cfg(test)]
mod pruebas_local {
    #[cfg(feature = "local")]
    #[test]
    #[ignore]
    fn local_varios_hilos() {
        let hs: Vec<_> = (0..3)
            .map(|i| std::thread::spawn(move || {
                let m: std::collections::BTreeMap<String, String> = [("a".to_string(), format!("Open the door number {i}")), ("b".into(), "Hello, how are you?".into())].into();
                super::local::traducir("en", "es", &m)
            }))
            .collect();
        for h in hs {
            let r = h.join().unwrap();
            let r = match r { Ok(r) => r, Err(e) => panic!("{}", match e { super::Fallo::Grave(s) => s, _ => "otro".into() }) };
            println!("{r:?}");
            assert!(!r.is_empty());
        }
    }
}
