// REX móvil · PlayStation (solo en la app de Android): la carpeta de juegos de la persona, la
// calidad antes de jugar y abrirlos (PS1 dentro de REX; PSP, PS2 y PS3 en emuladores libres).
// REX avisa si el celular va justo, pero nunca impide jugar. No trae ni descarga juegos ni BIOS.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R?.TAURI || !/Android/.test(navigator.userAgent)) return;
  const { $, $$, esc, ir, aviso, hoja } = R;
  const inv = (c, a) => R.TAURI.core.invoke(c, a).then(r => { window.REX_LOGROS?.hecho(c); return r; });
  const pausa = ms => new Promise(r => setTimeout(r, ms));
  const leer = (k, d) => { try { return JSON.parse(localStorage.getItem("rex.play." + k)) ?? d; } catch { return d; } };
  const guardar = (k, v) => { try { localStorage.setItem("rex.play." + k, JSON.stringify(v)); } catch { aviso("No queda espacio para guardar", true); } };
  const mb = b => (b > 1e9 ? (b / 1e9).toFixed(1).replace(".", ",") + " GB" : Math.max(1, Math.round(b / 1e6)) + " MB");

  const CONSOLAS = [["ps1", "PS1"], ["psp", "PSP"], ["ps2", "PS2"], ["ps3", "PS3"], ["ps4", "PS4"]];
  const nombreDe = c => Object.fromEntries(CONSOLAS)[c] || "?";

  /* ---------------- conseguir juegos: solo fuentes permitidas, todo en esta tabla ---------------- */
  const GRATIS = [
    ["PSP", "", [["itch.io: homebrew de PSP", "https://itch.io/games/tag-homebrew/tag-psp"], ["GitHub: homebrew de PSP", "https://github.com/topics/psp-homebrew"]]],
    ["PS1", "", [["PSX Homebrew Games", "https://psxhomebrewgames.itch.io"], ["itch.io: gratis para PS1", "https://itch.io/games/free/tag-homebrew/tag-psx"]]],
    ["PS2", "", [["GitHub: homebrew de PS2", "https://github.com/topics/ps2-homebrew"]]],
    ["PS3", "", [["GitHub: homebrew de PS3", "https://github.com/topics/ps3-homebrew"]]],
  ];
  const DISCOS = [
    ["PS1", ["Mete tu disco en un PC con lector.", "Haz la copia en .bin y .cue.", "Pásala al celular y ábrela."], "https://consolemods.org/wiki/PS1:Creating_Game_Backups"],
    ["PSP", ["Necesitas tu PSP con firmware personalizado.", "Copia el UMD a un archivo .iso.", "Pásalo al celular y ábrelo."], "https://ppsspp.org/docs/getting-started/dumping-games"],
    ["PS2", ["Mete tu disco en un PC con lector de DVD.", "Haz la copia en .iso.", "Pásala al celular y ábrela."], "https://pcsx2.net/docs/setup/dumping"],
    ["PS3", ["Necesitas un lector Blu-ray compatible o tu PS3.", "Copia tu disco como dice la guía.", "Pásalo al celular y ábrelo."], "https://rpcs3.net/quickstart"],
  ];

  /* ---------------- FIFA y Dragon Ball que salieron en cada consola ---------------- */
  const anios = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
  const fifa = l => l.map(a => ({ t: "FIFA " + (a >= 2006 || a < 2000 ? String(a).slice(2) : a), anio: a }));
  // Cada Dragon Ball: [nombre, cómo reconocerlo en el título o en el archivo].
  const DB = {
    ps1: [["Ultimate Battle 22", /ultimate battle/], ["Final Bout", /final bout/], ["Legends (Idainaru Densetsu)", /idainaru|dragon ?ball z.*legends/]],
    psp: [["Shin Budokai", /shin budokai(?!.*another)/], ["Shin Budokai – Another Road", /another road/], ["Tenkaichi Tag Team", /tag team/], ["Evolution", /evolution/]],
    ps2: [["Budokai", /budokai(?! ?(2|3|tenkaichi|hd))/], ["Budokai 2", /budokai ?2/], ["Budokai 3", /budokai ?3/], ["Budokai Tenkaichi", /tenkaichi(?! ?(2|3|4|tag))/],
      ["Budokai Tenkaichi 2", /tenkaichi ?2/], ["Budokai Tenkaichi 3", /tenkaichi ?3/], ["Budokai Tenkaichi 4 (mod de fans)", /tenkaichi ?4|\bbt4\b/],
      ["Infinite World", /infinite world/], ["Sagas", /\bsagas\b/], ["Super DBZ", /super (dbz|dragon ?ball ?z)/]],
    ps3: [["Burst Limit", /burst limit/], ["Raging Blast", /raging blast(?! ?2)/], ["Raging Blast 2", /raging blast ?2/], ["Ultimate Tenkaichi", /ultimate tenkaichi/],
      ["Budokai HD Collection", /budokai.*hd/], ["Battle of Z", /battle of z/], ["Xenoverse", /xenoverse(?! ?2)/]],
    ps4: [["Xenoverse", /xenoverse(?! ?2)/], ["Xenoverse 2", /xenoverse ?2/], ["FighterZ", /fighter ?z/], ["Kakarot", /kakarot/]],
  };
  const FIFAS = { ps1: fifa([1996, 1997, 1998, 1999, 2000, 2001, 2002, 2004, 2005]), psp: fifa(anios(2005, 2014)), ps2: fifa(anios(2001, 2014)), ps3: fifa(anios(2008, 2019)), ps4: fifa(anios(2014, 2023)) };

  // PES por consola, con el mismo formato que Dragon Ball.
  const PESBASE = "(pes|pro ?evolution( ?soccer)?|winning ?eleven) ?";
  const pes = (...l) => l.map(n => [`PES ${n}`, new RegExp(`${PESBASE}${n > 2000 ? `(${n}|${n - 2000})` : n}(?!\\d)`)]);
  const PES = {
    ps1: [["Winning Eleven", /winning ?eleven/], ["ISS Pro Evolution", /iss pro ?evolution(?! ?2)/], ["ISS Pro Evolution 2", /iss pro ?evolution ?2/], ...pes(2)],
    psp: pes(5, 6, ...anios(2008, 2014)),
    ps2: [["Pro Evolution Soccer", /pro ?evolution ?soccer(?! ?\d)/], ...pes(2, 3, 4, 5, 6, ...anios(2008, 2014))],
    ps3: pes(...anios(2008, 2018)),
    ps4: pes(...anios(2015, 2021)),
  };

  const texto = j => `${j.titulo} ${j.nombre}`.toLowerCase().replace(/[_.\-:]+/g, " ");
  function anioFifa(t) {
    const m = /fifa\D{0,14}?(20\d\d|19\d\d|\d\d)(?!\d)/.exec(t);
    if (!m) return 0;
    const n = +m[1];
    return n > 100 ? n : n >= 90 ? 1900 + n : 2000 + n;
  }

  /* ---------------- estado ---------------- */
  let JUEGOS = [], ESTADO = { juegos: "", psp: "", ps2: "" }, TEL = null, tab = "ps1", ocupado = false;
  const consolaDe = j => j.consola || leer("consola", {})[j.uri] || "";
  const nivelDe = c => TEL?.consolas?.find(x => x.id === c)?.nivel;
  addEventListener("rex-celular", e => {
    if (!e.detail) return;
    const antes = JSON.stringify(TEL?.consolas);
    TEL = e.detail;
    if (JSON.stringify(TEL.consolas) !== antes && $('[data-vista="play"]')?.classList.contains("activa")) pintar();
  });
  const NIVEL = [["Muy difícil, pero puedes probar", "mal"], ["Va justo", "justo"], ["Va bien", "ok"], ["Va de sobra", "ok"]];

  function renderer() {
    try {
      const g = document.createElement("canvas").getContext("webgl");
      const e = g.getExtension("WEBGL_debug_renderer_info");
      const r = g.getParameter(e ? e.UNMASKED_RENDERER_WEBGL : g.RENDERER);
      g.getExtension("WEBGL_lose_context")?.loseContext();
      return String(r || "");
    } catch { return ""; }
  }

  /* ---------------- tarjeta y pantalla ---------------- */
  $("#btnImportar").closest(".tarjeta").insertAdjacentHTML("beforebegin", `
    <button class="tarjeta destacado psTarjeta" id="btnPlay">
      <small>FIFA, PES, Dragon Ball y más</small>
      <h2>🎮 PlayStation</h2>
      <span class="ayuda">Abre tu juego de PSP, PS2 o PS1 y juega aquí mismo.</span>
    </button>`);
  $("#vistas").insertAdjacentHTML("beforeend", `
    <section class="vista" data-vista="play">
      <button class="b" data-ir="telefono">← Volver</button>
      <button class="b primario ancho psAbrir" data-ps="abrir">📄 Abrir un juego<small>.iso, .zip, .rar, .7z, .cso, .chd…</small></button>
      <button class="b ancho" data-ps="conseguir">🛍 Conseguir juegos</button>
      <div class="barraProg" id="psProg" hidden><i></i></div>
      <button class="b ancho" id="psCancelar" data-ps="cancelar" hidden>✕ Cancelar</button>
      <p class="msg" id="psMsg" role="status"></p>
      <button class="b ancho" id="psBorrarZip" data-ps="borrarzip" hidden>🗑 Borrar el comprimido para ahorrar espacio</button>
      <div class="psTabs" role="tablist">${CONSOLAS.map(([c, n]) => `<button class="b" role="tab" data-tab="${c}">${n}</button>`).join("")}</div>
      <div class="psMotor" id="psMotor" role="radiogroup" aria-label="Con qué jugar PSP" hidden></div>
      <button class="b ancho" id="psMotorNuevo" data-ps="motor-nuevo" hidden>⬆ Actualizar PSREX</button>
      <p class="psNivel" id="psNivel" hidden></p>
      <div id="psGuia"></div>
      <div class="psTit" id="psTit"><b></b><button class="b" data-ps="abrir">＋ Agregar</button></div>
      <div id="psJuegos" class="psRejilla"></div>
      <button class="b ancho" id="psOcultos" data-ps="ocultos" hidden></button>
      <details id="psSeries"><summary></summary><div></div></details>
      <div class="fila" id="psPie"><button class="b" data-ps="carpeta">📁 Tengo una carpeta con muchos juegos</button><button class="b" data-ps="buscar">🔄 Buscar juegos</button></div>
      <p class="nota">REX no trae juegos ni BIOS: usa los tuyos.</p>
    </section>`);

  $("#btnPlay").onclick = async () => {
    ir("play");
    $("#titulo").textContent = "PlayStation";
    $$('#pestanas button[data-ir="telefono"]').forEach(b => b.classList.add("activa"));
    pintar();
    for (const c of ["psp", "ps2"]) if (!NUESTRO[c]) inv("ps1_estado", { consola: c, motor: "rex" }).then(x => { if (x?.sirve) { NUESTRO[c] = x.nombre; VIEJO[c] = !!x.viejo; pintar(); } }).catch(() => {});
    inv("ps1_estado", { consola: "ps1" }).then(x => { if (x?.sirve && !!x.viejo !== !!VIEJO.ps1) { VIEJO.ps1 = x.viejo; pintar(); } }).catch(() => {});
    if (!TEL) inv("celular_evaluar", { renderer: renderer() }).then(t => { TEL = t; pintar(); }).catch(() => {});
    try { ESTADO = await inv("play_estado"); } catch (e) { return aviso(String(e), true); }
    // La lista de la última vez sale de una; por detrás se revisa.
    if (!JUEGOS.length) {
      JUEGOS = (await inv("play_guardada").catch(() => null)) || [];
      if (JUEGOS.length && !JUEGOS.some(j => consolaDe(j) === tab)) tab = CONSOLAS.map(c => c[0]).find(c => JUEGOS.some(j => consolaDe(j) === c)) || tab;
      buscar(!ESTADO.juegos);
    } else pintar();
  };

  function guia() {
    if (tab === "ps4") return `<div class="tarjeta"><h2>PS4 se juega desde tu PC</h2>
      <p class="ayuda">Todavía no existe un emulador de PS4 que funcione en celulares. Puedes jugarlo en tu PC y verlo y controlarlo aquí.</p>
      <button class="b primario" data-ps="pc">📺 Jugarlo en mi PC y verlo aquí</button></div>`;
    if (ESTADO.juegos || JUEGOS.length) return "";
    return `<div class="tarjeta destacado"><h2>Así de fácil</h2><p class="ayuda">Toca «Abrir un juego» y escoge el archivo que descargaste. REX lo prepara y lo deja listo para jugar.</p></div>`;
  }

  function series() {
    const mios = JUEGOS.filter(j => consolaDe(j) === tab).map(texto);
    const franja = (titulo, lista, tengo) => !lista?.length ? "" : `<h3>${titulo}</h3><div class="psFranja">${lista.map(x => {
      const si = tengo(x);
      return `<span class="${si ? "si" : ""}">${si ? "✓ " : ""}${esc(x.t)}</span>`;
    }).join("")}</div>`;
    return franja("FIFA", FIFAS[tab], x => mios.some(t => anioFifa(t) === x.anio)) +
      franja("PES · Winning Eleven", PES[tab]?.map(([t, re]) => ({ t, re })), x => mios.some(t => x.re.test(t))) +
      franja("Dragon Ball", DB[tab]?.map(([t, re]) => ({ t, re })), x => mios.some(t => /dragon ?ball|dbz|budokai|tenkaichi|xenoverse|kakarot|fighterz|raging blast|burst limit|\bbt4\b/.test(t) && x.re.test(t)));
  }

  // Los EBOOT.PBP se llaman todos igual: la portada va por dirección.
  const clavePortada = j => (/^eboot\./i.test(j.nombre) ? j.uri : j.nombre);
  const portada = j => leer("portada", {})[clavePortada(j)];
  /** Con qué nombre se guardan partidas y trucos. Nunca depende de la carpeta (mover el juego no lo
      cambia), salvo en EBOOT sin serie. `ids` = los ya dados. pruebas/playstation/id.js */
  function idPara(j, ids) {
    const base = j.nombre.replace(/\.[^.]+$/, "");
    if (/^eboot$/i.test(base)) {
      if (j.serie) return { id: j.serie, de: j.serie };
      let ruta = j.uri;
      try { ruta = decodeURIComponent(j.uri); } catch { /* dirección con % suelto */ }
      const de = `${ruta.split(/[/:]/).slice(-2, -1)[0] || base} ${j.bytes}`;
      return { id: de, de };
    }
    // Solo si OTRO juego ya usa ese nombre se le añade la serie o el tamaño.
    const de = j.serie || String(j.bytes);
    return { id: Object.values(ids).some(x => x.id === base && x.de !== de) ? `${base} (${de})` : base, de };
  }
  function idDe(j) {
    const ids = leer("ids", {});
    if (ids[j.uri]) return ids[j.uri].id;
    const x = idPara(j, ids);
    guardar("ids", { ...ids, [j.uri]: x });
    return x.id;
  }
  /** El nombre que la persona le puso. `j.nombre` y `j.titulo` no cambian: de ellos salen partidas y series. */
  const nombre = j => leer("nombres", {})[clavePortada(j)] || j.titulo;
  const ocultos = () => new Set(leer("ocultos", []));
  /* Arte sacado del propio juego (PSP, PS3 y .pbp). Se guarda en disco, no en localStorage. */
  let ARTE = null, sacandoArte = false;
  const enVista = () => $('.vista[data-vista="play"]').classList.contains("activa");
  const pideArte = j => ["psp", "ps3"].includes(consolaDe(j)) || /\.pbp$/i.test(j.nombre);
  const bytesDe = d => Uint8Array.from(atob(d.slice(d.indexOf(",") + 1)), c => c.charCodeAt(0));
  async function chico(d) {
    if (!d) return "";
    try { return await R.achicar(bytesDe(d), true); }
    catch { return ""; }
  }
  async function traerArte() {
    if (sacandoArte || !enVista()) return;
    sacandoArte = true;
    try {
      if (!ARTE) { ARTE = (await inv("play_arte_lista").catch(() => null)) || {}; pintar(); }
      let j;
      while (enVista() && (j = JUEGOS.find(x => consolaDe(x) === tab && pideArte(x) && !ARTE[clavePortada(x)] && !ocultos().has(x.uri)))) {
        const clave = clavePortada(j);
        ARTE[clave] = { icono: "", fondo: "" };
        try {
          const r = await inv("play_arte", { uri: j.uri, nombre: j.nombre });
          ARTE[clave] = { icono: await chico(r.icono), fondo: await chico(r.fondo) };
          await inv("play_arte_guardar", { clave, ...ARTE[clave] });
          // La copia grande de la ficha. La portada que puso la persona manda sobre el icono.
          if (r.fondo) await window.REX_FICHA.ponerGrande(`c:${clave}:f`, bytesDe(r.fondo));
          if (r.icono && !portada(j)) await window.REX_FICHA.ponerGrande(`c:${clave}:p`, bytesDe(r.icono));
        } catch { } // si no pudo leerlo, se vuelve a intentar la próxima vez que se abra REX
        repintarCaja(j.uri);
        await pausa(0);
      }
    } finally { sacandoArte = false; }
  }
  function repintarCaja(uri) {
    const i = JUEGOS.findIndex(x => x.uri === uri);
    $$(`#psJuegos [data-j="${i}"]`).forEach(el => (el.outerHTML = caja(JUEGOS[i], i, leer("portada", {}), el.classList.contains("psUltimo"))));
  }
  /** Un juego como la caja de su consola: lomo, carátula (puesta o dibujada), nombre y tamaño.
      `ultimo`: la tarjeta ancha «Último que jugaste». */
  function caja(j, i, P, ultimo) {
    const c = consolaDe(j), conocida = c && c !== "zip", img = P[clavePortada(j)], n = nombre(j);
    const emoji = /fifa|\bpes\b|pro evolution|winning eleven/.test(texto(j)) ? "⚽" : /dragon ?ball|\bdbz\b|budokai|tenkaichi|final bout/.test(texto(j)) ? "🐉" : "";
    const dibujo = `<span class="psLetras">${c === "zip" ? "📦" : !c ? "❓" : esc(n.slice(0, 2).toUpperCase())}</span>` + (emoji && conocida ? `<i aria-hidden="true">${emoji}</i>` : "");
    const a = (!img && ARTE && ARTE[clavePortada(j)]) || {};
    const foto = (src, clase) => (src ? `<img${clase ? ` class="${clase}"` : ""} src="${esc(src)}" alt="" loading="lazy" decoding="async">` : "");
    const arte = img ? foto(img) : foto(a.fondo, "psFondo") + foto(a.icono, "psIcono");
    return `
      <button class="psJuego${ultimo ? " psUltimo" : ""}" data-j="${i}" data-c="${conocida ? c : ""}">
        <span class="psLomo">${conocida ? nombreDe(c) : c === "zip" ? "ZIP" : "?"}</span>
        <span class="ico${img || a.fondo ? "" : " gen"}">${arte || dibujo}</span>
        <span class="psDatos">${ultimo ? `<span class="psEtq">Último que jugaste</span>` : ""}<b>${esc(n)}</b><small>${c === "zip" ? "Toca para abrir" : c ? mb(j.bytes) : "¿De qué consola es?"}</small></span>
      </button>`;
  }
  $("#psJuegos").addEventListener("load", e => {
    const i = e.target;
    if (i.tagName === "IMG" && !i.className) i.parentElement.classList.toggle("alta", i.naturalHeight > i.naturalWidth * 1.15);
  }, true);
  /* El motor nuestro al lado del de siempre, en PSP y PS2. Su nombre lo pone ps1.rs (PSP_REX, PS2_REX), y solo ahí. */
  const NUESTRO = {};
  const VIEJO = {}; // psp, ps2: hay un motor nuestro más nuevo que el bajado
  const MOTOR = {
    psp: { pref: "motorPsp", otro: "ppsspp", nombre: "PPSSPP", sobre: "De REX, sobre PPSSPP", ventajas: ["Vulkan u OpenGL", "Menos tirones"] },
    ps2: { pref: "motorPs2", otro: "play", nombre: "Play!", sobre: "De REX, sobre Play!, sin BIOS", ventajas: ["Discos dañados no cierran REX", "Carga sin trabarse"] },
  };
  const motorGeneral = c => (MOTOR[c] ? leer(MOTOR[c].pref, MOTOR[c].otro) : "");
  const DIBUJO = {
    rex: `<svg viewBox="0 0 96 56" aria-hidden="true"><path class="cresta" d="M22 15 29 3l7 9 7-11 7 11 7-11 7 11 7-9 7 12z"/><rect class="caja" x="3" y="13" width="90" height="39" rx="17"/><rect class="vidrio" x="23" y="18" width="50" height="29" rx="4"/><path class="rayo" d="m51 20-11 14h7l-3 11 12-15h-7z"/><path class="cruz" d="M10.5 29h3v-3h3v3h3v3h-3v3h-3v-3h-3z"/><g class="teclas"><circle cx="82" cy="26" r="2"/><circle cx="82" cy="36" r="2"/><circle cx="77" cy="31" r="2"/><circle cx="87" cy="31" r="2"/></g></svg>`,
    ppsspp: `<svg viewBox="0 0 96 56" aria-hidden="true"><rect class="caja" x="3" y="13" width="90" height="39" rx="17"/><rect class="vidrio" x="23" y="18" width="50" height="29" rx="4"/><path class="cruz" d="M10.5 29h3v-3h3v3h3v3h-3v3h-3v-3h-3z"/><g class="teclas"><circle cx="82" cy="26" r="2"/><circle cx="82" cy="36" r="2"/><circle cx="77" cy="31" r="2"/><circle cx="87" cy="31" r="2"/></g></svg>`,
    // PS2: consolas de sobremesa, de pie. La nuestra lleva cresta y rayo.
    rex2: `<svg viewBox="0 0 96 56" aria-hidden="true"><path class="cresta" d="m30 13 5-9 5 6 8-9 8 9 5-6 5 9z"/><rect class="caja" x="28" y="13" width="40" height="37" rx="5"/><path class="vidrio" d="M34 19h28v4H34zM34 26h28v4H34z"/><path class="rayo" d="m51 30-9 11h6l-2 9 10-13h-6z"/><rect class="caja" x="20" y="49" width="56" height="6" rx="3"/></svg>`,
    play: `<svg viewBox="0 0 96 56" aria-hidden="true"><rect class="caja" x="28" y="6" width="40" height="44" rx="5"/><path class="vidrio" d="M34 13h28v4H34zM34 21h28v4H34z"/><g class="teclas"><circle cx="56" cy="40" r="3"/><circle cx="46" cy="40" r="3"/></g><rect class="caja" x="20" y="49" width="56" height="6" rx="3"/></svg>`,
  };
  function pintarMotor() {
    const m = $("#psMotor"), d = MOTOR[tab], hoy = motorGeneral(tab);
    $("#psMotorNuevo").hidden = !VIEJO[tab]; $("#psMotorNuevo").textContent = `⬆ Actualizar ${NUESTRO[tab] || "el motor de PS1"}`;
    m.hidden = !d || !NUESTRO[tab];
    if (m.hidden || m.dataset.hoy === tab + hoy) return;
    m.dataset.hoy = tab + hoy;
    m.setAttribute("aria-label", "Con qué jugar " + nombreDe(tab));
    m.innerHTML = [["rex", NUESTRO[tab], d.sobre, d.ventajas, DIBUJO[tab === "ps2" ? "rex2" : "rex"]], [d.otro, d.nombre, "El de siempre", [], DIBUJO[d.otro]]].map(([k, t, s, l, dibujo]) =>
      `<button class="psMotorB ${k === "rex" ? "rex" : "otro"}" role="radio" data-motor="${k}" aria-checked="${k === hoy}">${dibujo}<span><b>${esc(t)}</b><small>${s}</small>${l.length ? `<em>${l.map(x => `<i>${x}</i>`).join("")}</em>` : ""}</span></button>`).join("");
  }
  /* Los juegos de consola que REX conoce, para las «Partidas al día solas». */
  let contadas = "";
  function contar() {
    const l = JUEGOS.filter(j => ["ps1", "psp", "ps2"].includes(consolaDe(j)) && j.serie).map(j => ({ consola: consolaDe(j), serie: j.serie, id: idDe(j), nombre: nombre(j) }));
    const t = JSON.stringify(l);
    if (l.length && t !== contadas && window.REX_AL_DIA) { contadas = t; window.REX_AL_DIA.consolas(l); }
  }
  // Aunque no se abra esta pestaña: con la lista de la última vez basta.
  if (R.pc()?.llave) setTimeout(async () => { if (!JUEGOS.length) JUEGOS = (await inv("play_guardada").catch(() => null)) || []; contar(); }, 1500);

  function pintar() {
    contar();
    $('.vista[data-vista="play"]').dataset.consola = tab;
    const fuera = ocultos(), vistos = JUEGOS.filter(j => !fuera.has(j.uri)), quitados = JUEGOS.length - vistos.length;
    $("#psOcultos").hidden = !quitados;
    $("#psOcultos").textContent = quitados === 1 ? "🙈 Mostrar el que quité" : `🙈 Mostrar los ${quitados} que quité`;
    $$(".psTabs button").forEach(b => {
      const c = b.dataset.tab, cuantos = vistos.filter(j => consolaDe(j) === c).length;
      b.classList.toggle("primario", c === tab); b.setAttribute("aria-selected", c === tab);
      b.innerHTML = nombreDe(c) + (cuantos ? `<small>${cuantos}</small>` : "");
    });
    const n = nivelDe(tab), p = $("#psNivel");
    p.hidden = n === undefined;
    const real = TEL?.consolas?.find(x => x.id === tab)?.medida;
    if (n !== undefined) { p.className = "psNivel " + NIVEL[n][1]; p.textContent = `Tu celular con ${nombreDe(tab)}: ${NIVEL[n][0]}` + (real ? ` · tus juegos van al ${real[0]} %` : ""); }
    pintarMotor();
    $("#psGuia").innerHTML = guia();
    const s = series();
    $("#psSeries").hidden = !s;
    $("#psSeries summary").textContent = `¿Qué juegos hay para ${nombreDe(tab)}?`;
    $("#psSeries div").innerHTML = s;
    $("#psPie").hidden = tab === "ps4";
    $('#psPie [data-ps="buscar"]').hidden = !ESTADO.juegos;
    const l = tab === "ps4" ? [] : JUEGOS.map((j, i) => [j, i]).filter(([j]) => !fuera.has(j.uri) && [tab, "zip", ""].includes(consolaDe(j)));
    const P = leer("portada", {}), ultimo = leer("ultimo", "");
    const u = l.find(([j]) => j.uri === ultimo && consolaDe(j) === tab);
    $("#psTit").hidden = tab === "ps4";
    $("#psTit b").textContent = `Mis juegos de ${nombreDe(tab)} · ${vistos.filter(j => consolaDe(j) === tab).length}`;
    const nueva = tab === "ps4" ? "" : `<button class="psNueva" data-ps="abrir" data-c="${tab}"><span><i aria-hidden="true">＋</i>Agregar juego</span></button>`;
    $("#psJuegos").innerHTML = (u ? caja(...u, P, true) : "") + l.map(([j, i]) => caja(j, i, P)).join("") + nueva;
    if (!l.length && ESTADO.juegos && tab !== "ps4" && !ocupado) $("#psJuegos").innerHTML = `<p class="ayuda psVacio">${JUEGOS.some(j => consolaDe(j) === tab) ? `Quitaste de la lista los juegos de ${nombreDe(tab)}.` : `No encontré juegos de ${nombreDe(tab)} en «${esc(ESTADO.juegos)}».`}</p>` + nueva;
    traerArte();
  }

  /** `callado`: sin carpeta todavía, solo salen los juegos abiertos sueltos (y si no hay, nada). */
  let otra = false;
  async function buscar(callado) {
    if (ocupado) { otra = true; return; }
    ocupado = true;
    const m = $("#psMsg"); m.className = "msg"; m.textContent = "Buscando tus juegos…"; pintar();
    try {
      JUEGOS = await inv("play_lista");
      m.textContent = JUEGOS.length ? "" : "No vi juegos (.iso, .cso, .chd, .pbp, .bin/.cue) en esa carpeta.";
      // Se muestra una pestaña que tenga algo.
      if (!JUEGOS.some(j => consolaDe(j) === tab)) tab = CONSOLAS.map(c => c[0]).find(c => JUEGOS.some(j => consolaDe(j) === c)) || tab;
    } catch (e) { m.className = "msg mal"; m.textContent = callado ? "" : String(e); }
    if (callado && !JUEGOS.length) m.textContent = "";
    ocupado = false; pintar();
    if (otra) { otra = false; await buscar(true); }
  }

  /** Antes del selector de Android: qué va a escoger, para qué y un ejemplo. */
  const ELEGIR = {
    juegos: ["Escoge tu carpeta de juegos", "REX mira los juegos que haya dentro y te los muestra. No mueve ni borra nada.", "Descargas › Juegos"],
    psp: ["Escoge la carpeta de PPSSPP", "Es la que escogiste al abrir PPSSPP por primera vez; adentro tiene otra llamada «PSP». Así REX pone tus ajustes.", "Memoria › PPSSPP"],
    ps2: ["Escoge la carpeta de ARMSX2", "En ARMSX2 pon primero una «carpeta personalizada» para sus datos y escoge esa misma. Así REX pone tus ajustes.", "Memoria › ARMSX2"],
  };
  const explicar = async ([titulo, porque, ejemplo], paso) => (await preguntar(`<h2>${titulo}</h2><p class="ayuda">${porque}</p>
    <p class="psEjemplo">📁 ${ejemplo}</p><p class="ayuda">${paso}</p><button class="b primario ancho" data-a="si">Entendido, escoger</button>`)) === "si";

  /** Abre el selector de Android y espera a que la persona elija (o cancele). */
  async function elegir(para) {
    if (!(await explicar(ELEGIR[para], "Entra en la carpeta y toca «Usar esta carpeta». Android no deja escoger «Descargas» entera: escoge una dentro."))) return false;
    try {
      await inv("play_elegir_carpeta", { para });
      for (let i = 0; i < 600; i++) {
        await pausa(600);
        const e = await inv("play_estado");
        if (!e.eligiendo) { ESTADO = e; return !!e[para]; }
      }
    } catch (e) { aviso(String(e), true); }
    return false;
  }

  $('.vista[data-vista="play"]').addEventListener("click", async e => {
    const t = e.target.closest("[data-tab]");
    if (t) { tab = t.dataset.tab; return pintar(); }
    const m = e.target.closest("[data-motor]")?.dataset.motor;
    if (m) { guardar(MOTOR[tab].pref, m); pintarMotor(); return $(`#psMotor [data-motor="${m}"]`).focus({ preventScroll: true }); }
    const a = e.target.closest("[data-ps]")?.dataset.ps;
    if (a === "carpeta") {
      if (!(await elegir("juegos"))) return pintar();
      JUEGOS = []; await buscar();
      if (!JUEGOS.length) hoja(`<h2>No vi juegos en «${esc(ESTADO.juegos)}»</h2><p class="ayuda">Busqué archivos .iso, .cso, .chd, .pbp, .bin, .zip, .rar y .7z. Escoge la carpeta donde están, o abre el archivo directamente.</p>
        <button class="b primario ancho" data-a="abrir">📄 Abrir un juego</button><button class="b ancho" data-a="otra">📁 Escoger otra carpeta</button>`,
        x => (x === "abrir" ? abrirArchivo() : $('.vista[data-vista="play"] [data-ps="carpeta"]').click()));
    }
    if (a === "motor-nuevo") { const c = tab; bajarMotor(c, "rex").then(x => { if (x === true) { VIEJO[c] = false; pintarMotor(); aviso(`${NUESTRO[c] || "El motor de PS1"} quedó al día`); } }); }
    if (a === "buscar") buscar();
    if (a === "abrir") abrirArchivo();
    if (a === "conseguir") conseguir();
    if (a === "cancelar") inv("play_cancelar");
    if (a === "borrarzip" && zipUsado) {
      const z = zipUsado;
      hoja(`<h2>¿Borrar ${esc(z.nombre)}?</h2><p class="ayuda">El juego ya preparado se queda; el archivo comprimido no se puede recuperar.</p><button class="b primario ancho" data-a="si">Borrar el archivo</button>`, async x => {
        if (x !== "si") return;
        try { await inv("play_borrar_zip", { uri: z.uri }); aviso("Borrado"); $("#psBorrarZip").hidden = true; buscar(); }
        catch (err) { aviso(String(err), true); }
      });
    }
    if (a === "pc") window.REX_VER.jugar();
    if (a === "ocultos") verOcultos();
    const j = JUEGOS[e.target.closest("[data-j]")?.dataset.j];
    if (j) consolaDe(j) === "zip" ? abrirZip(j) : consolaDe(j) ? ficha(j) : preguntarConsola(j);
  });

  /* ---------------- administrar: quitar, borrar y cambiar el nombre ---------------- */
  const mostrar = uri => { const o = ocultos(); if (o.delete(uri)) guardar("ocultos", [...o]); };
  function quitar(j) {
    guardar("ocultos", [...ocultos().add(j.uri)]);
    pintar(); aviso("Quitado de la lista. El archivo sigue en tu celular.");
  }
  function verOcultos() {
    const o = ocultos(), l = JUEGOS.filter(j => o.has(j.uri));
    if (!l.length) return;
    hoja(`<h2>Juegos que quitaste</h2>${l.map((j, i) => `<div class="psQuitado"><span><b>${esc(nombre(j))}</b><small>${nombreDe(consolaDe(j)) === "?" ? "" : nombreDe(consolaDe(j)) + " · "}${mb(j.bytes)}</small></span><button class="b" data-a="v${i}">Volver a mostrar</button></div>`).join("")}`, a => {
      const j = l[+a.slice(1)];
      if (a[0] === "v" && j) { mostrar(j.uri); pintar(); verOcultos(); }
    });
  }
  function cambiarNombre(j) {
    const clave = clavePortada(j), puesto = leer("nombres", {})[clave];
    let nuevo = nombre(j);
    hoja(`<h2>Cambiar nombre</h2><input class="psNombre" maxlength="80" value="${esc(nuevo)}">
      <button class="b primario ancho" data-a="guardar">Guardar</button>
      ${puesto ? `<button class="b ancho" data-a="original">↩ Volver al nombre original</button>` : ""}`, a => {
      if (a !== "guardar" && a !== "original") return;
      const n = { ...leer("nombres", {}) }, v = nuevo.trim().slice(0, 80);
      if (a === "original" || !v || v === j.titulo) delete n[clave]; else n[clave] = v;
      guardar("nombres", n); pintar(); aviso("Nombre cambiado");
    });
    const d = [...document.querySelectorAll("dialog.hoja")].pop(), i = d.querySelector(".psNombre");
    i.oninput = () => (nuevo = i.value); i.focus(); i.select();
    i.onkeydown = e => { if (e.key === "Enter") d.querySelector('[data-a="guardar"]').click(); };
  }
  const sinPermiso = j => hoja(`<h2>Android no deja que REX borre ese archivo</h2><p class="ayuda">Bórralo con la app Archivos de tu celular.</p>
    <button class="b primario ancho" data-a="quitar">Quitarlo de la lista</button>`, a => { if (a === "quitar") quitar(j); });
  /** Ya no está: se olvida lo suyo. `rex.play.ids` se queda: con él encuentra sus partidas si vuelve. */
  function olvidar(j) {
    for (const k of ["portada", "nombres"]) { const v = leer(k, {}); delete v[clavePortada(j)]; guardar(k, v); }
    mostrar(j.uri);
    window.REX_FICHA.borrarGrandes("c:" + clavePortada(j));
    if (leer("ultimo", "") === j.uri) guardar("ultimo", "");
    JUEGOS = JUEGOS.filter(y => y.uri !== j.uri);
    pintar(); buscar(true);
  }
  async function borrar(j) {
    const c = consolaDe(j), propio = j.uri.startsWith("file://"), zip = c === "zip";
    const archivos = j.archivos?.length ? j.archivos : [{ nombre: j.nombre, uri: j.uri }];
    const juego = c === "ps1" || c === "psp" ? { consola: c, id: idDe(j), serie: j.serie || "", cual: "" } : null;
    const hay = juego ? await inv("guardadas_borrar", { juego, contar: true }).catch(() => 0) : 0;
    let tambien = false;
    const lista = archivos.slice(0, 4).map(a => `<b data-no-traducir>${esc(a.nombre)}</b>`).join(", ") + (archivos.length > 4 ? ` y ${archivos.length - 4} más` : "");
    const d = R.hojaPeligro(`<h2>¿Borrar ${esc(nombre(j))}?</h2>
      ${propio ? `<p class="ayuda">Libera ${mb(j.bytes)}. Se borra la copia que REX preparó. Tu .zip o archivo original no se toca.</p>`
        : `<p class="ayuda">Libera ${mb(j.bytes)}. Se borra el archivo de tu celular: ${lista}.${zip && /\.(rar|r\d\d)$/i.test(j.nombre) ? " Si viene en varias partes, se borran todas." : ""}</p><p class="ayuda">No se puede recuperar.</p>`}
      ${c === "ps2" ? '<p class="ayuda">Tus partidas se quedan en la tarjeta de memoria.</p>' : ""}
      ${hay > 0 ? '<label class="marca"><input type="checkbox"><span>Borrar también mis partidas de este juego</span></label>' : ""}
      <button class="b peligro ancho" data-a="si">${zip || !c ? "Borrar archivo" : "Borrar juego"}</button>
      ${propio ? "" : '<button class="b ancho" data-a="quitar">🙈 Solo quitarlo de la lista</button>'}`, async a => {
      if (a === "quitar") return quitar(j);
      if (a !== "si") return;
      try {
        if (zip) await inv("play_borrar_zip", { uri: j.uri });
        else if (propio) await inv("play_borrar_juego", { uri: j.uri });
        else await inv("play_borrar_archivos", { uris: [...new Set([...archivos.map(x => x.uri), j.uri])] });
      } catch (e) { return /^ES_PERMISO|SecurityException|UnsupportedOperation/.test(String(e)) ? sinPermiso(j) : aviso(String(e), true); }
      // Las partidas, solo después de que el juego se borró bien.
      let mal = "";
      if (tambien) await inv("guardadas_borrar", { juego, contar: false }).catch(e => (mal = String(e)));
      olvidar(j);
      aviso(mal ? "Borré el juego, pero no pude borrar las partidas: " + mal : `Borrado: liberaste ${mb(j.bytes)}`, !!mal);
    });
    const x = d.querySelector('input[type="checkbox"]');
    if (x) x.onchange = () => (tambien = x.checked);
  }
  /** Comprimidos y archivos sin consola no tienen ficha: al mantener pulsado salen estas opciones. */
  function opcionesSueltas(j) {
    hoja(`<h2>${esc(nombre(j))}</h2><button class="b primario ancho" data-a="abrir">Abrir</button>
      <button class="b ancho" data-a="quitar">🙈 Quitar de la lista</button><button class="b peligro ancho" data-a="borrar">🗑 Borrar archivo</button>`, a => {
      if (a === "abrir") consolaDe(j) === "zip" ? abrirZip(j) : preguntarConsola(j);
      if (a === "quitar") quitar(j);
      if (a === "borrar") borrar(j);
    });
  }
  $("#psJuegos").addEventListener("contextmenu", e => {
    const t = e.target.closest("[data-j]"); if (!t) return;
    e.preventDefault();
    const j = JUEGOS[t.dataset.j];
    if (!j || document.querySelector("dialog[open]")) return;
    ["", "zip"].includes(consolaDe(j)) ? opcionesSueltas(j) : ficha(j);
  });

  /* ---------------- abrir cualquier archivo ---------------- */
  let zipUsado = null, trabajando = false;
  let marca = {};
  const falta = s => (s < 90 ? Math.max(1, Math.round(s)) + " s" : Math.round(s / 60) + " min");
  R.TAURI.event.listen("importar-avance", e => {
    if (!trabajando) return;
    const a = e.payload, b = $("#psProg");
    if (a.nombre && a.fase !== "listo") {
      if (marca.nombre !== a.nombre) marca = { nombre: a.nombre, t: Date.now(), h: a.hechos };
      const s = (Date.now() - marca.t) / 1000, v = s > 1 ? (a.hechos - marca.h) / s : 0;
      mensaje(`Preparando ${a.nombre}… ${Math.floor(100 * a.hechos / a.total)} %` +
        (v > 0 ? ` · faltan unos ${falta((a.total - a.hechos) / v)} · ${Math.round(v / 1e6)} MB/s` : "") + ". Solo se hace una vez.");
    } else if (a.fase === "listo") marca = {};
    b.hidden = $("#psCancelar").hidden = a.fase === "listo";
    b.style.setProperty("--p", a.total ? a.hechos / a.total : 0);
  });
  const mensaje = (t, c = "") => { const m = $("#psMsg"); m.className = "msg " + c; m.textContent = t; };

  /** Corre `f` (abrir o descomprimir) y sigue según lo que sea. Sin carpeta de juegos, la pide y repite. */
  async function seguir(f, ruta, clave) {
    if (trabajando) { aviso("Espera a que termine el juego que se está preparando"); return false; }
    trabajando = true; $("#psBorrarZip").hidden = true;
    mensaje("Abriendo…");
    // La pantalla no se apaga mientras se prepara.
    const luz = await navigator.wakeLock?.request("screen").catch(() => null);
    try {
      let r, carpeta = false;
      for (;;) {
        try { r = await f(clave); break; }
        catch (e) {
          const s = String(e);
          if (s === "clave:pide" || s === "clave:mala") {
            mensaje("");
            clave = await pedirClave(s === "clave:mala");
            if (clave === null) return false;
          } else if (s === "ES_CARPETA" && !carpeta) {
            carpeta = true;
            mensaje("Elige la carpeta donde quieres guardar tus juegos.");
            if (!(await elegir("juegos"))) { mensaje(""); return false; }
          } else throw e;
          mensaje("Abriendo…");
        }
      }
      mensaje("");
      if (r.tipo === "juego") {
        // Sale ya con lo que se sabe de él; la carpeta se revisa por detrás.
        const j = r.juego;
        if (j) mostrar(j.uri); // abrirlo otra vez lo devuelve a la lista
        if (!j) { await buscar(true); mensaje("Quedó guardado: toca «Buscar juegos».", "ok"); return true; }
        JUEGOS = [j, ...JUEGOS.filter(x => x.uri !== j.uri)];
        buscar(true);
        // Qué hacer con lo que se abrió. «Borrar» solo si REX copió el archivo entero.
        const nota = !j.uri.startsWith("file://") ? "Se juega desde tu archivo: no lo borres ni lo muevas." : r.entero ? "✓ REX guardó su copia. Ya puedes borrar el archivo que abriste." : "";
        if (consolaDe(j)) { tab = consolaDe(j); pintar(); ficha(j, nota); } else preguntarConsola(j);
      } else if (r.tipo === "ps3") mensaje(`✓ Quedó en «${r.carpeta}». Ábrelo desde ARMSX3 eligiendo esa carpeta.`, "ok");
      else if (r.tipo === "importar") {
        ir("telefono");
        const p = R.importar(ruta, false, clave);
        // Quien llegó por «Abrir con REX» no estaba en esa pestaña: el fallo se le muestra en una hoja.
        if (ruta === deFuera) p?.then(() => {
          const m = $("#impMsg");
          if (!m.classList.contains("mal")) return;
          hoja(`<h2>${/^No reconocí/.test(m.textContent) ? "Ahí no hay un juego que REX conozca. No cambié nada" : esc(m.textContent)}</h2><button class="b primario ancho" data-a="otro">📄 Abrir otro</button>`, () => abrirArchivo());
        });
      }
      else if (r.tipo === "apk") { ir("telefono"); R.instalarApk(ruta); }
      return r.tipo === "juego" || r.tipo === "ps3";
    } catch (e) { mensaje(String(e) === "Cancelado" ? "Cancelado." : String(e), "mal"); }
    finally { luz?.release(); trabajando = false; $("#psProg").hidden = $("#psCancelar").hidden = true; mirarAbrirCon(); }
  }

  async function abrirArchivo(dada, clave) {
    let ruta = dada;
    if (!ruta) {
      // La explicación del selector de archivos sale solo la primera vez.
      if (!leer("sabeAbrir", false)) {
        if (!(await explicar(["Escoge tu juego", "Sirve el archivo tal como lo descargaste: .zip, .rar, .7z, .iso, .cso, .chd…", "Descargas › FIFA.zip"], "Si no lo ves, toca ☰ arriba y entra en «Descargas»."))) return;
        guardar("sabeAbrir", true);
      }
      try {
        await inv("play_elegir_carpeta", { para: "archivo" });
        for (let i = 0; i < 1500; i++) {
          await pausa(400);
          const e = await inv("play_estado");
          if (!e.eligiendo) { ESTADO = e; ruta = e.archivo; break; }
        }
      } catch (e) { return aviso(String(e), true); }
    }
    if (!ruta) return;
    ruta = typeof ruta === "string" ? ruta : ruta.path;
    await seguir(c => inv("play_archivo", { ruta, clave: c }), ruta, clave);
  }

  async function abrirZip(j) {
    // Solo se ofrece borrar un .zip que de verdad quedó preparado.
    if (await seguir(c => inv("play_descomprimir", { uri: j.uri, nombre: j.nombre, clave: c }))) { zipUsado = { uri: j.uri, nombre: j.nombre }; $("#psBorrarZip").hidden = false; }
  }

  /* ---------------- «Abrir con REX»: siempre con una hoja antes, nada se copia sin ese toque ---------------- */
  let deFuera = "";
  async function mirarAbrirCon() {
    if (trabajando) return; // se vuelve a pedir al terminar
    const a = await inv("abrir_con").catch(() => null);
    if (!a) return;
    hoja(`<h2>¿Abrir «${esc(a.nombre || "este archivo")}» en REX?${a.bytes ? " · " + mb(a.bytes) : ""}</h2><p class="ayuda">REX hace su copia; después puedes borrar la descarga.</p>
      <button class="b primario ancho" data-a="abrir">📄 Abrirlo</button>`, x => { if (x === "abrir") { deFuera = a.uri; R.abrirPlay(a.uri); } });
  }
  R.TAURI.event.listen("abrir-con", mirarAbrirCon);
  setTimeout(mirarAbrirCon, 400);

  // «Agregar juego» de siempre recibió uno de PlayStation: sigue por aquí.
  R.abrirPlay = async (ruta, clave) => { await $("#btnPlay").onclick(); abrirArchivo(ruta, clave); };

  // Al volver del navegador, una sola vez: abrir lo que bajó (sin preguntar de dónde salió).
  let fueABajar = false;
  function alVolverDeBajar() {
    if (document.visibilityState !== "visible") { fueABajar = true; return; }
    if (!fueABajar) return;
    document.removeEventListener("visibilitychange", alVolverDeBajar);
    document.querySelectorAll("dialog.psHoja[open]").forEach(x => x.close());
    hoja(`<h2>¿Ya lo bajaste?</h2><button class="b primario ancho" data-a="abrir">📄 Abrirlo</button>`,
      x => x === "abrir" && abrirArchivo());
  }

  function conseguir() {
    const enlace = (t, u, gratis) => `<button class="b ancho" data-url="${esc(u)}"${gratis ? " data-gratis=1" : ""}>🔗 ${esc(t)}</button>`;
    const d = document.createElement("dialog");
    d.className = "hoja psHoja";
    d.innerHTML = `<div class="tarjeta"><h2>🛍 Conseguir juegos</h2>
      <h3>Juegos gratis hechos por la comunidad</h3>
      ${GRATIS.map(([c, t, l]) => `<div class="psPaso"><b>${c}</b>${t ? `<p class="ayuda">${t}</p>` : ""}${l.map(x => enlace(...x, true)).join("")}</div>`).join("")}
      <h3>Usa tus propios discos</h3>
      ${DISCOS.map(([c, pasos, u]) => `<div class="psPaso"><b>${c}</b><ol class="psPasos">${pasos.map(x => `<li>${x}</li>`).join("")}</ol>${enlace("Ver la guía oficial", u)}</div>`).join("")}
      <p class="ayuda">¿Ya bajaste uno?</p><button class="b primario ancho" data-x="abrir">📄 Abrir un juego</button>
      <button class="b ancho" data-x="cerrar">Cerrar</button></div>`;
    d.onclose = () => d.remove();
    d.onclick = e => {
      const b = e.target.closest("button");
      if (b?.dataset.url) {
        if (b.dataset.gratis) { fueABajar = false; document.addEventListener("visibilitychange", alVolverDeBajar); }
        return inv("plugin:opener|open_url", { url: b.dataset.url }).catch(x => aviso(String(x), true));
      }
      if (e.target === d || b?.dataset.x) d.close();
      if (b?.dataset.x === "abrir") abrirArchivo();
    };
    document.body.appendChild(d);
    d.showModal();
  }

  function preguntarConsola(j) {
    hoja(`<h2>¿De qué consola es?</h2><p class="ayuda">REX no puede saberlo mirando «${esc(j.nombre)}». Solo pregunta una vez.</p>
      ${CONSOLAS.slice(0, 4).map(([c, n]) => `<button class="b ancho" data-a="${c}">${n}</button>`).join("")}`, c => {
      if (c === "cerrar") return;
      guardar("consola", { ...leer("consola", {}), [j.uri]: c });
      tab = c; pintar(); ficha(j);
    });
  }

  /* ---------------- calidad antes de jugar ---------------- */
  const CALIDADES = [["ahorro", "🪶", "Celular flojo", "Lo más fluido"], ["equilibrado", "⚖️", "Equilibrado", "Bien y bonito"], ["bonito", "✨", "Bonito", "Más detalle"], ["gusto", "🎛", "A mi gusto", "Tú decides"]];
  const AYUDA = { mucho: "Ayuda mucho", algo: "Ayuda algo", poco: "Ayuda poco", imagen: "Solo se ve mejor" };
  // Cómo va cada juego de PS2 en el motor de REX (Play!), por serie exacta. Fuente: las fichas de
  // https://github.com/jpd002/Play-Compatibility (título, texto y etiquetas). Solo avisa, nunca impide.
  const PS2_BIEN = "SLES-50011 SLUS-20591 SLUS-20779 SLUS-20998 SLUS-21227".split(" ");
  const PS2_ARMSX2 = "SLUS-21441 SLUS-21678 SLES-55673 SLES-54203 SLES-52563 SLUS-21954 SCUS-97399 SCES-53133 SCUS-97481 SCES-54206".split(" ");
  // Equilibrado dibuja la PSP al doble: con una gráfica floja (Adreno 610 = 34) se empieza por lo fluido.
  const floja = () => TEL?.piezas?.find(p => p.id === "grafica")?.puntos < 40;
  const recomendada = c => { const n = nivelDe(c); return n === undefined || n === 2 && !floja() ? "equilibrado" : n >= 3 ? "bonito" : "ahorro"; };
  // Con poca memoria libre también conviene: la página de REX ocupa cientos de MB.
  const liviano = (c, libre) => leer("liviano", null) ?? ((nivelDe(c) ?? 3) <= 1 || (dentro(c) && libre < 2560));

  const trucos = () => leer("trucos", true);
  const COMO = {
    psp: "Si REX tiene tu carpeta de PPSSPP, lo deja listo solo.",
    ps2: "Una sola vez, en ARMSX2: Ajustes › PINE (control remoto) › Activar PINE.",
  };

  /** PS1, PSP y PS2 se juegan dentro de REX (PS2 solo en celulares de 64 bits). */
  let ps2Sirve = true, ps3Puede;
  inv("ps3_puede").then(x => { ps3Puede = x; }).catch(() => {});
  const dentro = c => c === "ps1" || c === "psp" || (c === "ps2" && ps2Sirve);
  async function opciones(c) {
    try { return await inv(dentro(c) ? "ps1_opciones" : "play_opciones", { consola: c }); } catch { return []; }
  }
  const prefs = (j, c) => leer("juego", {})[j.uri] || { c: recomendada(c), base: recomendada(c), aj: {} };
  const ponerPrefs = (j, p) => guardar("juego", { ...leer("juego", {}), [j.uri]: p });
  /** Lo que diga el juego; si no dice nada, lo elegido bajo la barra de consolas. */
  const motorDe = (p, c) => ((p.motor || motorGeneral(c)) === "rex" ? "rex" : null);
  /** El valor de cada ajuste según la calidad elegida. */
  // `hd`: ese juego tiene paquete de texturas HD; queda encendido en cualquier calidad, salvo que se apague a mano.
  const valores = (ops, p) => Object.fromEntries(ops.map(o => [o.id, String((p.c === "gusto" ? p.aj[o.id] : null) ?? (p.hd && o.id === "texture_replacement" ? "enabled" : o[p.c === "gusto" ? p.base : p.c]))]));
  /** PS2 con .cue: el disco es la primera pista. */
  const disco = (j, c) => (c !== "ps1" && /\.cue$/i.test(j.nombre) ? j.archivos[1]?.uri || j.uri : j.uri);
  const ajusteArgs = (j, c) => ({ consola: c, serie: j.serie, uri: disco(j, c) });

  /** Dibujo de los botones de cada consola: PSP una palanca y sin L2 ni R2; PS2 dos palancas. */
  function controles(c) {
    const psp = c === "psp";
    const t = (x, y, s) => `<text x="${x}" y="${y}">${s}</text>`;
    const boton = (x, y, s) => `<circle cx="${x}" cy="${y}" r="12"/>${t(x, y + 4, s)}`;
    const pastilla = (x, y, w, s) => `<rect x="${x}" y="${y}" width="${w}" height="18" rx="9"/>${t(x + w / 2, y + 13, s)}`;
    const palanca = x => `<circle cx="${x}" cy="125" r="18"/><circle cx="${x}" cy="125" r="8"/>`;
    return `<details class="psControles"><summary>🎮 Controles</summary>
      <svg viewBox="0 0 300 150" role="img" aria-label="Botones de ${nombreDe(c)}">
        ${psp ? pastilla(20, 4, 60, "L") + pastilla(220, 4, 60, "R") : pastilla(20, 4, 44, "L2") + pastilla(68, 4, 44, "L1") + pastilla(188, 4, 44, "R1") + pastilla(236, 4, 44, "R2")}
        <path d="M42 48h16v16h16v16H58v16H42V80H26V64h16z"/>
        ${boton(250, 49, "△")}${boton(272, 72, "○")}${boton(250, 95, "✕")}${boton(228, 72, "□")}
        ${pastilla(102, 62, 46, "SELECT")}${pastilla(154, 62, 46, "START")}
        ${psp ? palanca(70) : c === "ps2" ? palanca(105) + palanca(195) : ""}
      </svg>
      <p class="ayuda">✋ Muévelos dentro del juego en ☰ → Controles.</p><p class="ayuda">🎮 También sirve un mando.</p><p class="ayuda">⏩ y botones propios, ahí mismo.</p></details>`;
  }

  async function ficha(j, nuevo = "") {
    const c = consolaDe(j);
    if (c === "ps2") ps2Sirve = await inv("ps1_estado", { consola: c }).then(x => x.sirve !== false, () => true);
    const ops = await opciones(c);
    let p = prefs(j, c);
    // El motor elegido no se pierde al cambiar la calidad.
    const poner = q => { p = { ...q, motor: q.motor ?? p.motor, hd: q.hd ?? p.hd }; ponerPrefs(j, p); };
    const hayRex = !!NUESTRO[c] && dentro(c);
    const n = nivelDe(c);
    const d = document.createElement("dialog");
    d.className = "hoja psHoja";
    document.body.appendChild(d);
    let lista = false, abierto = false, mas = false, partidas = "", pedidas = false;
    // Texturas HD: solo PSP dentro de REX. `hd` = ya hay paquete; `hdVa` = lo que dice mientras lo pone.
    const serieHd = c === "psp" ? j.serie || "" : "";
    let hd = false, hdVa = "";
    // La sinopsis vive fuera de dibujar(): se vuelve a colocar, sin pedirla otra vez.
    const caja = document.createElement("div");
    const F = window.REX_FICHA;
    // Juegos de antes de la copia grande: el arte del disco se saca una vez más. Si la portada la puso
    // la persona no hay original, y se ve la chica.
    let delDisco = null;
    const sacar = k => pideArte(j) ? async () => {
      const d = (await (delDisco = delDisco || inv("play_arte", { uri: j.uri, nombre: j.nombre })))[k];
      return d ? bytesDe(d) : null;
    } : null;
    const ponerBanner = F.banner(d, "c:" + clavePortada(j), { f: sacar("fondo"), p: portada(j) ? null : sacar("icono") });
    const contar = () => {
      if (pedidas || !["ps1", "psp", "ps2"].includes(c) || !(dentro(c) || ESTADO[c])) return;
      pedidas = true;
      inv("guardadas_lista", { juego: { consola: c, id: idDe(j), serie: j.serie || "" }, todas: false })
        .then(l => { if (!Array.isArray(l)) return; partidas = String(l.length); F.dato(d, "Partidas", partidas); }).catch(() => {});
    };
    d.addEventListener("toggle", e => { if (e.target.classList.contains("psMas")) mas = e.target.open; }, true);
    let deTel = null;
    const dibujar = () => {
      const v = valores(ops, p), antes = d.firstElementChild?.scrollTop || 0;
      const carpeta = c === "ps2" && !dentro(c);
      const aparte = c === "psp" ? "Abrir con PPSSPP (app aparte)" : c === "ps2" && ps2Sirve ? "Abrir con ARMSX2 (más compatible, pide tu BIOS)" : "";
      const serie = c === "ps2" && ps2Sirve ? j.serie : "";
      const va = PS2_ARMSX2.includes(serie) ? ["Este juego suele ir mejor con ARMSX2", "justo"] : PS2_BIEN.includes(serie) ? ["Este juego va bien con el motor de REX", "ok"] : null;
      const primeroAparte = va?.[1] === "justo";
      const boton = aparte ? `<button class="b ancho" data-a="aparte">${aparte}</button>` : "";
      const img = portada(j) || ARTE?.[clavePortada(j)]?.icono;
      d.innerHTML = `<div class="tarjeta">
        <div class="psCabeza">${F.cabeza({ img, fondo: ARTE?.[clavePortada(j)]?.fondo, nombre: nombre(j), datos: [["Consola", nombreDe(c)], ["Peso", mb(j.bytes)], ["Serie", j.serie], ["Partidas", partidas]] })}</div>
        <button class="b primario ancho psJugar" data-a="jugar">▶ Jugar</button>
        ${n === undefined ? "" : `<p class="psNivel ${NIVEL[n][1]}">Tu celular: ${NIVEL[n][0]}</p>`}
        <ul class="psAvisos" hidden></ul>
        ${va ? `<p class="psNivel ${va[1]}">${va[0]}</p>` : ""}
        ${c === "psp" ? '<button class="b ancho" data-a="amigos">👥 Jugar con amigos</button>' : ""}
        ${nuevo ? `<p class="ayuda">${nuevo}</p>` : ""}
        ${primeroAparte ? '<p class="ayuda">Si va mal, en «Más opciones» puedes abrirlo con ARMSX2.</p>' : ""}
        ${hayRex ? `<div class="psCalidad">${[["rex", esc(NUESTRO[c])], [MOTOR[c].otro, MOTOR[c].nombre]].map(([k, t]) => `<button class="b${motorDe(p, c) === (k === "rex" ? k : null) ? " primario" : ""}" data-m="${k}" aria-pressed="${motorDe(p, c) === (k === "rex" ? k : null)}"><b>${t}</b></button>`).join("")}</div>
        <p class="ayuda">Esto cambia solo este juego. ${c === "ps2" ? "Tus partidas, también las rápidas, sirven en los dos." : "Tus partidas sirven en los dos. Las partidas rápidas son de cada motor."}</p>` : ""}
        <div class="fcSitio"></div>
        ${serieHd ? `<div class="psCalidad"><button class="b" data-a="hd"${hdVa ? " disabled" : ""}>🖼 ${hd ? "Cambiar texturas HD" : "Poner texturas HD"}</button>${hd ? `<button class="b" data-a="sinhd"${hdVa ? " disabled" : ""}>Quitar texturas HD</button>` : ""}</div>
        <p class="ayuda psHd" role="status">${hdVa || (hd ? "Este juego tiene un paquete de texturas HD." : "Si tienes el .zip de un paquete de texturas de este juego, ponlo aquí. REX no baja ni recomienda paquetes.")}</p>` : ""}
        ${ops.length ? `<button class="b ancho" data-a="plegar" aria-expanded="${abierto}">⚙ Calidad: ${CALIDADES.find(x => x[0] === p.c)?.[2] || "Equilibrado"} ${abierto ? "▾" : "▸"}</button>` : ""}
        ${abierto ? `<div class="psCalidad">${CALIDADES.map(([k, i, t, s]) => `<button class="b${p.c === k ? " primario" : ""}" data-c="${k}" aria-pressed="${p.c === k}"><i>${i}</i><b>${t}</b><small>${s}</small></button>`).join("")}</div>
        <button class="b ancho" data-a="lista">${lista ? "Ocultar los ajustes" : "Ver todos los ajustes"}</button>
        ${lista ? `<div class="psAjustes">${ops.map(o => `<label><span><b>${esc(o.nombre)}</b> <em class="${esc(o.ayuda)}">${AYUDA[o.ayuda] || esc(o.ayuda)}</em></span>
          <small>${esc(o.explica)}</small><select data-o="${esc(o.id)}">${o.valores.map(x => `<option value="${esc(x.v)}"${String(x.v) === v[o.id] ? " selected" : ""}>${esc(x.t)}</option>`).join("")}</select></label>`).join("")}
          <button class="b ancho" data-a="recomendado">↺ Volver a lo recomendado</button></div>` : ""}` : ""}
        ${carpeta && !ESTADO[c] ? `<div class="psPaso"><b>Paso recomendado (una sola vez)</b><p class="ayuda">Para que REX ponga estos ajustes, escoge la carpeta de datos de ARMSX2. La que trae de fábrica Android no deja tocarla.</p>
          <button class="b" data-a="carpeta">📁 Elegir la carpeta de ARMSX2</button></div>` : ""}
        ${carpeta && ESTADO[c] ? `<p class="ayuda">REX pondrá los ajustes en «${esc(ESTADO[c])}» y guarda una copia de lo que había. <button class="psEnlace" data-a="carpeta">Cambiar carpeta</button> · <button class="psEnlace" data-a="deshacer">Dejar como estaba</button></p>` : ""}
        ${c === "ps3" ? `${ps3Puede === false ? `<p class="psNivel mal">Este celular no puede con PS3: su procesador no trae unas instrucciones que el emulador necesita. No se arregla con ajustes.</p>` : ""}<div class="psPaso"><b>Para PS3</b><p class="ayuda">PS3 no corre dentro de REX. Hace falta: 1) la app gratis ARMSX3; 2) el firmware de PS3, que pones tú; 3) un celular de los más potentes. Aun así, muchos juegos van lentos o no abren.</p><p class="ayuda">La calidad se cambia en los ajustes de ARMSX3. Los trucos en vivo de PS3 todavía no están.</p></div>` : ""}
        ${dentro(c) ? `${controles(c)}<p class="ayuda">⚡ Trucos: toca el rayo dentro del juego.</p>` : `${c === "ps3" ? "" : `<label class="psLiviano"><input type="checkbox" data-trucos${trucos() ? " checked" : ""}><span><b>⚡ Trucos en vivo</b><small>Una burbuja encima del juego para poner vida, dinero o balas infinitas. ${COMO[c]} Si la apagas, los trucos que dejaste encendidos los pone el propio emulador.</small></span></label>`}`}
        <details class="psMas"${mas ? " open" : ""}><summary>Más opciones: ${[["ps1", "psp", "ps2"].includes(c) && "partidas", c !== "ps3" && "cerrar apps", aparte && "otro emulador", "nombre, portada o borrar"].filter(Boolean).join(", ")}</summary>
        ${c === "ps3" ? "" : `<label>Cerrar las otras apps antes de jugar<select data-cerrar>${[["", "Preguntar si falta memoria"], ["siempre", "Siempre"], [hoyCerrar(), "Solo hoy"], ["no", "Nunca"]]
          .map(([v, t]) => `<option value="${esc(v)}"${leer("cerrarapps", "") === v ? " selected" : ""}>${t}</option>`).join("")}</select></label>`}
        ${c === "ps3" ? "" : `<label class="psLiviano"><input type="checkbox" data-liviano${liviano(c, deTel?.libre_mb) ? " checked" : ""}><span><b>Modo liviano</b><small>${dentro(c) ? "El resto de REX se cierra mientras juegas para dejarle la memoria al juego. Al salir vuelve solo, en unos segundos." : "REX se cierra al abrir el juego para dejarle la memoria."}</small></span></label>`}
        ${c === "ps2" && ps2Sirve && !va ? '<p class="ayuda">El motor de REX es nuevo: si un juego no abre o va lento, prueba con ARMSX2.</p>' : ""}
        ${aparte ? `${boton}
        ${ESTADO[c] ? `<p class="ayuda">Carpeta de ${c === "psp" ? "PPSSPP" : "ARMSX2"}: «${esc(ESTADO[c])}». <button class="psEnlace" data-a="carpeta">Cambiar</button> · <button class="psEnlace" data-a="deshacer">Dejar como estaba</button></p>`
          : c === "ps2" ? '<p class="ayuda"><button class="psEnlace" data-a="carpeta">Elegir la carpeta de ARMSX2</button> para que REX le ponga tus ajustes.</p>' : ""}` : ""}
        ${["ps1", "psp", "ps2"].includes(c) ? '<button class="b ancho" data-a="partida">💾 Cambiar mi partida</button>' : ""}
        ${c === "psp" ? '<button class="b ancho" data-a="traer">⬇ Traer mis partidas de PPSSPP</button>' : ""}
        ${["ps1", "psp", "ps2"].includes(c) && dentro(c) ? '<button class="b ancho" data-a="pc">💻 Pasar mis partidas al PC o traerlas</button>' : ""}
        ${c === "psp" && /\.iso$/i.test(j.nombre) ? `<button class="b ancho" data-a="cso">🗜 Hacer más liviano · ocupa ${mb(j.bytes)}</button>` : ""}
        ${j.consola ? "" : '<button class="b ancho" data-a="consola">¿Otra consola?</button>'}
        <small>Este juego</small>
        <div class="psEste"><button class="b" data-a="nombre">✏️ Nombre</button><button class="b" data-a="portada">🖼 Portada</button>
          <button class="b" data-a="quitar">🙈 Quitar de la lista</button><button class="b peligro" data-a="borrar">🗑 Borrar juego · ${mb(j.bytes).replace(" ", "&nbsp;")}</button></div>
        </details>
        <button class="b ancho" data-a="cerrar">Cerrar</button>
      </div>`;
      d.querySelector(".fcSitio").replaceWith(caja);
      ponerBanner();
      d.firstElementChild.scrollTop = antes;
      avisos();
    };
    const avisos = () => {
      const u = d.querySelector(".psAvisos");
      if (!u || !deTel) return;
      const li = d.querySelector("[data-liviano]"); if (li) li.checked = liviano(c, deTel.libre_mb);
      const l = [deTel.bateria_ahorro && "El ahorro de batería está encendido: el juego irá más lento. Apágalo para jugar.",
        deTel.libre_mb < 1024 && "Queda menos de 1 GB de memoria libre: cierra otras apps.",
        deTel.caliente && "El celular está caliente: déjalo descansar o quítale la funda."].filter(Boolean);
      u.hidden = !l.length;
      u.innerHTML = l.map(x => `<li>⚠️ ${x}</li>`).join("");
    };
    const delJuego = async () => {
      if (!dentro(c) || !d.open) return;
      const id = idDe(j), r = await inv("ps1_ajustes", { consola: c, id }).catch(() => null);
      const visto = leer("delJuego", {}), ahora = JSON.stringify(r);
      // Solo si cambió desde la última vez: lo que se elija después en la ficha manda.
      if (!r || visto[c + id] === ahora) return;
      guardar("delJuego", { ...visto, [c + id]: ahora });
      const aj = r.ajustes && Object.keys(r.ajustes).length ? { ...r.ajustes } : null;
      if (aj) { delete aj.rex_amigos; delete aj.rex_mac; }
      poner(aj ? { c: "gusto", base: CALIDADES.some(x => x[0] === r.calidad && x[0] !== "gusto") ? r.calidad : p.base, aj } : { c: r.calidad || p.c, base: r.calidad || p.base, aj: {} });
      dibujar();
    };
    const alVolver = () => { if (document.visibilityState === "visible") delJuego(); };
    document.addEventListener("visibilitychange", alVolver);
    d.onclose = () => { document.removeEventListener("visibilitychange", alVolver); d.remove(); };
    d.onchange = e => {
      if (e.target.hasAttribute("data-cerrar")) return guardar("cerrarapps", e.target.value);
      if (e.target.hasAttribute("data-liviano")) return guardar("liviano", e.target.checked);
      if (e.target.hasAttribute("data-trucos")) return guardar("trucos", e.target.checked);
      const o = e.target.dataset.o;
      if (!o) return;
      poner({ c: "gusto", base: p.base, aj: { ...valores(ops, p), [o]: e.target.value } });
      dibujar();
    };
    d.onclick = async e => {
      if (e.target === d) return d.close();
      const k = e.target.closest("[data-c]")?.dataset.c;
      if (k) {
        if (k === "gusto") { poner({ c: "gusto", base: p.base, aj: valores(ops, p) }); lista = true; }
        else poner({ c: k, base: k, aj: {} });
        return dibujar();
      }
      const m = e.target.closest("[data-m]")?.dataset.m;
      if (m) { poner({ ...p, motor: m === motorGeneral(c) ? "" : m }); return dibujar(); }
      const a = e.target.closest("[data-a]")?.dataset.a;
      if (a === "cerrar") d.close();
      if (a === "borrar") { d.close(); borrar(j); }
      if (a === "quitar") { d.close(); quitar(j); }
      if (a === "nombre") { d.close(); cambiarNombre(j); }
      if (a === "plegar") { abierto = !abierto; dibujar(); }
      if (a === "lista") { lista = !lista; dibujar(); }
      if (a === "recomendado") { const r = recomendada(c); poner({ c: r, base: r, aj: {} }); dibujar(); }
      if (a === "cso") { d.close(); alivianar(j); }
      if (a === "amigos") { d.close(); conAmigos(j, c, ops, p); }
      if (a === "hd") await ponerHd();
      if (a === "sinhd") {
        if (!confirmarHd) { confirmarHd = true; e.target.closest("button").textContent = "¿Borrarlas? Toca otra vez"; return; }
        try { await inv("psp_texturas_quitar", { serie: serieHd }); marcarHd(false); aviso("Texturas HD quitadas"); }
        catch (x) { aviso(String(x), true); }
      }
      if (a === "pc") { d.close(); partidasPC(j); }
      if (a === "carpeta") { await elegir(c); if (d.open) dibujar(); }
      if (a === "deshacer") {
        try { aviso((await inv("play_deshacer", ajusteArgs(j, c))) ? "Listo: quedó como estaba" : "REX no había cambiado nada"); }
        catch (x) { aviso(String(x), true); }
      }
      if (a === "portada") { d.close(); ponerPortada(j); }
      if (a === "consola") { d.close(); preguntarConsola(j); }
      if (a === "jugar") { d.close(); jugar(j, c, ops, p); }
      if (a === "aparte") { d.close(); conOtra(j, c, p); }
      if (a === "traer") {
        if (!ESTADO.psp && !(await elegir("psp"))) return;
        try {
          const r = await inv("guardadas_traer");
          aviso(`Traje ${r.traidas} partidas.${r.saltadas ? ` ${r.saltadas} no las toqué: en REX ya hay una igual o más nueva.` : ""}`);
          if (d.open) dibujar();
        } catch (x) { aviso(String(x), true); }
      }
      if (a === "partida") { d.close(); editarPartida(j, c); }
    };
    let confirmarHd = false;
    const marcarHd = si => {
      const aj = { ...p.aj };
      delete aj.texture_replacement;
      hd = si; confirmarHd = false;
      poner({ ...p, aj, hd: si });
      dibujar();
    };
    /** Elegir el .zip con el selector de Android y sacarlo, preguntando antes de reemplazar. */
    async function ponerHd() {
      let soltar;
      try {
        await inv("play_elegir_carpeta", { para: "archivo" });
        let uri = "";
        for (let i = 0; i < 600; i++) {
          await pausa(600);
          const e = await inv("play_estado");
          if (!e.eligiendo) { uri = e.archivo; break; }
        }
        if (!uri) return;
        if (hd && (await preguntar('<h2>Ya hay un paquete</h2><p class="ayuda">¿Lo cambio por este?</p><button class="b primario ancho" data-a="si">Cambiarlo</button>')) !== "si") return;
        hdVa = "Poniendo las texturas…"; dibujar();
        soltar = await R.TAURI.event.listen("texturas-avance", x => { hdVa = `Poniendo las texturas… ${x.payload} %`; const t = d.querySelector(".psHd"); if (t) t.textContent = hdVa; });
        await inv("psp_texturas_poner", { uri, serie: serieHd, reemplazar: hd });
        hdVa = ""; marcarHd(true);
        aviso("Texturas HD puestas. Se ven al jugar dentro de REX.");
      } catch (x) { hdVa = ""; aviso(String(x), true); dibujar(); }
      finally { soltar?.(); }
    }
    dibujar();
    d.showModal();
    if (serieHd) inv("psp_texturas", { serie: serieHd }).then(x => { hd = x; if (x !== !!p.hd) poner({ ...p, hd: x }); if (d.open) dibujar(); }).catch(() => {});
    ponerBanner();
    F.sinopsis(caja, { clave: "c:" + clavePortada(j), id: null, nombre: nombre(j), consola: /^ps([1-4]|p)$/.test(c) ? c : "" });
    contar();
    delJuego();
    inv("play_telefono").then(t => { deTel = t; avisos(); }).catch(() => {});
    if (c === "psp" || c === "ps2") inv("play_estado").then(e => { ESTADO = e; if (d.open) { dibujar(); contar(); } }).catch(() => {});
  }

  /* ---------------- hacer más liviano (.iso → .cso) ---------------- */
  let pintarCso = null;
  R.TAURI.event.listen("cso-avance", e => pintarCso?.(e.payload));
  /** La copia nueva se queda con las partidas, el nombre, la portada y los ajustes del juego. */
  function heredar(j, nuevo) {
    idDe(j);
    const ids = leer("ids", {});
    guardar("ids", { ...ids, [nuevo.uri]: ids[j.uri] });
    for (const k of ["portada", "nombres"]) {
      const v = leer(k, {}), x = v[clavePortada(j)];
      if (x) guardar(k, { ...v, [clavePortada(nuevo)]: x });
    }
    const aj = leer("juego", {})[j.uri];
    if (aj) ponerPrefs(nuevo, aj);
    if (leer("ultimo", "") === j.uri) guardar("ultimo", nuevo.uri);
  }
  async function alivianar(j) {
    if (pintarCso) return aviso("Espera a que termine el juego que se está comprimiendo");
    const d = document.createElement("dialog");
    d.className = "hoja psHoja";
    d.innerHTML = `<div class="tarjeta"><h2>Haciendo más liviano ${esc(nombre(j))}</h2><div class="barraProg grande" style="--p:0"><i></i></div>
      <p class="ayuda">Comprimiendo… 0 %</p><p class="ayuda">Deja REX abierto. Tu .iso no se toca.</p><button class="b ancho">Cancelar</button></div>`;
    document.body.appendChild(d);
    const cancelar = () => inv("play_cso_cancelar").catch(() => {});
    d.querySelector("button").onclick = cancelar;
    d.oncancel = e => { e.preventDefault(); cancelar(); };
    pintarCso = a => {
      d.querySelector(".barraProg").style.setProperty("--p", a.pct / 100);
      d.querySelector(".ayuda").textContent = `${a.fase === "comprobando" ? "Comprobando la copia" : "Comprimiendo"}… ${a.pct} %`;
    };
    d.showModal();
    const luz = await navigator.wakeLock?.request("screen").catch(() => null);
    let r, mal = "";
    try { r = await inv("play_cso_hacer", { uri: j.uri, nombre: j.nombre }); }
    catch (e) { mal = String(e); }
    pintarCso = null; luz?.release(); d.close(); d.remove();
    if (mal) return aviso(mal === "Cancelado" ? "Cancelado: tu juego quedó igual" : porque(mal), mal !== "Cancelado");
    heredar(j, { ...j, nombre: r.nombre, uri: r.uri });
    buscar(true);
    hoja(`<h2>Listo: ahora ocupa ${mb(r.bytes)}</h2><p class="ayuda">Antes ocupaba ${mb(j.bytes)}. REX comprobó la copia entera y es igual al original.</p>
      ${r.aparte ? '<p class="ayuda">La copia quedó en la carpeta de REX.</p>' : ""}
      <p class="ayuda">¿Borro el .iso para liberar espacio? No se puede recuperar.</p>
      <button class="b peligro ancho" data-a="si">🗑 Borrar el .iso</button><button class="b ancho" data-a="no">Dejar los dos</button>`, async a => {
      if (a !== "si") return;
      try {
        if (j.uri.startsWith("file://")) await inv("play_borrar_juego", { uri: j.uri });
        else await inv("play_borrar_archivos", { uris: [j.uri] });
      } catch (e) { return aviso(/^ES_PERMISO|SecurityException|UnsupportedOperation/.test(String(e)) ? "Android no deja que REX borre el .iso. Bórralo con la app Archivos." : String(e), true); }
      // La portada puede ir por nombre: la nueva ya tiene la suya.
      olvidar(j);
      guardar("ultimo", r.uri);
      aviso(`Liberaste ${mb(j.bytes - r.bytes)}`);
    });
  }

  /* ---------------- jugar con amigos (PSP, mismo wifi) ---------------- */
  /** La tarjeta de red de la PSP: distinta en cada celular y siempre la misma en este. */
  function miMac() {
    let m = leer("rexmac", "");
    if (!/^02[0-9a-f]{10}$/.test(m)) {
      m = "02" + Array.from(crypto.getRandomValues(new Uint8Array(5)), x => x.toString(16).padStart(2, "0")).join("");
      guardar("rexmac", m);
    }
    return m;
  }
  function conAmigos(j, c, ops, p) {
    const con = motorDe(p, "psp") ? NUESTRO.psp || "el de REX" : "PPSSPP";
    hoja(`<h2>👥 Jugar con amigos</h2><p class="ayuda">Los dos necesitan el mismo juego y el mismo wifi (o la zona wifi de uno). Dentro del juego entren a multijugador / Ad Hoc.</p>
      <p class="ayuda">Mejor si los dos usan el mismo motor. Tú usas ${esc(con)}.</p>
      <button class="b primario ancho" data-a="invitar">📣 Invitar</button><button class="b ancho" data-a="unirme">🔎 Unirme</button>`, async a => {
      if (a === "unirme") return unirme(j, c, ops, p);
      if (a !== "invitar") return;
      const ip = await inv("amigos_ip").catch(() => null);
      if (!ip) return aviso("Conéctate al wifi, o enciende la zona wifi de tu celular, y vuelve a tocar «Invitar».", true);
      hoja(`<h2>📣 Vas a invitar</h2><p class="ayuda">Abre el juego y dile a tu amigo que toque «Unirme». Si no te encuentra, que escriba esta dirección: <b data-no-traducir>${esc(ip)}</b></p>
        <button class="b primario ancho" data-a="si">▶ Abrir el juego</button>`, x => { if (x === "si") jugar(j, c, ops, p, { rex_amigos: "anfitrion:" + ip, rex_mac: miMac() }); });
    });
  }
  function unirme(j, c, ops, p) {
    const d = document.createElement("dialog");
    d.className = "hoja psHoja";
    document.body.appendChild(d);
    let hallados = null, mal = "", mano = "";
    const entrar = ip => { d.close(); jugar(j, c, ops, p, { rex_amigos: ip, rex_mac: miMac() }); };
    const dibujar = () => {
      d.innerHTML = `<div class="tarjeta"><h2>🔎 Unirme</h2>
        ${hallados === null ? '<p class="ayuda">Buscando en tu wifi…</p>'
          : hallados.map((h, i) => `<button class="b primario ancho" data-h="${i}"><span data-no-traducir>${esc(h.juego || "Juego")}</span> · celular de tu amigo</button>`).join("")
            || `<p class="ayuda">${mal ? esc(mal) : "No encontré a nadie. Revisa que tu amigo tocó «Invitar» y tiene el juego abierto, y que los dos están en el mismo wifi."}</p>`}
        ${hallados === null ? "" : '<button class="b ancho" data-a="otra">🔄 Buscar otra vez</button>'}
        <label class="ayuda">O escribe la dirección de tu amigo<input class="psNombre" inputmode="decimal" maxlength="15" placeholder="192.168.1.20" value="${esc(mano)}"></label>
        <button class="b ancho" data-a="mano">Entrar con esa dirección</button><button class="b ancho" data-a="cerrar">Cerrar</button></div>`;
    };
    const buscarAmigos = async () => {
      hallados = null; mal = ""; dibujar();
      try { hallados = await inv("amigos_buscar"); } catch (e) { hallados = []; mal = String(e); }
      if (d.open) dibujar();
    };
    d.oninput = e => (mano = e.target.value.trim());
    d.onclose = () => d.remove();
    d.onclick = e => {
      if (e.target === d) return d.close();
      const h = e.target.closest("[data-h]");
      if (h) return entrar(hallados[+h.dataset.h].ip);
      const a = e.target.closest("[data-a]")?.dataset.a;
      if (a === "cerrar") d.close();
      if (a === "otra") buscarAmigos();
      if (a === "mano") {
        const n = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(mano);
        if (!n || n.slice(1).some(x => +x > 255)) return aviso("Esa dirección no está bien. Se ve así: 192.168.1.20", true);
        entrar(mano);
      }
    };
    d.showModal();
    buscarAmigos();
  }

  /* ---------------- partidas con el PC ---------------- */
  const HACIA = { igual: "✓ iguales", traer: "⬇ nueva en el PC", llevar: "⬆ nueva en el teléfono", choque: "⚠ cambió en los dos" };
  const cuando = s => (s ? new Date(s * 1000).toLocaleString("es", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) : "no está");
  async function partidasPC(j) {
    const consola = consolaDe(j), serie = (j.serie || "").replace(/-/g, "");
    if (!serie) return aviso("Este juego no trae su número de serie: REX no sabe cuáles son sus partidas.", true);
    const p = R.pc();
    // Sin PC emparejado: lo explica y lleva a la pantalla de emparejar.
    if (!p?.llave) return window.REX_ENLACE?.hayPC();
    const pc = { base: p.base, llave: p.llave };
    aviso("Comparando las partidas…");
    let r;
    try { r = await inv("consola_comparar", { pc, consola, serie, id: idDe(j) }); } catch (e) { return aviso(String(e), true); }
    const pendientes = r.filas.filter(f => f.estado !== "igual");
    const resumen = r.abierto ? "" : r.repetida ? "En el PC hay dos juegos con la misma serie: REX no toca sus partidas." : !r.filas.length ? "Aún no hay partidas de este juego en ninguno de los dos." : pendientes.length ? "" : "Ya están iguales en los dos.";
    hoja(`<h2>💻 Partidas con el PC</h2>${r.abierto ? '<p class="ayuda"><b>El juego o su emulador está abierto en el PC.</b> Ciérralo para pasar sus partidas.</p>' : ""}
      ${resumen ? `<p class="ayuda">${resumen}</p>` : ""}
      <div class="lista filas">${r.filas.map(f => `<div class="fila-p ${f.estado}"><b data-no-traducir>${esc(f.titulo)}</b><small>${HACIA[f.estado]}</small><small>📱 ${cuando(f.cel)} · 💻 ${cuando(f.pc)}</small></div>`).join("")}</div>
      ${pendientes.length ? '<button class="b primario ancho" data-a="todo">🔄 Poner al día</button>' : ""}`, async a => {
      if (a !== "todo") return;
      let pasadas = 0;
      try {
        for (const f of pendientes) {
          let sentido = f.estado;
          if (sentido === "choque") {
            sentido = await preguntar(`<h2>Las dos cambiaron</h2><p class="ayuda"><b data-no-traducir>${esc(f.titulo)}</b></p><p class="ayuda">📱 ${cuando(f.cel)} · 💻 ${cuando(f.pc)}</p>
              <p class="ayuda">¿Con cuál te quedas? De la otra queda una copia.</p><button class="b primario ancho" data-a="llevar">📱 La del teléfono</button><button class="b ancho" data-a="traer">💻 La del PC</button>`);
            if (sentido !== "llevar" && sentido !== "traer") continue;
          }
          await inv("consola_pasar", { pc, consola, serie, id: idDe(j), carpeta: f.carpeta, sentido });
          pasadas++;
        }
      } catch (e) { return aviso(String(e), true); }
      aviso(pasadas ? `Listo: ${pasadas === 1 ? "1 partida al día" : pasadas + " partidas al día"}` : "No pasé ninguna partida");
    });
  }

  async function ponerPortada(j) {
    try {
      const r = await inv("plugin:dialog|open", { options: { multiple: false, directory: false, filters: [{ name: "Imagen", extensions: ["png", "jpg", "jpeg", "webp", "gif", "bmp"] }] } });
      if (!r) return;
      const original = await inv("imagen_leer", { ruta: typeof r === "string" ? r : r.path });
      const datos = await R.achicar(original, true);
      guardar("portada", { ...leer("portada", {}), [clavePortada(j)]: datos });
      await window.REX_FICHA.ponerGrande(`c:${clavePortada(j)}:p`, original);
      pintar();
    } catch (e) { aviso("No pude usar esa imagen: " + String(e), true); }
  }

  /* ---------------- cambiar la partida guardada ---------------- */
  const QUE = [["❤️", "Vida"], ["💰", "Dinero"], ["🔫", "Balas"], ["👤", "Jugador"], ["🔢", "Otro"]];
  const dia = s => (s ? new Date(s * 1000).toLocaleString("es", { dateStyle: "medium", timeStyle: "short" }) : "");

  function editarPartida(j, c) {
    const juego = { consola: c, id: idDe(j), serie: j.serie || "" };
    const d = document.createElement("dialog");
    d.className = "hoja psHoja";
    document.body.appendChild(d);
    d.onclose = () => d.remove();
    const E = { vista: "lista", todas: false, lista: null, mal: "", bien: "", p: null, que: 1, valor: "", tipo: 0, ficha: "", antes: "", copia: "", copias: [], res: null, nuevos: {}, ocupado: false };
    const de = () => ({ ...juego, cual: E.p?.cual ?? "" });
    // Lo guardado dentro de REX no pide carpeta.
    const conCarpeta = () => dentro(c) || ESTADO[c];

    async function hacer(f) {
      if (E.ocupado) return;
      E.ocupado = true; E.mal = E.bien = ""; dibujar();
      try { await f(); } catch (e) { E.mal = String(e); }
      E.ocupado = false;
      if (d.open) dibujar();
    }
    const cargar = () => hacer(async () => { E.lista = null; if (conCarpeta()) E.lista = await inv("guardadas_lista", { juego, todas: E.todas }); });
    const copias = async () => { E.copias = await inv("guardadas_copias", { juego: de() }); };

    function cuerpo() {
      if (!conCarpeta()) return `<div class="psPaso"><p class="ayuda">Primero elige la carpeta de ${c === "psp" ? "PPSSPP (la que tiene «PSP» dentro)" : "datos de ARMSX2"}.</p><button class="b" data-g="carpeta">📁 Elegir carpeta</button></div>`;
      if (E.vista === "lista") return `<h3>1. Elige la partida</h3>
        ${E.lista ? E.lista.map((p, i) => `<button class="b ancho psPartida" data-p="${i}"><b>${p.protegida ? "🔒 " : ""}${esc(p.titulo)}</b><small>${p.borrada ? "Borrada · volver a la copia · " : ""}${esc(p.nombre)} · ${Math.ceil(p.bytes / 1024)} KB${p.fecha ? " · " + dia(p.fecha) : ""}</small></button>`).join("") || '<p class="ayuda">No veo partidas de este juego. Guarda una vez dentro del juego.</p>' : ""}
        ${c === "ps1" ? "" : `<button class="b ancho" data-g="todas">${E.todas ? "Ver solo las de este juego" : "Ver todas"}</button>`}`;
      if (E.vista === "copias") return `<h3>Volver a una copia</h3><p class="ayuda">${c === "ps2" && !E.p?.cual.startsWith("rex:") ? "Vuelve la tarjeta de memoria entera, con todos sus juegos." : "Vuelve como estaba ese día."}</p>
        ${E.copias.map((x, i) => `<button class="b ancho" data-v="${i}">↶ ${dia(x.fecha)}</button>`).join("") || '<p class="ayuda">Todavía no hay copias.</p>'}
        <button class="b ancho" data-g="${E.p.borrada ? "lista" : "buscar"}">← Atrás</button>`;
      const cabeza = `<p class="ayuda"><b>${esc(E.p.titulo)}</b> · ${esc(E.p.nombre)}</p>`;
      if (E.p.protegida) return `${cabeza}<div class="psPaso"><b>🔒 Esta partida está protegida</b><p class="ayuda">Ábrelo desde REX con «Partida que se puede cambiar» en «Sí», guarda una vez dentro del juego y vuelve aquí. También puedes cambiarlo con la burbuja ⚡ y guardar: queda para siempre.</p></div><button class="b ancho" data-g="lista">← Otra partida</button>`;
      const jugador = E.que === 3;
      return `${cabeza}<h3>2. ¿Qué quieres cambiar?</h3>
        <div class="psQue">${QUE.map(([i, t], n) => `<button class="b${E.que === n ? " primario" : ""}" data-q="${n}"><i>${i}</i>${t}</button>`).join("")}</div>
        ${jugador ? `<label>Escribe 3 o más números de su ficha, en el orden en que se ven<input data-e="ficha" inputmode="numeric" placeholder="78 82 65 90" value="${esc(E.ficha)}"></label>`
          : `<label>Escribe el número que ves<input data-e="valor" inputmode="decimal" placeholder="500" value="${esc(E.valor)}"></label>
          <label>Tipo de número<select data-e="tipo">${[[0, "Automático"], [1, "Chico (hasta 255)"], [2, "Mediano (hasta 65535)"], [4, "Grande"], [5, "Con decimales"]].map(([v, t]) => `<option value="${v}"${E.tipo === v ? " selected" : ""}>${t}</option>`).join("")}</select></label>
          ${E.copias.length ? `<label>¿Salen muchos? Compara con una copia<select data-e="copia"><option value="">No comparar</option>${E.copias.map(x => `<option value="${esc(x.copia)}"${E.copia === x.copia ? " selected" : ""}>${dia(x.fecha)}</option>`).join("")}</select></label>
          ${E.copia ? `<label>En esa copia tenías<input data-e="antes" inputmode="decimal" value="${esc(E.antes)}"></label>` : ""}` : ""}`}
        <button class="b primario ancho" data-g="ver">🔍 Buscar en la partida</button>
        ${resultados()}
        <div class="fila"><button class="b" data-g="copias">↶ Volver a una copia</button><button class="b" data-g="lista">← Otra partida</button></div>
        <p class="nota">Algunos juegos revisan la partida y la rechazan si alguien la cambió. Si pasa, vuelve a la copia y hazlo con la burbuja ⚡ en vivo, guardando dentro del juego.</p>`;
    }

    function resultados() {
      const r = E.res;
      if (!r) return "";
      if (!r.lista.length) return '<p class="ayuda">No lo encontré. Revisa el número o prueba otro tipo.</p>';
      const entrada = (k, hoy) => `<input data-n="${k}" inputmode="decimal" placeholder="${esc(hoy)}" value="${esc(E.nuevos[k] ?? "")}" aria-label="Número nuevo en vez de ${esc(hoy)}">`;
      return `<h3>3. Cambia y guarda</h3>
        <p class="ayuda">${r.cuantos === 1 ? "Salió en un sitio." : `Salió en ${r.cuantos} sitios${r.cuantos > r.lista.length ? ` (muestro ${r.lista.length})` : ""}. Si son muchos, juega, haz que cambie, guarda y compara con la copia.`} Escribe el número nuevo.</p>
        ${r.ficha ? r.lista.map((x, i) => `<div class="psFicha"><small>Ficha ${i + 1}</small>${r.ficha.map((v, n) => entrada(`${x.d + n * x.sep}:${x.tipo}`, v)).join("")}</div>`).join("")
          : `${r.lista.length > 1 ? `<label>Poner este número en todos los de la lista<input data-e="todos" inputmode="decimal"></label>` : ""}
          <div class="psSitios">${r.lista.map((x, i) => `<label><span>Sitio ${i + 1}: ${x.valor}</span>${entrada(`${x.d}:${x.tipo}`, x.valor)}</label>`).join("")}</div>`}
        <button class="b primario ancho" data-g="guardar">💾 Cambiar y guardar</button>`;
    }

    function dibujar() {
      const antes = d.firstElementChild?.scrollTop || 0;
      d.innerHTML = `<div class="tarjeta"><h2>💾 Cambiar mi partida</h2><p class="psNivel justo">REX guarda una copia antes. Cierra el juego primero.</p>
        ${cuerpo()}
        ${E.ocupado ? '<p class="msg">Un momento…</p>' : ""}${E.mal ? `<p class="msg mal">${esc(E.mal)}</p>` : ""}${E.bien ? `<p class="msg ok">${esc(E.bien)}</p>` : ""}
        <button class="b ancho" data-g="cerrar">Cerrar</button></div>`;
      d.firstElementChild.scrollTop = antes;
    }

    const numero = t => { const n = Number(String(t).trim().replace(",", ".")); return String(t).trim() && Number.isFinite(n) ? n : null; };
    async function ver() {
      E.res = null; E.nuevos = {};
      if (E.que === 3) {
        const valores = E.ficha.split(/\D+/).filter(Boolean).map(Number);
        const lista = await inv("guardadas_ficha", { juego: de(), valores });
        E.res = { cuantos: lista.length, lista, ficha: valores };
        return;
      }
      const valor = numero(E.valor);
      if (valor === null) throw "Escribe el número que ves en el juego";
      let antes = null;
      if (E.copia) {
        if (numero(E.antes) === null) throw "Escribe cuánto tenías en esa copia";
        antes = { copia: E.copia, valor: numero(E.antes) };
      }
      E.res = await inv("guardadas_buscar", { juego: de(), valor, tipo: E.tipo, antes });
    }

    d.oninput = e => {
      const { e: campo, n } = e.target.dataset;
      if (n) E.nuevos[n] = e.target.value;
      if (campo === "todos") {
        d.querySelectorAll("[data-n]").forEach(i => { i.value = e.target.value; E.nuevos[i.dataset.n] = e.target.value; });
      } else if (campo === "tipo") E.tipo = +e.target.value;
      else if (campo === "copia") { E.copia = e.target.value; dibujar(); }
      else if (campo) E[campo] = e.target.value;
    };
    d.onclick = async e => {
      if (e.target === d) return d.close();
      const b = e.target.closest("button");
      if (!b) return;
      const { g, p, q, v } = b.dataset;
      if (g === "cerrar") return d.close();
      if (E.ocupado) return;
      if (g === "carpeta") { await elegir(c); return cargar(); }
      if (g === "todas") { E.todas = !E.todas; return cargar(); }
      if (g === "lista") { E.vista = "lista"; E.res = null; return cargar(); }
      if (g === "buscar") { E.vista = "buscar"; E.res = null; E.mal = E.bien = ""; return dibujar(); }
      if (p !== undefined) { E.p = E.lista[p]; E.vista = E.p.borrada ? "copias" : "buscar"; E.res = null; E.copia = ""; return hacer(copias); }
      if (q !== undefined) { E.que = +q; E.res = null; return dibujar(); }
      if (g === "ver") return hacer(ver);
      if (g === "copias") { E.vista = "copias"; return hacer(copias); }
      if (v !== undefined) return hacer(async () => {
        await inv("guardadas_volver", { juego: de(), copia: E.copias[v].copia });
        E.res = null; E.bien = "✓ Listo: volvió esa copia";
        if (E.p.borrada) { E.vista = "lista"; E.lista = await inv("guardadas_lista", { juego, todas: E.todas }); }
        else { await copias(); E.vista = "buscar"; }
      });
      if (g === "guardar") return hacer(async () => {
        const cambios = Object.entries(E.nuevos).filter(([, t]) => String(t).trim()).map(([k, t]) => {
          const [dir, tipo] = k.split(":").map(Number), valor = numero(t);
          if (valor === null) throw `«${t}» no es un número`;
          return { d: dir, tipo, valor };
        });
        if (!cambios.length) throw "Escribe al menos un número nuevo";
        await inv("guardadas_cambiar", { juego: de(), cambios });
        E.res = null; E.valor = ""; E.copia = ""; await copias();
        E.bien = "✓ Guardado. Abre el juego y carga tu partida.";
      });
    };
    dibujar();
    d.showModal();
    inv("play_estado").then(x => { ESTADO = x; cargar(); }).catch(() => cargar());
  }

  /* ---------------- antes de jugar ---------------- */
  /** Una hoja de app.js como promesa: el data-a tocado, o "cerrar". */
  const preguntar = html => new Promise(res => {
    hoja(html, res);
    [...document.querySelectorAll("dialog.hoja")].pop().addEventListener("close", () => setTimeout(res, 0, "cerrar"));
  });
  const gb = m => (m / 1024).toFixed(1).replace(".", ",") + " GB";
  const hoyCerrar = () => "hoy:" + new Date().toDateString();

  /** Cerrar las otras apps para dejarle la RAM al juego. false = la persona se echó atrás. */
  const cerrarAMano = async () => (await preguntar(`<h2>Queda poca memoria</h2><p class="ayuda">Para que vaya mejor: toca ▢, luego «Cerrar todo», y vuelve a REX.</p>
    <button class="b primario ancho" data-a="jugar">▶ Jugar</button>`)) === "jugar";
  async function despejar() {
    const modo = leer("cerrarapps", "");
    if (modo === "no") return true;
    // Sin haber elegido nada en la ficha, solo se pregunta si de verdad falta memoria.
    if (modo !== "siempre" && modo !== hoyCerrar()) {
      const t = await inv("play_telefono").catch(() => null);
      if (!t || !(t.libre_mb < 1536)) return true;
      // Android 14 o más no deja cerrarlas: una sola hoja que dice cómo.
      if (t.manual) return cerrarAMano();
      const a = await preguntar(`<h2>Queda poca memoria. ¿Cierro las otras apps?</h2>
        <button class="b primario ancho" data-a="si">Sí</button><button class="b ancho" data-a="asi">Jugar así</button>`);
      if (a === "cerrar") return false;
      if (a === "asi") return true;
    }
    try {
      const r = await inv("play_liberar");
      if (r.manual) return cerrarAMano();
      aviso(`RAM libre: antes ${gb(r.antes_mb)}, ahora ${gb(r.despues_mb)}`);
    } catch { /* sin este dato se juega igual */ }
    return true;
  }

  /** PSP la primera vez: una sola hoja con ✓ que se marcan solas y un botón con lo que sigue. */
  async function primeraPsp() {
    if (leer("pspYa", false)) return true;
    const pasos = async () => {
      ESTADO = await inv("play_estado");
      const instalado = await inv("play_instalado", { consola: "psp" });
      return [
        ["instalar", "Instalar PPSSPP", instalado, "Ir a su página oficial"],
        ["abrir", "Abrirlo una vez y escoger su carpeta", instalado && (leer("pspAbierto", false) || !!ESTADO.psp), "Abrir PPSSPP"],
        ["carpeta", "Decirle a REX cuál es esa carpeta", !!ESTADO.psp, "📁 Elegir la carpeta"],
        ...(trucos() ? [["burbuja", "Permiso para la burbuja de trucos", await inv("capa_permiso"), "Dar el permiso"]] : []),
      ];
    };
    let l = await pasos();
    if (l.every(x => x[2])) { guardar("pspYa", true); return true; }
    return new Promise(res => {
      const d = document.createElement("dialog");
      d.className = "hoja psHoja";
      document.body.appendChild(d);
      let jugar = false;
      const dibujar = () => {
        const s = l.find(x => !x[2]);
        d.innerHTML = `<div class="tarjeta"><h2>PSP: solo la primera vez</h2>
          <ul class="psPasos">${l.map(x => `<li>${x[2] ? "✅" : "⬜"} ${x[1]}</li>`).join("")}</ul>
          <button class="b primario ancho psJugar" data-a="${s ? s[0] : "jugar"}">${s ? s[3] : "▶ Jugar"}</button>
          ${s ? '<button class="b ancho" data-a="jugar">Jugar así, sin terminar</button>' : ""}<button class="b ancho" data-a="cerrar">Cerrar</button></div>`;
      };
      const revisar = async () => { if (document.visibilityState === "visible") { l = await pasos(); if (d.open) dibujar(); } };
      document.addEventListener("visibilitychange", revisar);
      d.onclose = () => { document.removeEventListener("visibilitychange", revisar); d.remove(); res(jugar); };
      d.onclick = async e => {
        const a = e.target.closest("[data-a]")?.dataset.a;
        if (e.target === d || a === "cerrar") return d.close();
        try {
          if (a === "jugar") { jugar = true; guardar("pspYa", true); return d.close(); }
          if (a === "instalar") await inv("plugin:opener|open_url", { url: EMU.psp.w });
          if (a === "abrir" && (await inv("play_lanzar", { consola: "psp" }))) guardar("pspAbierto", true);
          if (a === "carpeta") { await elegir("psp"); await revisar(); }
          if (a === "burbuja") await inv("capa_pedir_permiso");
        } catch (x) { aviso(String(x), true); }
      };
      dibujar();
      d.showModal();
    });
  }

  /* ---------------- jugar ---------------- */
  const bajas = {}; // consola (y motor) → { pct, promesa } mientras baja
  let pintarBaja = () => {};
  R.TAURI.event.listen("ps1-baja", e => {
    const b = bajas[e.payload.consola + (e.payload.motor || "")];
    if (b) { b.pct = e.payload.pct; pintarBaja(); }
  });
  const porque = e => (/os error 28|no space/i.test(e) ? "No hay espacio en el teléfono: libera al menos 100 MB." : String(e));

  /** Hoja fija con barra mientras baja el motor. true = listo para jugar; false = la persona la cerró;
      "otro" = falló el nuestro y quiere jugar con el de siempre. */
  function bajarMotor(c, motor = null) {
    const k = c + (motor || "");
    return new Promise(res => {
      const d = document.createElement("dialog");
      d.className = "hoja psHoja";
      document.body.appendChild(d);
      let listo = false, mal = "";
      const dibujar = () => {
        const pct = bajas[k]?.pct || 0;
        // Con cada porcentaje solo cambian la barra y el número: rehacer la hoja se comería un toque en «Cerrar».
        const barra = !mal && d.querySelector(".barraProg");
        if (barra) { barra.style.setProperty("--p", pct / 100); d.querySelector(".ayuda").textContent = pct + " %"; return; }
        d.innerHTML = `<div class="tarjeta"><h2>Preparando ${motor ? esc(NUESTRO[c] || nombreDe(c)) : nombreDe(c)}, solo la primera vez</h2>
          ${mal ? `<p class="msg mal">${esc(mal)}</p><button class="b primario ancho" data-a="otra">🔄 Probar otra vez</button>${motor ? `<button class="b ancho" data-a="siempre">▶ Jugar con ${MOTOR[c].nombre}</button>` : ""}`
            : `<div class="barraProg" style="--p:${pct / 100}"><i></i></div><p class="ayuda">${pct} %</p>`}
          <button class="b ancho" data-a="cerrar">Cerrar</button></div>`;
      };
      const empezar = async () => {
        mal = "";
        // Un segundo toque se une a la misma descarga.
        const b = bajas[k] = bajas[k] || { pct: 0 };
        b.promesa = b.promesa || inv("ps1_bajar", { consola: c, motor }).finally(() => delete bajas[k]);
        pintarBaja = dibujar; dibujar();
        try { await b.promesa; if (d.open) { listo = true; d.close(); } }
        catch (e) { mal = porque(e); if (d.open) dibujar(); }
      };
      d.onclose = () => { pintarBaja = () => {}; d.remove(); res(listo); };
      d.onclick = e => {
        const a = e.target.closest("[data-a]")?.dataset.a;
        if (e.target === d || a === "cerrar") d.close();
        if (a === "otra") empezar();
        if (a === "siempre") { listo = "otro"; d.close(); }
      };
      d.showModal();
      empezar();
    });
  }

  /** Si el juego se cerró solo, al volver a REX se dice por qué y se ofrece otra forma de abrirlo. */
  const POR_QUE = {
    memoria: "Android lo cerró, casi siempre por falta de memoria. Cierra las otras apps antes de volver a abrirlo.",
    trabado: "Se quedó trabado y Android lo cerró.",
    falla: "El emulador tuvo una falla con este juego.",
  };
  let mirandoCaida = false;
  async function mirarCaida() {
    if (mirandoCaida || document.visibilityState !== "visible") return;
    mirandoCaida = true;
    const x = await inv("ps1_caida").catch(() => null);
    mirandoCaida = false;
    if (!x) return;
    if (!JUEGOS.length) JUEGOS = (await inv("play_guardada").catch(() => null)) || [];
    const c = x.consola, j = JUEGOS.find(k => idDe(k) === x.id), otro = c === "ps2" ? "ARMSX2" : c === "psp" ? "PPSSPP" : "";
    hoja(`<h2>${esc(x.titulo || "El juego")} se cerró solo</h2><p>${POR_QUE[x.motivo] || "Android no dijo la causa."}</p>
      ${j ? `<button class="b primario ancho" data-a="seguro">▶ Abrir en modo seguro</button><p class="ayuda">Lo abre con todo en lo más liviano y sin atajos. Tus ajustes y partidas no cambian.</p>
      ${otro ? `<button class="b ancho" data-a="otro">Abrir con ${otro}${c === "ps2" ? " (más compatible, pide tu BIOS)" : ""}</button>` : ""}` : ""}
      ${x.detalle ? `<details class="psMas"><summary>Qué pasó por dentro</summary><p class="ayuda" style="white-space:pre-wrap;overflow-wrap:anywhere">${esc(x.detalle)}</p></details>` : ""}`, async a => {
      if (a === "otro") conOtra(j, c, prefs(j, c));
      if (a === "seguro") try { await jugarDentro(j, c, await opciones(c), prefs(j, c), { rex_seguro: "1" }); } catch (e) { aviso(String(e), true); }
    });
  }
  // Si se cerró antes de tapar a REX no hay visibilitychange, solo foco; y el proceso tarda un momento en irse.
  const alVolver = () => { mirarCaida(); setTimeout(mirarCaida, 3000); };
  document.addEventListener("visibilitychange", alVolver);
  addEventListener("focus", alVolver);
  setTimeout(mirarCaida, 2500);

  async function jugarDentro(j, c, ops, p, mas = {}) {
    let motor = MOTOR[c] ? motorDe(p, c) : null;
    if (!(await inv("ps1_estado", { consola: c, motor })).listo) {
      const r = await bajarMotor(c, motor);
      if (!r) return;
      // Solo por esta vez: su elección queda guardada.
      if (r === "otro") { motor = null; if (!(await inv("ps1_estado", { consola: c })).listo && !(await bajarMotor(c))) return; }
    }
    await inv("ps1_jugar", { consola: c, motor, archivos: j.archivos, principal: j.nombre, titulo: j.titulo, id: idDe(j),
      calidad: p.c === "gusto" ? p.base : p.c, ajustes: { ...valores(ops, p), ...mas }, serie: c === "psp" ? (j.serie || "").replace(/-/g, "") : j.serie });
    // Si se cierra enseguida, a veces la página ni se entera de que dejó de verse.
    for (const t of [4000, 9000]) setTimeout(mirarCaida, t);
    if (liviano(c, (await inv("play_telefono").catch(() => null))?.libre_mb)) apartarse();
  }
  /** Con el juego ya a la vista y nada en marcha durante 10 segundos, REX le deja su memoria. Vuelve en la misma consola. */
  let tApartar = 0;
  function apartarse() {
    clearInterval(tApartar);
    let quieto = 0, vueltas = 0;
    tApartar = setInterval(() => {
      if (++vueltas > 300 || (vueltas > 5 && !document.hidden)) return clearInterval(tApartar);
      quieto = document.hidden && !R.ocupado() ? quieto + 1 : 0;
      if (quieto < 5) return;
      quieto = 0; guardar("vuelve", { tab, t: Date.now() });
      // El navegador tarda en pasar esto al disco: se lo lleva Rust (pagina.rs).
      localStorage.setItem("rex.copia", String(Date.now()));
      inv("play_apartar", { pagina: Object.assign({}, localStorage) }).then(() => guardar("vuelve", null), () => clearInterval(tApartar));
    }, 2000);
  }

  /** En una app aparte (PPSSPP, ARMSX2, ARMSX3): REX pone los ajustes si tiene su carpeta. */
  async function fuera(j, c, ops, v) {
    if (ESTADO[c] && ops.length) {
      try { await inv("play_aplicar", { ...ajusteArgs(j, c), ajustes: v, trucos: trucos() }); }
      catch (e) {
        return hoja(`<h2>No pude poner los ajustes</h2><p class="ayuda">${esc(e)}</p><button class="b primario ancho" data-a="igual">▶ Jugar sin cambiarlos</button>`,
          a => { if (a === "igual") abrir(j, c, v); });
      }
    }
    await abrir(j, c, ESTADO[c] ? {} : v);
  }

  async function jugar(j, c, ops, p, mas) {
    guardar("ultimo", j.uri); pintar();
    try {
      if (dentro(c) && j.serie) await window.REX_AL_DIA?.antes(c, j.serie);
      if (!(await despejar())) return;
      if (dentro(c)) await jugarDentro(j, c, ops, p, mas);
      else await fuera(j, c, ops, valores(ops, p));
    } catch (e) { aviso(String(e), true); }
  }

  /** PPSSPP o ARMSX2; sus ajustes son otros que los de REX: va la calidad elegida. */
  async function conOtra(j, c, p) {
    try {
      if ((c === "psp" && !(await primeraPsp())) || !(await despejar())) return;
      const ops = await inv("play_opciones", { consola: c }).catch(() => []);
      await fuera(j, c, ops, valores(ops, { c: p.c === "gusto" ? p.base : p.c }));
    } catch (e) { aviso(String(e), true); }
  }

  const EMU = {
    psp: { n: "PPSSPP", q: "para jugar PSP. No pide BIOS", w: "https://www.ppsspp.org/download/", p: "org.ppsspp.ppsspp" },
    ps2: { n: "ARMSX2", q: "para jugar PS2. La BIOS de tu PS2 la pones tú", w: "https://github.com/ARMSX2/ARMSX2/releases", p: "come.nanodata.armsx2" },
    ps3: { n: "ARMSX3", q: "para jugar PS3. El firmware de PS3 lo pones tú", w: "https://github.com/ARMSX2/ARMSX3/releases", p: "com.armsx3.play" },
  };
  /** Sin el permiso de Android se puede jugar igual, solo que sin burbuja. */
  async function burbuja(j, c, v) {
    if (!trucos() || c === "ps3") return true;   // PS3: el ARMSX3 normal no deja entrar
    if (!(await inv("capa_permiso"))) {
      hoja(`<h2>⚡ Un permiso para los trucos</h2><p class="ayuda">Para poner la burbuja encima del juego, Android pide permitir «Mostrar sobre otras apps» a REX. Enciéndelo, vuelve y toca «Jugar».</p>
        <button class="b primario ancho" data-a="si">Dar el permiso</button><button class="b ancho" data-a="no">Jugar sin trucos</button>`, async a => {
        if (a === "si") inv("capa_pedir_permiso").catch(x => aviso(String(x), true));
        if (a === "no") { guardar("trucos", false); abrir(j, c, v); }
      });
      return false;
    }
    await inv("vivo_abrir", { consola: c, ajustes: c === "psp" ? {} : v });
    return true;
  }
  async function abrir(j, c, v = {}) {
    try {
      if (!(await burbuja(j, c, v))) return;
      if (await inv("play_abrir", { uri: disco(j, c), consola: c })) {
        if (liviano(c)) { await pausa(1500); await inv("play_cerrar_rex"); }
        return;
      }
      inv("vivo_cerrar").catch(() => {});
      const e = EMU[c];
      hoja(`<h2>Falta ${e.n}</h2><p class="ayuda">Es una app gratis y de código abierto ${e.q}. Instálala desde su página oficial y vuelve a tocar «Jugar».</p>
        <button class="b primario ancho" data-a="web">Ir a su página oficial</button>
        <button class="b ancho" data-a="play">Ver en Google Play</button>`, a => {
        const url = a === "web" ? e.w : a === "play" ? "https://play.google.com/store/apps/details?id=" + e.p : "";
        if (url) inv("plugin:opener|open_url", { url }).catch(x => aviso(String(x), true));
      });
    } catch (x) { aviso(String(x), true); }
  }
  // REX se había apartado para dejarle la memoria a un juego: se vuelve donde estaba.
  const vuelve = leer("vuelve", null);
  if (vuelve) { guardar("vuelve", null); if (Date.now() - vuelve.t < 432e5) { tab = vuelve.tab; setTimeout(() => $("#btnPlay").click(), 300); } }
})();
