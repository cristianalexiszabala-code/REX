/* REX · Cuéntanos qué tal. Comentarios públicos de GitHub Discussions (giscus) y, para quien no
 * tiene cuenta, un formulario que publica como «Anónimo» a través del servidor de opiniones. Firmado: CAZU */
"use strict";
// Dirección del servidor (sin / al final) y clave pública de Turnstile. Vacías: se avisa y no se envía.
const API = "", CAPTCHA = "";

(() => {
const REPO = "cristianalexiszabala-code/REX", CONVERSACIONES = `https://github.com/${REPO}/discussions/`;
const TIPOS = ["falla", "idea", "consejo", "opinion"], SISTEMAS = ["windows", "linux", "mac", "android", "ios"];
const T = {
es: { titulo: "Cuéntanos qué tal REX", falla: "🐞 Errores", idea: "💡 Ideas", consejo: "🧭 Consejos", opinion: "💬 Opiniones",
  f_falla: "Cuenta qué pasó, qué estabas haciendo, con qué juego, y tu versión de REX y sistema.", f_idea: "¿Qué te gustaría que REX hiciera? ¿Para qué te serviría?",
  f_consejo: "Comparte un truco o un consejo para quien usa REX.", f_opinion: "¿Qué te parece REX? Lo bueno y lo malo.",
  publico: "Todo lo que escribas aquí es público. No pongas correos, claves ni datos personales.",
  leer: "Para leer no necesitas nada. Puedes comentar como anónimo aquí, o entrar con una cuenta gratis de GitHub.", crear: "Crear cuenta",
  anonimo: "Comentar como anónimo", conCuenta: "Tengo cuenta de GitHub", copiarInforme: "📋 Copiar mi informe", copiado: "Copiado.", noCopio: "No pude copiar: selecciona el texto y cópialo tú.",
  mensaje: "Tu mensaje", juego: "Juego (opcional)", informe: "Informe de REX (opcional)", informeAviso: "También será público: revísalo.",
  estrellas: "Estrellas (opcional)", apodo: "Apodo (opcional)", version: "Versión de REX", so: "Sistema",
  antes: "Tu mensaje sale enseguida, público para todos, con el nombre “Anónimo”. No pongas correos, claves ni datos personales. Después no podrás editarlo ni borrarlo tú.",
  publicar: "Publicar", enviando: "Publicando…", reintentar: "Reintentar", copiar: "📋 Copiar", gracias: "¡Gracias! Ya está publicado", verlo: "Verlo", otro: "Comentar otra vez",
  sinComentarios: "Los comentarios no cargan ahora.", verGithub: "Verlos en GitHub", pie: "REX · por CAZU",
  e_corto: "Escribe al menos 10 letras.", e_captcha: "Resuelve el captcha antes de publicar.", e_expiro: "El captcha caducó. Resuélvelo otra vez.",
  e_nocaptcha: "No cargó el captcha. Revisa tu conexión o tu bloqueador y vuelve a abrir la página.", e_apagado: "Todavía no se pueden mandar comentarios sin cuenta. Puedes copiar tu mensaje.",
  e_red: "No hubo respuesta. Revisa tu conexión y los comentarios de abajo antes de reintentar.", e_400: "El servidor no aceptó el mensaje. Revísalo.", e_413: "El mensaje es demasiado largo.",
  e_429: "Van muchos mensajes seguidos. Espera un rato.", e_500: "El servidor falló. Prueba más tarde.", e_raro: "El servidor respondió algo raro. Mira los comentarios de abajo antes de reintentar." },
en: { titulo: "Tell us how REX is going", falla: "🐞 Bugs", idea: "💡 Ideas", consejo: "🧭 Tips", opinion: "💬 Opinions",
  f_falla: "Tell what happened, what you were doing, which game, and your REX version and system.", f_idea: "What would you like REX to do? How would it help you?",
  f_consejo: "Share a trick or a tip for other REX users.", f_opinion: "What do you think of REX? The good and the bad.",
  publico: "Everything you write here is public. Don't include emails, passwords or personal data.",
  leer: "Reading needs nothing. You can comment anonymously here, or sign in with a free GitHub account.", crear: "Create account",
  anonimo: "Comment anonymously", conCuenta: "I have a GitHub account", copiarInforme: "📋 Copy my report", copiado: "Copied.", noCopio: "Couldn't copy: select the text and copy it yourself.",
  mensaje: "Your message", juego: "Game (optional)", informe: "REX report (optional)", informeAviso: "It will be public too: check it.",
  estrellas: "Stars (optional)", apodo: "Nickname (optional)", version: "REX version", so: "System",
  antes: "Your message appears right away, public to everyone, under the name “Anónimo” (Anonymous). Don't include emails, passwords or personal data. You won't be able to edit or delete it later.",
  publicar: "Publish", enviando: "Publishing…", reintentar: "Try again", copiar: "📋 Copy", gracias: "Thanks! It's published", verlo: "See it", otro: "Comment again",
  sinComentarios: "Comments aren't loading right now.", verGithub: "See them on GitHub", pie: "REX · by CAZU",
  e_corto: "Write at least 10 characters.", e_captcha: "Solve the captcha before publishing.", e_expiro: "The captcha expired. Solve it again.",
  e_nocaptcha: "The captcha didn't load. Check your connection or blocker and reopen the page.", e_apagado: "Comments without an account aren't open yet. You can copy your message.",
  e_red: "No answer. Check your connection and the comments below before trying again.", e_400: "The server didn't accept the message. Check it.", e_413: "The message is too long.",
  e_429: "Too many messages in a row. Wait a while.", e_500: "The server failed. Try later.", e_raro: "The server answered something odd. Check the comments below before trying again." },
pt: { titulo: "Conte o que achou do REX", falla: "🐞 Erros", idea: "💡 Ideias", consejo: "🧭 Dicas", opinion: "💬 Opiniões",
  f_falla: "Conte o que aconteceu, o que estava fazendo, com qual jogo, e sua versão do REX e sistema.", f_idea: "O que você gostaria que o REX fizesse? Para que serviria?",
  f_consejo: "Compartilhe um truque ou uma dica para quem usa o REX.", f_opinion: "O que você acha do REX? O bom e o ruim.",
  publico: "Tudo o que você escrever aqui é público. Não coloque e-mails, senhas nem dados pessoais.",
  leer: "Para ler não precisa de nada. Você pode comentar como anônimo aqui, ou entrar com uma conta grátis do GitHub.", crear: "Criar conta",
  anonimo: "Comentar como anônimo", conCuenta: "Tenho conta do GitHub", copiarInforme: "📋 Copiar meu relatório", copiado: "Copiado.", noCopio: "Não consegui copiar: selecione o texto e copie você.",
  mensaje: "Sua mensagem", juego: "Jogo (opcional)", informe: "Relatório do REX (opcional)", informeAviso: "Também será público: revise.",
  estrellas: "Estrelas (opcional)", apodo: "Apelido (opcional)", version: "Versão do REX", so: "Sistema",
  antes: "Sua mensagem aparece na hora, pública para todos, com o nome “Anónimo”. Não coloque e-mails, senhas nem dados pessoais. Depois você não poderá editar nem apagar.",
  publicar: "Publicar", enviando: "Publicando…", reintentar: "Tentar de novo", copiar: "📋 Copiar", gracias: "Obrigado! Já está publicado", verlo: "Ver", otro: "Comentar de novo",
  sinComentarios: "Os comentários não estão carregando agora.", verGithub: "Ver no GitHub", pie: "REX · por CAZU",
  e_corto: "Escreva pelo menos 10 letras.", e_captcha: "Resolva o captcha antes de publicar.", e_expiro: "O captcha expirou. Resolva de novo.",
  e_nocaptcha: "O captcha não carregou. Confira a conexão ou o bloqueador e abra a página de novo.", e_apagado: "Ainda não dá para comentar sem conta. Você pode copiar sua mensagem.",
  e_red: "Sem resposta. Confira a conexão e os comentários abaixo antes de tentar de novo.", e_400: "O servidor não aceitou a mensagem. Revise.", e_413: "A mensagem é longa demais.",
  e_429: "Muitas mensagens seguidas. Espere um pouco.", e_500: "O servidor falhou. Tente mais tarde.", e_raro: "O servidor respondeu algo estranho. Veja os comentários abaixo antes de tentar de novo." },
};

const $ = s => document.querySelector(s);
const leer = (k, d) => { try { return JSON.parse(sessionStorage.getItem(k)) ?? d; } catch { return d; } };
const guardar = (k, v) => { try { sessionStorage.setItem(k, JSON.stringify(v)); } catch {} };
const local = k => { try { return localStorage.getItem(k); } catch { return null; } };

let L = local("rex.web.idioma") || (navigator.language || "es").slice(0, 2);
if (!T[L]) L = "en";
const t = k => T[L][k];
const quieto = local("rex.web.quieto") === "1";
document.documentElement.classList.toggle("quieto", quieto);
const fondo = window.RexFondos?.montar(document.body, "agujero", { calidad: "auto", fpsMax: 30, ajustes: { vineta: .3 } });
if (quieto && fondo) setTimeout(() => fondo.pausar(), 600);

/* ---------- lo que se está escribiendo ---------- */
const b = Object.assign({ apodo: "", version: "", so: "", abierto: false }, leer("rex.opinar", {}));
b.t = Object.assign({}, b.t);
for (const k of TIPOS) b.t[k] = Object.assign({ texto: "", juego: "", informe: "", estrellas: 0 }, b.t[k]);
const anotar = () => guardar("rex.opinar", b);

/* ---------- lo que llega en la dirección (lo arma REX) ---------- */
const url = new URL(location.href);
let tipo = TIPOS.includes(url.searchParams.get("tipo")) ? url.searchParams.get("tipo") : "falla";
const v = url.searchParams.get("v") || "", so = url.searchParams.get("so") || "";
if (/^\d{1,3}(\.\d{1,3}){1,3}$/.test(v)) b.version = v;
if (SISTEMAS.includes(so)) b.so = so;
if (url.hash.startsWith("#informe=")) {
  const crudo = url.hash.slice(9);
  let informe = crudo;
  try { informe = decodeURIComponent(crudo); } catch {}
  if (informe.trim()) { tipo = "falla"; b.t.falla.informe = informe.slice(0, 20000); b.abierto = true; }
}
// El # se borra; lo demás (también ?giscus= al volver de GitHub, que lo lee giscus) se queda.
function ponerDireccion() { url.hash = ""; const u = new URL(location.href); u.hash = ""; u.searchParams.set("tipo", tipo); history.replaceState(null, "", u); }
ponerDireccion();
anotar();

/* ---------- pintar ---------- */
function pinta() {
  document.documentElement.lang = L; $(".idi").value = L; document.title = "REX · " + t("titulo");
  document.querySelectorAll("[data-t]").forEach(e => (e.textContent = t(e.dataset.t)));
  document.querySelectorAll("[role=tab]").forEach(e => {
    const si = e.dataset.tipo === tipo;
    e.textContent = t(e.dataset.tipo); e.setAttribute("aria-selected", si); e.tabIndex = si ? 0 : -1;
  });
  $("#panel").setAttribute("aria-labelledby", "tab-" + tipo);
  $("#frase").textContent = t("f_" + tipo);
  $("#sinComentarios span").textContent = t("sinComentarios");
  const d = b.t[tipo];
  $("#texto").value = d.texto; $("#juego").value = d.juego; $("#informe").value = d.informe;
  document.querySelectorAll("[name=estrellas]").forEach(e => (e.checked = +e.value === d.estrellas));
  $("#apodo").value = b.apodo; $("#version").value = b.version; $("#so").value = b.so;
  $("#soloFalla").hidden = tipo !== "falla"; $("#soloOpinion").hidden = tipo !== "opinion";
  $("#plegado").open = !!d.informe;
  $("#copiarInforme").hidden = !(tipo === "falla" && b.t.falla.informe);
  $("#copiado").textContent = "";
  contar(); botones();
}
const contar = () => ($("#cont").textContent = `${$("#texto").value.length} / 5000`);
function botones() {
  $("#publicar").textContent = t(enviando ? "enviando" : fallo ? "reintentar" : "publicar");
  $("#publicar").disabled = enviando;
  $("#copiar").hidden = !(fallo || !API || !CAPTCHA);
  document.querySelectorAll("[role=tab], .idi, #otro").forEach(e => (e.disabled = enviando));
}
function abrirForm(si) {
  b.abierto = si; anotar();
  $("#form").hidden = !si; $("#anonimo").setAttribute("aria-expanded", si);
  if (si) captcha();
}

let fallo = false, enviando = false;
function error(clave, textoServidor) {
  $("#error").textContent = clave ? (L === "es" && textoServidor) || t(clave) : "";
}

/* ---------- captcha (Turnstile): se carga al abrir el formulario ---------- */
let widget = null, ficha = "", pidiendo = false;
function captcha() {
  if (!API || !CAPTCHA) return error("e_apagado");
  if (window.turnstile) {
    if (widget === null) widget = turnstile.render("#captcha", {
      sitekey: CAPTCHA, theme: "dark", size: "flexible", language: L === "pt" ? "pt-br" : L,
      callback: x => { ficha = x; error(""); },
      "expired-callback": () => { ficha = ""; error("e_expiro"); },
      "error-callback": () => { ficha = ""; error("e_nocaptcha"); },
    });
    return;
  }
  if (pidiendo) return;
  pidiendo = true;
  const s = document.createElement("script");
  s.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
  s.onload = () => { pidiendo = false; captcha(); };
  s.onerror = () => { pidiendo = false; s.remove(); fallo = true; error("e_nocaptcha"); botones(); };
  document.head.append(s);
}
function otraFicha() { ficha = ""; if (widget !== null) turnstile.reset(widget); }

/* ---------- comentarios (giscus) ---------- */
let temas = leer("rex.opinar.temas", null), marco = 0;
const temasBien = x => !!x && TIPOS.every(k => Number.isInteger(x[k]) && x[k] > 0);
function sinComentarios(si) { $("#sinComentarios").hidden = !si; }
function giscus() {
  clearTimeout(marco); sinComentarios(false);
  const caja = $("#caja"); caja.textContent = "";
  if (temas === null) return;
  if (!temasBien(temas)) return sinComentarios(true);
  const div = document.createElement("div"); div.className = "giscus";
  const s = document.createElement("script");
  s.src = "https://giscus.app/client.js"; s.async = false; s.crossOrigin = "anonymous";
  Object.entries({ repo: REPO, "repo-id": "R_kgDOWVEWeg", mapping: "number", term: temas[tipo], "reactions-enabled": "1",
    "input-position": "top", theme: "transparent_dark", lang: L }).forEach(([k, x]) => s.setAttribute("data-" + k, x));
  s.onerror = () => sinComentarios(true);
  caja.append(div, s);
  marco = setTimeout(() => sinComentarios(true), 12000);
}
addEventListener("message", e => {
  const f = $("#caja iframe");
  if (e.origin === "https://giscus.app" && f && e.source === f.contentWindow && e.data?.giscus) { clearTimeout(marco); sinComentarios(false); }
});
async function pedirTemas() {
  if (!API) { temas = false; return giscus(); }
  if (temasBien(temas)) return giscus();
  try {
    const r = await fetch(API + "/temas", { signal: AbortSignal.timeout(12000) });
    const x = r.ok ? await r.json() : null;
    temas = temasBien(x) ? x : false;
  } catch { temas = false; }
  if (temas) guardar("rex.opinar.temas", temas);
  giscus();
}

/* ---------- copiar y publicar ---------- */
async function copiar(texto, aviso) {
  try { await navigator.clipboard.writeText(texto); aviso.textContent = t("copiado"); }
  catch { aviso.textContent = t("noCopio"); $("#plegado").open = true; abrirForm(true); }
}
const todo = () => { const d = b.t[tipo]; return [d.texto, tipo === "falla" && d.juego, tipo === "falla" && d.informe].filter(Boolean).join("\n\n"); };

async function publicar() {
  if (enviando) return;
  const d = b.t[tipo], texto = d.texto.trim();
  const parar = clave => { fallo = true; error(clave); botones(); };
  if (texto.length < 10) { error("e_corto"); return $("#texto").focus(); }
  if (!API || !CAPTCHA) return parar("e_apagado");
  if (!ficha) return error(widget === null ? "e_nocaptcha" : "e_captcha");
  const cuerpo = { tipo, texto, so: b.so, version: b.version.trim(), apodo: b.apodo.trim(), botcheck: $("#botcheck").checked, captcha: ficha };
  if (tipo === "falla") Object.assign(cuerpo, { juego: d.juego.trim(), informe: d.informe });
  if (tipo === "opinion" && d.estrellas) cuerpo.estrellas = d.estrellas;
  enviando = true; error(""); botones();
  const corte = new AbortController(), reloj = setTimeout(() => corte.abort(), 25000);
  let r = null, x = null;
  try {
    r = await fetch(API + "/comentar", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(cuerpo), signal: corte.signal });
    x = await r.json().catch(() => null);
  } catch {}
  clearTimeout(reloj); enviando = false; otraFicha();
  if (!r) return parar("e_red");
  if (r.status !== 200) {
    fallo = true;
    error({ 400: "e_400", 413: "e_413", 429: "e_429" }[r.status] || "e_500", typeof x?.error === "string" ? x.error.slice(0, 300) : "");
    return botones();
  }
  const enlace = typeof x?.enlace === "string" ? x.enlace : "";
  let bueno = false;
  try { bueno = new URL(enlace).href.startsWith(CONVERSACIONES); } catch {}
  if (!bueno) return parar("e_raro");
  fallo = false; b.t[tipo] = { texto: "", juego: "", informe: "", estrellas: 0 }; anotar();
  pinta(); $("#enlace").href = enlace;
  $("#form").hidden = true; $("#gracias").hidden = false; $("#gracias").focus();
  giscus();
}

/* ---------- controles ---------- */
function cambiar(nuevo) {
  if (nuevo === tipo || enviando) return;
  tipo = nuevo; fallo = false; ponerDireccion(); error("");
  $("#gracias").hidden = true; $("#form").hidden = !b.abierto;
  pinta(); giscus();
}
$("#tabs").addEventListener("click", e => { const x = e.target.closest("[role=tab]"); if (x) cambiar(x.dataset.tipo); });
$("#tabs").addEventListener("keydown", e => {
  const i = TIPOS.indexOf(tipo), n = { ArrowRight: i + 1, ArrowLeft: i + 3, Home: 0, End: 3 }[e.key];
  if (n === undefined) return;
  e.preventDefault(); cambiar(TIPOS[n % 4]); $("#tab-" + tipo).focus();
});
$(".idi").addEventListener("change", e => {
  L = T[e.target.value] ? e.target.value : "en";
  try { localStorage.setItem("rex.web.idioma", L); } catch {}
  if (widget !== null) { turnstile.remove(widget); widget = null; ficha = ""; }
  error(""); pinta(); giscus();
  if (!$("#form").hidden) captcha();
});
$("#form").addEventListener("input", e => {
  const x = e.target, d = b.t[tipo];
  if (["texto", "juego", "informe"].includes(x.id)) d[x.id] = x.value;
  else if (["apodo", "version", "so"].includes(x.id)) b[x.id] = x.value;
  else if (x.name === "estrellas") d.estrellas = +x.value;
  if (x.id === "informe") $("#copiarInforme").hidden = !x.value;
  contar(); anotar();
});
$("#form").addEventListener("submit", e => { e.preventDefault(); publicar(); });
$("#anonimo").onclick = () => { $("#gracias").hidden = true; abrirForm(true); $("#texto").focus(); };
$("#conCuenta").onclick = () => { $("#comentarios").scrollIntoView({ behavior: quieto ? "auto" : "smooth" }); $("#comentarios").focus({ preventScroll: true }); };
$("#copiarInforme").onclick = () => copiar(b.t.falla.informe, $("#copiado"));
$("#copiar").onclick = () => copiar(todo(), $("#error"));
$("#otro").onclick = () => { $("#gracias").hidden = true; abrirForm(true); $("#texto").focus(); };

pinta();
$("#form").hidden = !b.abierto; $("#anonimo").setAttribute("aria-expanded", b.abierto);
if (b.abierto) captcha();
pedirTemas();
})();
