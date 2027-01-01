// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Revisa el mensaje y lo vuelve texto sin efectos para GitHub: sin menciones, HTML, imágenes ni enlaces.
export class Fallo extends Error { constructor(codigo, texto) { super(texto); this.codigo = codigo; } }
export const TIPOS = ["falla", "idea", "consejo", "opinion"];
const SISTEMAS = { windows: "Windows", linux: "Linux", mac: "Mac", android: "Android", ios: "iPhone" };
const NADA = "\u200b"; // espacio de ancho cero

function campo(c, nombre, tope, renglones = false) {
  const v = c[nombre]; if (v == null) return "";
  if (typeof v !== "string") throw new Fallo(400, `«${nombre}» no es válido.`);
  if (v.length > tope * 2) throw new Fallo(400, `«${nombre}» es demasiado largo (máximo ${tope} letras).`);
  // Fuera caracteres de control, los invisibles y los que voltean el texto.
  let t = v.replace(/\r\n?/g, "\n").replace(/[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u200b\u2060\ufeff\u202a-\u202e\u2066-\u2069]/g, "");
  t = renglones ? t.replace(/\n{3,}/g, "\n\n") : t.replace(/\s+/g, " ");
  t = t.trim();
  if (t.length > tope) throw new Fallo(400, `«${nombre}» es demasiado largo (máximo ${tope} letras).`);
  return ocultar(t);
}
// Todo es público: se tapan correos, claves y el nombre de usuario de las rutas, por si se colaron.
function ocultar(t) {
  return t.replace(/[\w.+-]{1,64}@[\w-]{1,63}(?:\.[\w-]{1,63})+/g, "(correo oculto)")
    .replace(/([a-z]:[\\/]{1,2}users[\\/]{1,2})[^\\/\n"'<>]{1,64}/gi, "$1(usuario)")
    .replace(/(\/(?:home|Users)\/)[^/\s"'<>]{1,64}/g, "$1(usuario)")
    .replace(/\b(?:sk-|ghp_|gho_|github_pat_|AIza)[\w-]{12,}/g, "(clave oculta)");
}
export function leerMensaje(c) {
  if (!c || typeof c !== "object" || Array.isArray(c) || c.botcheck) throw new Fallo(400, "No entendí el mensaje.");
  if (!TIPOS.includes(c.tipo)) throw new Fallo(400, "Elige qué quieres contar.");
  const falla = c.tipo === "falla", texto = campo(c, "texto", 5000, true);
  if (texto.length < 10) throw new Fallo(400, "Escribe un poco más (mínimo 10 letras).");
  return {
    tipo: c.tipo, texto, apodo: campo(c, "apodo", 40), version: /^\d{1,3}(\.\d{1,3}){1,2}$/.test(c.version) ? c.version : "",
    so: Object.hasOwn(SISTEMAS, String(c.so)) ? SISTEMAS[c.so] : "", juego: falla ? campo(c, "juego", 100) : "", informe: falla ? campo(c, "informe", 20000, true) : "",
    estrellas: c.tipo === "opinion" && Number.isInteger(c.estrellas) && c.estrellas >= 1 && c.estrellas <= 5 ? c.estrellas : 0,
  };
}
// Cada signo de Markdown lleva su barra, así se ve tal cual. GitHub busca @nombre, #12 y las direcciones
// DESPUÉS de quitar las barras: esos se cortan con un espacio de ancho cero.
export function plano(t) {
  return t.replace(/[!-/:-@[-`{-~]/g, s => "\\" + s)
    .replace(/\\([@#])/g, `\\$1${NADA}`).replace(/\\:\\\/\\\//g, `\\:${NADA}\\/${NADA}\\/`).replace(/\b(www)\\\./gi, `$1${NADA}\\.`).replace(/\b(GH)\\-(?=\d)/gi, `$1${NADA}\\-`)
    .split("\n").map(l => l.replace(/^[ \t]+/, "")).join("\n");
}
// La cerca siempre es más larga que cualquier fila de comillas de adentro: el informe no puede salirse.
function cerca(t) { const n = Math.max(2, ...(t.match(/`+/g) || []).map(x => x.length)) + 1, c = "`".repeat(n); return `${c}text\n${t}\n${c}`; }
export function armarComentario(m) {
  const datos = [m.version && "REX " + m.version, m.so, m.juego && "Juego: " + plano(m.juego), m.estrellas && "★".repeat(m.estrellas) + "☆".repeat(5 - m.estrellas)].filter(Boolean);
  return `**Anónimo**${m.apodo ? ` (se firma «${plano(m.apodo)}»)` : ""}${datos.length ? " · " + datos.join(" · ") : ""}\n\n${plano(m.texto)}` +
    (m.informe ? `\n\n<details><summary>Informe de REX</summary>\n\n${cerca(m.informe)}\n\n</details>` : "") +
    "\n\n<sub>Enviado sin cuenta desde la página de REX.</sub>";
}
