// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Publica en GitHub Discussions, con el bot «anónimo», lo que escribe en docs/opinar.html quien no
// tiene cuenta de GitHub. La llave del bot vive solo aquí, como secreto de Cloudflare.
import { armarComentario, leerMensaje, Fallo, TIPOS } from "./mensaje.js";

const TITULOS = { falla: "Errores de REX", idea: "Ideas para REX", consejo: "Consejos sobre REX", opinion: "Opiniones de REX" };
const CUERPOS = {
  falla: "Aquí se juntan los errores de REX. Cuenta qué pasó, qué estabas haciendo, el juego, tu versión de REX y tu sistema.",
  idea: "Aquí se juntan las ideas para mejorar REX.",
  consejo: "Aquí se juntan los consejos sobre REX.",
  opinion: "Aquí se juntan las opiniones sobre REX.",
};
const HORA = 3600e3, DIA = 24 * HORA, TOPE_CUERPO = 120000;
const enc = new TextEncoder();

/* ---------- entrar a GitHub como la app ---------- */
const b64url = b => btoa(String.fromCharCode(...(typeof b === "string" ? enc.encode(b) : new Uint8Array(b)))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const der = (tipo, ...partes) => {
  const cuerpo = partes.flat(), n = cuerpo.length;
  return [tipo, ...(n < 128 ? [n] : n < 256 ? [0x81, n] : [0x82, n >> 8, n & 255]), ...cuerpo];
};
// GitHub entrega la llave en PKCS#1 y WebCrypto solo lee PKCS#8: se le pone el envoltorio.
export function llavePkcs8(pem) {
  const limpio = String(pem || "").replace(/\\n/g, "\n"), propia = /BEGIN RSA PRIVATE KEY/.test(limpio);
  const crudo = Uint8Array.from(atob(limpio.replace(/-----[^-]+-----/g, "").replace(/\s+/g, "")), c => c.charCodeAt(0));
  if (!propia) return crudo;
  const rsa = der(0x30, [0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01], [0x05, 0x00]);
  return new Uint8Array(der(0x30, [0x02, 0x01, 0x00], rsa, der(0x04, [...crudo])));
}
async function github(ruta, permiso, cuerpo) {
  const r = await fetch("https://api.github.com" + ruta, {
    method: cuerpo === undefined ? "GET" : "POST", body: cuerpo === undefined ? undefined : JSON.stringify(cuerpo), signal: AbortSignal.timeout(10000),
    headers: { Authorization: "Bearer " + permiso, Accept: "application/vnd.github+json", "User-Agent": "rex-opiniones", "X-GitHub-Api-Version": "2022-11-28", "Content-Type": "application/json" },
  });
  const j = await r.json().catch(() => null);
  if (!r.ok) throw new Error(`GitHub ${r.status} en ${ruta}: ${j?.message}`);
  return j;
}
let pase = null; // { token, hasta }: dura 1 hora y se guarda solo en memoria
async function permiso(env) {
  if (pase && pase.hasta - Date.now() > 5 * 60e3) return pase.token;
  if (!env.BOT_APP_ID || !env.BOT_LLAVE) throw new Error("Faltan BOT_APP_ID o BOT_LLAVE.");
  const k = await crypto.subtle.importKey("pkcs8", llavePkcs8(env.BOT_LLAVE), { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" }, false, ["sign"]);
  const s = Math.floor(Date.now() / 1000);
  const t = b64url(JSON.stringify({ alg: "RS256", typ: "JWT" })) + "." + b64url(JSON.stringify({ iat: s - 60, exp: s + 540, iss: String(env.BOT_APP_ID).trim() }));
  const jwt = t + "." + b64url(await crypto.subtle.sign("RSASSA-PKCS1-v1_5", k, enc.encode(t)));
  const { id } = await github(`/repos/${env.REPO}/installation`, jwt);
  const [, nombre] = env.REPO.split("/");
  const r = await github(`/app/installations/${id}/access_tokens`, jwt, { repositories: [nombre], permissions: { discussions: "write" } });
  pase = { token: r.token, hasta: Date.parse(r.expires_at) };
  return pase.token;
}
async function graphql(env, query, variables) {
  const r = await github("/graphql", await permiso(env), { query, variables });
  if (r.errors?.length) throw new Error("GraphQL: " + r.errors.map(e => e.message).join(" | "));
  return r.data;
}

/* ---------- las 4 conversaciones ---------- */
let temas = null; // { falla: { id, number }, … }
async function buscarTemas(env) {
  const [owner, name] = env.REPO.split("/");
  const { repository: rep } = await graphql(env, "query($owner:String!,$name:String!){repository(owner:$owner,name:$name){id discussionCategories(first:25){nodes{id slug}}}}", { owner, name });
  const cat = rep.discussionCategories.nodes.find(c => c.slug === "announcements");
  if (!cat) throw new Error("El repo no tiene Discussions activado o le falta la categoría Announcements.");
  // En Announcements solo abren conversaciones el dueño y las apps: nadie puede colar una con el mismo título.
  const d = await graphql(env, "query($owner:String!,$name:String!,$cat:ID!){repository(owner:$owner,name:$name){discussions(first:100,categoryId:$cat,orderBy:{field:CREATED_AT,direction:ASC}){nodes{id number title}}}}", { owner, name, cat: cat.id });
  const t = {};
  for (const tipo of TIPOS) {
    t[tipo] = d.repository.discussions.nodes.find(x => x.title === TITULOS[tipo]) ||
      (await graphql(env, "mutation($i:CreateDiscussionInput!){createDiscussion(input:$i){discussion{id number title}}}", { i: { repositoryId: rep.id, categoryId: cat.id, title: TITULOS[tipo], body: CUERPOS[tipo] } })).createDiscussion.discussion;
  }
  return t;
}
const lasTemas = env => (temas ??= buscarTemas(env).catch(e => { temas = null; throw e; }));

/* ---------- frenos contra abuso ---------- */
let tabla = null;
const prepararTabla = db => (tabla ??= db.batch([
  db.prepare("CREATE TABLE IF NOT EXISTS intentos (quien TEXT NOT NULL, cuando INTEGER NOT NULL)"),
  db.prepare("CREATE INDEX IF NOT EXISTS por_cuando ON intentos (cuando, quien)"),
]).catch(e => { tabla = null; throw e; }));
// No se guarda la IP: solo una huella con sal que cambia cada día y se borra pasado un día.
async function quienEs(req, env) {
  const k = await crypto.subtle.importKey("raw", enc.encode(env.TURNSTILE_SECRETO), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  return b64url(await crypto.subtle.sign("HMAC", k, enc.encode(`${Math.floor(Date.now() / DIA)}:${req.headers.get("CF-Connecting-IP") || "?"}`)));
}
// Se aparta el turno en una sola orden, antes de publicar: dos envíos a la vez no se saltan el tope.
async function apartarTurno(db, quien) {
  const a = Date.now();
  await db.prepare("DELETE FROM intentos WHERE cuando<?").bind(a - DIA).run();
  const r = await db.prepare(`INSERT INTO intentos (quien,cuando) SELECT ?1,?2
    WHERE (SELECT COUNT(*) FROM intentos WHERE quien=?1 AND cuando>?3)<5
      AND (SELECT COUNT(*) FROM intentos WHERE quien=?1)<12
      AND (SELECT COUNT(*) FROM intentos)<300`).bind(quien, a, a - HORA).run();
  if (!r.meta.changes) throw new Fallo(429, "Van muchos mensajes seguidos. Prueba más tarde.");
}
async function captchaBueno(req, env, ficha) {
  if (typeof ficha !== "string" || !ficha || ficha.length > 4000) return false;
  const r = await fetch("https://challenges.cloudflare.com/turnstile/v0/siteverify", {
    method: "POST", headers: { "Content-Type": "application/json" }, signal: AbortSignal.timeout(8000),
    body: JSON.stringify({ secret: env.TURNSTILE_SECRETO, response: ficha, remoteip: req.headers.get("CF-Connecting-IP") || undefined }),
  }).then(r => r.json());
  return r.success === true && r.hostname === new URL(env.ORIGEN).hostname;
}

async function leerJson(req) {
  if (+req.headers.get("Content-Length") > TOPE_CUERPO) throw new Fallo(413, "El mensaje es demasiado largo.");
  const crudo = await req.arrayBuffer();
  if (crudo.byteLength > TOPE_CUERPO) throw new Fallo(413, "El mensaje es demasiado largo.");
  try { return JSON.parse(new TextDecoder().decode(crudo)); } catch { throw new Fallo(400, "No entendí el mensaje."); }
}

const RUTAS = {
  "GET /temas": async (req, env) => Object.fromEntries(Object.entries(await lasTemas(env)).map(([k, v]) => [k, v.number])),
  "POST /comentar": async (req, env) => {
    if (env.PAUSADO === "1") throw new Fallo(503, "Los comentarios anónimos están en pausa. Prueba otro día o usa tu cuenta de GitHub.");
    if (!env.TURNSTILE_SECRETO) throw new Error("Falta TURNSTILE_SECRETO.");
    const c = await leerJson(req), m = leerMensaje(c);
    if (!await captchaBueno(req, env, c.captcha)) throw new Fallo(400, "El captcha no pasó. Resuélvelo otra vez.");
    await prepararTabla(env.DB);
    await apartarTurno(env.DB, await quienEs(req, env));
    const tema = (await lasTemas(env))[m.tipo];
    const r = await graphql(env, "mutation($i:AddDiscussionCommentInput!){addDiscussionComment(input:$i){comment{url}}}", { i: { discussionId: tema.id, body: armarComentario(m) } })
      .catch(e => { temas = null; throw e; }); // por si alguien borró la conversación: la próxima vez se busca de nuevo
    return { enlace: r.addDiscussionComment.comment.url };
  },
};

export default {
  async fetch(req, env) {
    const cab = { "Access-Control-Allow-Origin": env.ORIGEN, "Content-Type": "application/json; charset=utf-8", "X-Content-Type-Options": "nosniff", "Cache-Control": "no-store" };
    if (req.method === "OPTIONS") return new Response(null, { status: 204, headers: { ...cab, "Access-Control-Allow-Methods": "GET, POST", "Access-Control-Allow-Headers": "Content-Type", "Access-Control-Max-Age": "86400" } });
    const clave = `${req.method} ${new URL(req.url).pathname}`;
    try {
      if (!Object.hasOwn(RUTAS, clave)) throw new Fallo(404, "Aquí no hay nada.");
      return new Response(JSON.stringify(await RUTAS[clave](req, env)), { headers: cab });
    } catch (e) {
      if (!(e instanceof Fallo)) console.error(e?.message || e); // queda en el registro de Cloudflare, no sale a la calle
      const f = e instanceof Fallo ? e : new Fallo(500, "No se pudo publicar ahora. Prueba más tarde.");
      return new Response(JSON.stringify({ error: f.message }), { status: f.codigo, headers: cab });
    }
  },
};
