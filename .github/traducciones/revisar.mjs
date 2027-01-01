// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Biblioteca de traducciones compartidas. Cada issue abierto «[Traducción] …» con su archivo adjunto queda
// en la rama `traducciones` (indice.json, estado.json y t/<número>.json.gz); cerrado, se quita.
// Siempre reconcilia todo: GitHub descarta corridas en cola. Nada de un issue se ejecuta.
import { createHash } from "node:crypto";
import { gunzipSync, gzipSync } from "node:zlib";
import { pathToFileURL } from "node:url";

export const MARCA = "[Traducción]";
const RAMA = "traducciones";
const TOPE_GZ = 24 << 20, TOPE_JSON = 200 << 20, TOPE_TEXTO = 20000, MINIMO = 20, MUESTRA = 48, POR_PERSONA = 40;
const LARGOS = { juego: 120, version_juego: 60, motor: 60, herramienta: 120, autor: 60, notas: 500, rex: 20 };
const SOBRAN = ["contacto", "version_parche"]; // se aceptan y se tiran
const IDIOMA = /^[A-Za-z0-9-]{2,12}$/, HUELLA = /^[0-9a-f]{16}$/;
const ENLACE = /^https:\/\/github\.com\/user-attachments\/files\/\d+\/[\w.\-%]+\.json\.gz$/;

/* ---------- sin red ---------- */

/** El archivo adjunto: el último enlace válido del cuerpo del issue, o "". */
export function enlace(cuerpo) {
  return (String(cuerpo ?? "").match(/https?:\/\/[^\s()<>[\]"'`]+/g) || []).filter(u => ENLACE.test(u)).pop() || "";
}

class Malo extends Error {}
const pide = (si, es, en) => { if (!si) throw new Malo(`${es}\n\n_${en}_`); };
const objeto = x => x !== null && typeof x === "object" && !Array.isArray(x);
const entero = x => Number.isSafeInteger(x) && x >= 0;
const soloClaves = (o, claves) => Object.keys(o).every(k => claves.includes(k));

/** Revisa el .json.gz y lo vuelve a armar limpio: nunca se guarda el archivo original. */
export function revisar(buffer) {
  pide(buffer.length <= TOPE_GZ, "El archivo pesa demasiado (máximo 24 MB).", "The file is too big.");
  let a;
  try { a = JSON.parse(gunzipSync(buffer, { maxOutputLength: TOPE_JSON }).toString("utf8")); }
  catch { pide(false, "No pude leer el archivo: está dañado o es demasiado grande al abrirlo. Créalo otra vez con REX.", "The file is damaged or too big."); }
  const danado = si => pide(si, "El archivo no tiene la forma de una traducción de REX. Créalo otra vez con REX.", "This is not a REX translation file.");
  danado(objeto(a) && soloClaves(a, ["formato", "datos", "total", "muestra", "textos"]));
  pide(a.formato === 1, "Es un formato que la biblioteca no conoce.", "Unknown file format.");
  const d = a.datos;
  danado(objeto(d) && soloClaves(d, [...Object.keys(LARGOS), ...SOBRAN, "origen", "destino", "textos", "fecha"]));
  const datos = {};
  for (const [k, n] of Object.entries(LARGOS)) {
    const t = d[k] ?? "";
    // Solo las notas pueden tener varias líneas.
    danado(typeof t === "string" && [...t].length <= n && !/\p{Cc}/u.test(k === "notas" ? t.replaceAll("\n", "") : t));
    datos[k] = t;
  }
  pide(datos.juego.trim() !== "", "Falta el nombre del juego.", "The game name is missing.");
  pide([d.origen, d.destino].every(c => typeof c === "string" && IDIOMA.test(c)), "No dice bien de qué idioma a cuál es.", "The languages are not valid.");
  danado(Array.isArray(a.muestra) && a.muestra.length <= MUESTRA && a.muestra.every(m => typeof m === "string" && HUELLA.test(m)));
  danado(objeto(a.textos));
  const claves = Object.keys(a.textos).sort();
  pide(claves.length >= MINIMO, `Tiene muy pocos textos traducidos (hacen falta ${MINIMO}).`, `It needs at least ${MINIMO} translated texts.`);
  const textos = {};
  for (const k of claves) {
    const t = a.textos[k];
    danado(HUELLA.test(k) && typeof t === "string" && t !== "" && t.length <= TOPE_TEXTO);
    textos[k] = t;
  }
  danado(entero(a.total) && a.total >= claves.length && entero(d.fecha ?? 0));
  Object.assign(datos, { origen: d.origen, destino: d.destino, textos: claves.length, fecha: d.fecha ?? 0 });
  const gz = gzipSync(JSON.stringify({ formato: 1, datos, total: a.total, muestra: a.muestra, textos }), { level: 9 });
  pide(gz.length <= TOPE_GZ, "El archivo pesa demasiado (máximo 24 MB).", "The file is too big.");
  return { gz, datos, total: a.total, muestra: a.muestra, bytes: gz.length, sha: createHash("sha256").update(gz).digest("hex") };
}

const marcado = i => !i.pull_request && String(i.title).normalize("NFC").startsWith(MARCA);

/** Qué hay que hacer. issues = los abiertos; estado = estado.json; publicadas = ids que están en la biblioteca. */
export function reconciliar(issues, estado, publicadas = new Set()) {
  const abiertos = issues.filter(marcado).sort((a, b) => a.number - b.number);
  const ids = new Set(abiertos.map(i => i.number));
  const quitar = [...new Set([...publicadas, ...Object.keys(estado).map(Number)])].filter(id => !ids.has(id));
  const bajar = [];
  for (const issue of abiertos) {
    const url = enlace(issue.body), antes = estado[issue.number];
    // Ya visto: no se baja ni se comenta otra vez. Salvo que falte su archivo o no cupiera por el tope.
    if (antes && antes.enlace === url && antes.error !== "tope" && (antes.error || publicadas.has(issue.number))) continue;
    bajar.push({ issue, enlace: url });
  }
  return { bajar, quitar };
}

const plano = t => String(t).normalize("NFD").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
const juego = e => [e.publicado_por, plano(e.datos.juego) || e.datos.juego, e.datos.origen, e.datos.destino].join("\n").toLowerCase();

/** Misma persona, juego e idiomas: queda la del issue más nuevo. Devuelve los ids viejos. */
export function repetidas(entradas) {
  const nueva = new Map();
  for (const e of entradas) nueva.set(juego(e), Math.max(e.id, nueva.get(juego(e)) ?? 0));
  return entradas.filter(e => nueva.get(juego(e)) !== e.id).map(e => e.id);
}

/** ¿Cabe otra de esta persona? Reemplazar una suya no cuenta como otra. */
export function cabe(entradas, e) {
  return entradas.some(x => x.id === e.id || juego(x) === juego(e)) || entradas.filter(x => x.publicado_por === e.publicado_por).length < POR_PERSONA;
}

const PUBLICADA = "✅ Ya está en la biblioteca de REX. Quien tenga el juego puede bajarla desde Traducir. Para quitarla, cierra este issue.\n\n_It's now in the REX library. Close this issue to remove it._";
const REEMPLAZADA = n => `Publicaste una más nueva de este juego (#${n}), así que cierro esta.\n\n_Replaced by your newer upload (#${n})._`;
const FALLO = (motivo, hay) => `❌ No pude publicarla. ${motivo}\n\nPara arreglarlo, edita el primer mensaje de este issue y adjunta el archivo otra vez.${hay ? " Mientras tanto sigue publicada la anterior." : ""}\n\n_To fix it, edit the first message of this issue and attach the file again._`;
const SIN_ARCHIVO = "No encontré el archivo «traduccion-….json.gz» adjunto.\n\n_No .json.gz attachment found._";
const TOPE = `Ya tienes ${POR_PERSONA} traducciones publicadas. Cierra alguna y esta entrará sola en menos de un día.\n\n_You already have ${POR_PERSONA}. Close one and this one will be added within a day._`;

/* ---------- con red ---------- */
async function principal() {
  const repo = process.env.GITHUB_REPOSITORY, token = process.env.GITHUB_TOKEN;
  async function api(ruta, { metodo = "GET", cuerpo, falta = false, crudo = false } = {}) {
    const r = await fetch(`https://api.github.com/repos/${repo}/${ruta}`, {
      method: metodo, body: cuerpo && JSON.stringify(cuerpo),
      headers: { Authorization: `Bearer ${token}`, Accept: crudo ? "application/vnd.github.raw+json" : "application/vnd.github+json", "User-Agent": "REX-traducciones" },
    });
    if (falta && r.status === 404) return null;
    if (!r.ok) throw new Error(`${metodo} ${ruta}: ${r.status} ${await r.text()}`);
    return crudo ? r.text() : r.json();
  }
  async function bajarAdjunto(url) {
    const r = await fetch(url, { headers: { "User-Agent": "REX-traducciones" } });
    if (r.status === 404) pide(false, "El archivo adjunto ya no existe.", "The attachment is gone.");
    if (!r.ok) throw new Error(`adjunto: ${r.status}`);
    const partes = [];
    let n = 0;
    for await (const t of r.body) {
      n += t.length;
      pide(n <= TOPE_GZ, "El archivo pesa demasiado (máximo 24 MB).", "The file is too big.");
      partes.push(t);
    }
    return Buffer.concat(partes);
  }

  const issues = [];
  for (let pagina = 1; ; pagina++) {
    const l = await api(`issues?state=open&per_page=100&page=${pagina}`);
    issues.push(...l);
    if (l.length < 100) break;
  }

  const ref = await api(`git/ref/heads/${RAMA}`, { falta: true });
  const arbol = ref ? (await api(`git/commits/${ref.object.sha}`)).tree.sha : null;
  const hay = new Map(ref ? (await api(`git/trees/${arbol}?recursive=1`)).tree.map(f => [f.path, f.sha]) : []);
  const leer = async (ruta, vacio) => (hay.has(ruta) ? JSON.parse(await api(`git/blobs/${hay.get(ruta)}`, { crudo: true })) : vacio);
  const indice = await leer("indice.json", { formato: 1, entradas: [] });
  const estado = await leer("estado.json", {});
  const antes = [JSON.stringify(indice), JSON.stringify(estado)];
  let entradas = indice.entradas.filter(e => hay.has(`t/${e.id}.json.gz`));

  const { bajar, quitar } = reconciliar(issues, estado, new Set(entradas.map(e => e.id)));
  const archivos = new Map(), comentarios = [];
  entradas = entradas.filter(e => !quitar.includes(e.id));
  for (const id of quitar) delete estado[id];

  for (const { issue, enlace: url } of bajar) {
    const id = issue.number, visto = estado[id], publicada = entradas.some(e => e.id === id);
    const apuntar = (error, texto) => {
      estado[id] = { enlace: url, actualizado: issue.updated_at, error };
      if (!visto || visto.enlace !== url || visto.error !== error) comentarios.push([id, texto]);
    };
    try {
      if (!url) { apuntar("sin archivo", FALLO(SIN_ARCHIVO, publicada)); continue; }
      const { gz, datos, total, muestra, bytes, sha } = revisar(await bajarAdjunto(url));
      const e = { id, sha, bytes, publicado_por: issue.user.login, datos, total, muestra };
      if (!cabe(entradas, e)) { apuntar("tope", TOPE); continue; }
      archivos.set(id, (await api("git/blobs", { metodo: "POST", cuerpo: { content: gz.toString("base64"), encoding: "base64" } })).sha);
      entradas = [...entradas.filter(x => x.id !== id), e];
      apuntar("", PUBLICADA);
    } catch (e) {
      // Un fallo de red no es culpa de quien publicó: no se apunta y se reintenta en la próxima corrida.
      if (e instanceof Malo) apuntar(e.message, FALLO(e.message, publicada)); else console.error(`#${id}: ${e.message}`);
    }
  }

  const viejas = repetidas(entradas), cerrar = [];
  for (const id of viejas) {
    const e = entradas.find(x => x.id === id);
    const nueva = Math.max(...entradas.filter(x => juego(x) === juego(e)).map(x => x.id));
    cerrar.push([id, REEMPLAZADA(nueva)]);
    delete estado[id];
  }
  entradas = entradas.filter(e => !viejas.includes(e.id)).sort((a, b) => a.id - b.id);

  const nuevo = { formato: 1, entradas };
  const cambios = [];
  const texto = (path, o) => cambios.push({ path, mode: "100644", type: "blob", content: JSON.stringify(o) });
  if (JSON.stringify(nuevo) !== antes[0] || JSON.stringify(estado) !== antes[1]) { texto("indice.json", nuevo); texto("estado.json", estado); }
  const quedan = new Set(entradas.map(e => `t/${e.id}.json.gz`));
  for (const [id, sha] of archivos) if (quedan.has(`t/${id}.json.gz`)) cambios.push({ path: `t/${id}.json.gz`, mode: "100644", type: "blob", sha });
  for (const path of hay.keys()) if (/^t\/\d+\.json\.gz$/.test(path) && !quedan.has(path)) cambios.push({ path, mode: "100644", type: "blob", sha: null });

  // Sin nada publicado ni apuntado no se crea la rama.
  if (cambios.length && (ref || entradas.length || Object.keys(estado).length)) {
    const tree = (await api("git/trees", { metodo: "POST", cuerpo: { ...(arbol && { base_tree: arbol }), tree: cambios } })).sha;
    const commit = (await api("git/commits", { metodo: "POST", cuerpo: { message: "Actualizar la biblioteca de traducciones", tree, parents: ref ? [ref.object.sha] : [] } })).sha;
    if (ref) await api(`git/refs/heads/${RAMA}`, { metodo: "PATCH", cuerpo: { sha: commit } });
    else await api("git/refs", { metodo: "POST", cuerpo: { ref: `refs/heads/${RAMA}`, sha: commit } });
  }

  // Los avisos van después de guardar: si guardar falla, la próxima corrida lo repite todo.
  for (const [id, body] of [...comentarios.filter(c => !viejas.includes(c[0])), ...cerrar]) {
    try { await api(`issues/${id}/comments`, { metodo: "POST", cuerpo: { body } }); }
    catch (e) { console.error(e.message); }
  }
  for (const [id] of cerrar) {
    try { await api(`issues/${id}`, { metodo: "PATCH", cuerpo: { state: "closed", state_reason: "not_planned" } }); }
    catch (e) { console.error(e.message); }
  }
  console.log(`${entradas.length} publicadas, ${bajar.length} revisadas, ${quitar.length} quitadas, ${cerrar.length} reemplazadas.`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await principal();
export { principal };
