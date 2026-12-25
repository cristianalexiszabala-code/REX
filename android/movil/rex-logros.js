// REX móvil · logros: 20 medallas por jugar, guardar y traducir. Sin temporizadores ni nada mientras se juega.
// Lo de las consolas lo anota RexPs1.kt (logros_leer); lo del visor se mide con entrar, ocultar y salir.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R?.TAURI) return;
  const { $, esc, hoja, aviso } = R;
  const inv = c => R.TAURI.core.invoke(c);
  const LS = "rex.logros", SALE = "rex.logros.sale", DIA = 300; // segundos para que cuenten un juego o un día
  const FUTBOL = /fifa|\bpes\b|pro evolution|winning eleven|\bwe ?\d|soccer|futbol|football|libero grande/;
  const NO_FUTBOL = /nfl|madden|ncaa|american/;
  const PELEA = /dragon ?ball|dbz|budokai|tenkaichi|shin budokai|tekken|street fighter|mortal kombat|naruto|soul ?calibur|king of fighters|\bkof\b|smackdown|wwe/;

  /* ---------------- estado ---------------- */
  const num = v => (Number.isFinite(v) && v >= 0 ? v : 0);
  const obj = v => (v && typeof v === "object" && !Array.isArray(v) ? v : {});
  const lista = v => (Array.isArray(v) ? v : []);
  function leerEstado() {
    let d = {};
    try { d = obj(JSON.parse(localStorage.getItem(LS))); } catch {}
    const E = { seg: {}, juegos: {}, dias: {}, vistos: lista(d.vistos), ganados: {}, porAvisar: lista(d.porAvisar) };
    for (const k of ["total", "ps1", "psp", "ps2", "telefono"]) E.seg[k] = num(obj(d.seg)[k]);
    for (const [k, j] of Object.entries(obj(d.juegos))) E.juegos[k] = { t: String(obj(j).t || ""), s: num(obj(j).s) };
    for (const [k, s] of Object.entries(obj(d.dias))) E.dias[k] = num(s);
    for (const [k, ms] of Object.entries(obj(d.ganados))) if (num(ms)) E.ganados[k] = ms;
    for (const k of ["futbol", "pelea", "noche", "partidas", "trucos", "traducidos"]) E[k] = num(d[k]);
    return E;
  }
  const E = leerEstado();
  function guardar() {
    try { localStorage.setItem(LS, JSON.stringify(E)); return true; } catch { return false; }
  }

  /* ---------------- sumar lo jugado ---------------- */
  const fecha = d => d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");
  // Segundos del rato [a, b] que caen entre las 12 y las 5 de la mañana (hora del teléfono).
  function deNoche(a, b) {
    let s = 0;
    for (const d = new Date(a), _ = d.setHours(0, 0, 0, 0); d.getTime() < b; d.setDate(d.getDate() + 1)) {
      const cinco = new Date(d); cinco.setHours(5);
      s += Math.max(0, Math.min(b, cinco.getTime()) - Math.max(a, d.getTime())) / 1000;
    }
    return s;
  }
  // consola: ps1, psp, ps2 o telefono. clave: un juego distinto. fin: cuándo terminó el rato.
  function sumar(consola, clave, titulo, s, fin) {
    s = Math.min(num(s), 43200); // un reloj cambiado no puede regalar medio año
    if (!s) return;
    if (!(Number.isFinite(fin) && fin > 0 && fin < 1e14)) fin = Date.now();
    E.seg.total += s;
    E.seg[consola] += s;
    const j = E.juegos[clave] || (E.juegos[clave] = { t: "", s: 0 });
    j.s += s; if (titulo) j.t = titulo;
    const t = j.t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
    if (FUTBOL.test(t) && !NO_FUTBOL.test(t)) E.futbol += s;
    if (PELEA.test(t)) E.pelea += s;
    E.noche += deNoche(fin - s * 1000, fin);
    const dia = fecha(new Date(fin));
    E.dias[dia] = num(E.dias[dia]) + s;
    for (const viejo of Object.keys(E.dias).sort().slice(0, -60)) delete E.dias[viejo];
  }

  /* ---------------- los 20 logros ---------------- */
  // Días seguidos con 5 minutos o más: { mejor, ahora } (ahora = la racha que llega a hoy o a ayer).
  function racha() {
    const n = k => Math.round(Date.parse(k + "T00:00:00Z") / 864e5);
    const dias = Object.keys(E.dias).filter(k => E.dias[k] >= DIA).map(n).filter(Number.isFinite).sort((a, b) => a - b);
    let mejor = 0, largo = 0;
    dias.forEach((d, i) => { largo = i && d - dias[i - 1] === 1 ? largo + 1 : 1; mejor = Math.max(mejor, largo); });
    return { mejor, ahora: dias.length && n(fecha(new Date())) - dias[dias.length - 1] <= 1 ? largo : 0 };
  }
  const juegos = () => Object.values(E.juegos).filter(j => j.s >= DIA).length;
  const mayor = prefijo => Object.entries(E.juegos).reduce((m, [k, j]) => (k.startsWith(prefijo) ? Math.max(m, j.s) : m), 0);
  // [id, emoji, nombre, desc, nivel, lleva(), meta, es tiempo]
  const LOGROS = [
    ["primero", "🎮", "Primera partida", "Juega 5 minutos", "bronce", () => E.seg.total, 300, true],
    ["ps1", "💿", "Clásico de PS1", "Juega 10 minutos en PS1", "bronce", () => E.seg.ps1, 600, true],
    ["psp", "📀", "De bolsillo", "Juega 10 minutos en PSP", "bronce", () => E.seg.psp, 600, true],
    ["ps2", "🕹️", "Leyenda de PS2", "Juega 10 minutos en PS2", "bronce", () => E.seg.ps2, 600, true],
    ["consolas", "🌍", "Trotamundos", "Juega en PS1, PSP y PS2 (10 minutos en cada una)", "plata", () => ["ps1", "psp", "ps2"].filter(c => E.seg[c] >= 600).length, 3],
    ["rol", "🗡️", "Aventurero", "Juega 30 minutos a un juego del teléfono", "bronce", () => mayor("telefono:"), 1800, true],
    ["h1", "⏱️", "Calentando", "Juega 1 hora en total", "bronce", () => E.seg.total, 3600, true],
    ["h10", "🔥", "Enganchado", "Juega 10 horas en total", "plata", () => E.seg.total, 36000, true],
    ["h50", "👑", "Leyenda del sofá", "Juega 50 horas en total", "oro", () => E.seg.total, 180000, true],
    ["fiel", "❤️", "Fiel", "Juega 5 horas al mismo juego", "plata", () => mayor(""), 18000, true],
    ["j5", "📚", "Coleccionista", "Juega a 5 juegos distintos", "bronce", juegos, 5],
    ["j15", "🏛️", "Museo andante", "Juega a 15 juegos distintos", "plata", juegos, 15],
    ["fut1", "⚽", "Pitazo inicial", "Juega 1 hora de fútbol", "bronce", () => E.futbol, 3600, true],
    ["fut10", "🏆", "Campeón", "Juega 10 horas de fútbol", "oro", () => E.futbol, 36000, true],
    ["pelea", "🥊", "Guerrero", "Juega 1 hora de juegos de pelea", "bronce", () => E.pelea, 3600, true],
    ["guardar", "💾", "A salvo", "Guarda una partida dentro de un juego de consola", "bronce", () => E.partidas, 1],
    ["truco", "⚡", "Tramposo con estilo", "Usa un truco", "bronce", () => E.trucos, 1],
    ["traducir", "🌐", "En tu idioma", "Pon una traducción en un juego", "bronce", () => E.traducidos, 1],
    ["racha7", "📅", "Constante", "Juega 7 días distintos seguidos (5 minutos al día)", "plata", () => { const r = racha(); return r.mejor >= 7 ? r.mejor : r.ahora; }, 7],
    ["noche", "🌙", "Trasnochador", "Juega 10 minutos entre las 12 y las 5 de la mañana", "bronce", () => E.noche, 600, true],
  ];
  const fila = ([id, emoji, nombre, desc, nivel, lleva, meta, tiempo]) => {
    const l = Math.min(lleva(), meta), ganado = E.ganados[id] || 0;
    return { id, emoji, nombre, desc, nivel, meta, tiempo, ganado, l, p: ganado ? 1 : l / meta };
  };
  const filas = () => LOGROS.map(fila).sort((a, b) => b.ganado - a.ganado || b.p - a.p);
  // «40 / 60 min» o «2,5 / 10 h». Se redondea hacia abajo: nunca parece cumplido sin estarlo.
  function cuanto(f, entre) {
    if (!f.tiempo) return Math.floor(f.l) + entre + f.meta;
    const [u, t] = f.meta <= 3600 ? [60, "min"] : [3600, "h"];
    return String(Math.floor(f.l / u * 10) / 10).replace(".", ",") + entre + f.meta / u + " " + t;
  }

  /* ---------------- pantalla ---------------- */
  const medalla = f => `<span class="lg-med lg-${f.nivel}" aria-hidden="true">${f.emoji}</span>`;
  const barra = p => `<div class="barraProg"><i style="--p:${p}"></i></div>`;
  function pintar() {
    const t = $("#tarjetaLogros"); if (!t) return;
    const F = filas(), ganados = F.filter(f => f.ganado);
    const cerca = F.find(f => !f.ganado && f.p > 0) || F.find(f => !f.ganado);
    t.innerHTML = `<div class="lg-cab"><h2><span>Logros</span> · <span>${ganados.length} de ${F.length}</span></h2>
        <span class="lg-ultimos">${ganados.slice(0, 3).map(medalla).join("")}</span></div>
      ${barra(ganados.length / F.length)}
      ${cerca ? `<p class="ayuda"><span>${cerca.p > 0 ? "Te falta poco:" : "Empieza con:"}</span> <b>${cerca.nombre}</b>${cerca.p > 0 ? `, <span>${cuanto(cerca, " de ")}</span>` : ""}</p>` : `<p class="ayuda">¡Los tienes todos!</p>`}
      <button class="b" type="button">Ver logros</button>`;
    t.querySelector("button").onclick = abrir;
  }
  function abrir() {
    const F = filas();
    hoja(`<h2><span>Logros</span> · <span>${F.filter(f => f.ganado).length} de ${F.length}</span></h2>
      <div class="lg-lista">${F.map(f => `<div class="lg-fila${f.ganado ? " si" : ""}">${medalla(f)}
        <div><b>${f.nombre}</b><small>${f.desc}</small>${barra(f.p)}<small class="lg-va">${cuanto(f, " / ")}</small></div></div>`).join("")}</div>
      <p class="ayuda">Lo que juegas en apps aparte (PPSSPP, ARMSX, GameNative o Moonlight) no se puede contar.</p>`, () => {});
    [...document.querySelectorAll("dialog.hoja > .tarjeta")].pop().scrollTop = 0; // el foco cae en el botón de abajo
  }

  /* ---------------- aviso al ganar (nunca encima del juego) ---------------- */
  const t = x => window.RexIdioma?.t(x) ?? x;
  const enRex = () => !document.hidden && !document.body.classList.contains("jugando");
  let porAnunciar = 0;
  function anunciar() {
    clearTimeout(porAnunciar);
    if (!E.porAvisar.length || !enRex()) return;
    porAnunciar = setTimeout(() => { // deja pasar el «Partida guardada» y los demás avisos de la vuelta
      if (!enRex()) return;
      const nuevos = LOGROS.filter(l => E.porAvisar.includes(l[0]));
      E.porAvisar = []; guardar();
      if (!nuevos.length) return;
      aviso("🏆 " + (nuevos.length === 1 ? t("Logro:") + " " + t(nuevos[0][2]) : t(nuevos.length + " logros nuevos")));
      window.RexMovilAjustes?.reaccionar("bien");
    }, 900);
  }
  function revisar() {
    for (const f of LOGROS.map(fila)) if (!f.ganado && f.l >= f.meta) { E.ganados[f.id] = Date.now(); E.porAvisar.push(f.id); }
    const ok = guardar();
    pintar(); anunciar();
    return ok;
  }

  /* ---------------- consolas ---------------- */
  let leyendo = null;
  function consolas() {
    return leyendo = leyendo || inv("logros_leer").then(async ratos => {
      if (!ratos?.length) return;
      for (const r of ratos) {
        if (!r || !["ps1", "psp", "ps2"].includes(r.consola)) continue;
        const marca = r.consola + "|" + r.fin + "|" + r.s; // si REX se cerró antes de confirmar, llega repetido
        if (E.vistos.includes(marca)) continue;
        E.vistos = E.vistos.concat(marca).slice(-200);
        const titulo = String(r.titulo || r.id || "");
        sumar(r.consola, r.consola + ":" + (titulo || "?"), titulo, r.s, r.fin);
        if (r.guardo) E.partidas++;
        if (r.truco) E.trucos++;
      }
      if (revisar()) await inv("logros_listo"); // solo si quedó guardado
    }).catch(e => console.warn("logros", e)).finally(() => { leyendo = null; });
  }

  /* ---------------- juegos dentro del visor ---------------- */
  let jugando = null; // { id, titulo, desde }
  function contar() {
    if (!jugando?.desde) return;
    sumar("telefono", "telefono:" + jugando.id, jugando.titulo, (Date.now() - jugando.desde) / 1000, Date.now());
    jugando.desde = 0;
    revisar();
  }
  const nombreDe = id => R.locales?.().find(j => j.id === id)?.nombre || "";
  new MutationObserver(() => {
    const si = document.body.classList.contains("jugando");
    if (si && !jugando) {
      const id = localStorage.getItem("rex.abierto");
      if (id) jugando = { id, titulo: nombreDe(id), desde: document.hidden ? 0 : Date.now() };
    } else if (!si && jugando) { contar(); jugando = null; anunciar(); }
  }).observe(document.body, { attributes: true, attributeFilter: ["class"] });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) return contar();
    if (jugando) jugando.desde = Date.now();
    anunciar(); consolas();
  });
  addEventListener("pagehide", contar);

  // XP/VX/VX Ace se abren fuera del visor y REX se carga de nuevo al volver. Tope de 60 min: no se sabe
  // si el juego estuvo en segundo plano.
  function vueltaDeFuera() {
    let s;
    try { s = obj(JSON.parse(localStorage.getItem(SALE))); } catch { s = {}; }
    localStorage.removeItem(SALE);
    if (s.id && num(s.t)) sumar("telefono", "telefono:" + s.id, String(s.n || ""), Math.min((Date.now() - s.t) / 1000, 3600), Date.now());
  }

  // Lo que se hizo en REX (lo llaman los inv de telefono.js y rex-play.js cuando la orden sale bien).
  const HECHOS = { traduccion_aplicar: "traducidos", trucos_guardar: "trucos", trucos_ficha_guardar: "trucos", guardadas_cambiar: "trucos" };
  function hecho(orden) {
    try { const k = HECHOS[orden]; if (k) { E[k]++; revisar(); } } catch (e) { console.warn("logros", e); }
  }

  window.REX_LOGROS = { hecho, abrir };
  vueltaDeFuera();
  revisar();
  consolas();
})();
