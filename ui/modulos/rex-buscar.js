// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Buscar escribiendo lo que quieres (Ctrl+K). Sin IA ni internet: sinónimos hechos a mano (idiomas/buscar.js),
// los ajustes del catálogo y los COMANDOS de siempre. Solo lleva y señala: nunca pulsa nada por su cuenta.
(function (root) {
  "use strict";
  const hayDom = typeof document !== "undefined";
  const q1 = s => document.querySelector(s);
  const tr = s => root.RexIdioma?.t?.(s) ?? s;
  const idioma = () => root.RexIdioma?.actual || "es";
  const pref = () => (typeof PREF !== "undefined" ? PREF : {});

  /* ---------- texto ---------- */
  const norm = s => String(s ?? "").toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").normalize("NFC")
    .replace(/[^\p{L}\p{M}\p{N}]+/gu, " ").trim();
  const palabras = s => (s ? s.split(" ") : []);
  const CJK = /[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]/;
  const IDEO = /[\u3400-\u9fff]/;

  // Distancia con letras cambiadas de orden; corta en cuanto pasa del máximo.
  function distancia(a, b, max) {
    if (Math.abs(a.length - b.length) > max) return max + 1;
    let dos = null, una = Array.from({ length: b.length + 1 }, (_, j) => j);
    for (let i = 1; i <= a.length; i++) {
      const fila = [i]; let menor = i;
      for (let j = 1; j <= b.length; j++) {
        let v = Math.min(una[j] + 1, fila[j - 1] + 1, una[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
        if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) v = Math.min(v, dos[j - 2] + 1);
        fila[j] = v; if (v < menor) menor = v;
      }
      if (menor > max) return max + 1;
      dos = una; una = fila;
    }
    return una[b.length];
  }
  // ultima: es la palabra que se está escribiendo. En las demás, dos o tres letras no son el principio de otra («no» no es «novia»).
  function calidad(q, v, ultima) {
    if (q === v) return 1;
    if (q.length >= (ultima ? 2 : 4) && v.startsWith(q)) return .85;
    let p = 0; while (p < q.length && q[p] === v[p]) p++;
    return p >= 4 && q.length - p <= 3 && v.length - p <= 3 ? .75 : 0;
  }
  // Para cada palabra escrita: qué palabras del índice se le parecen y cuánto.
  function parecidas(q, vocab, ultima, exacta) {
    const m = new Map(); let mejor = 0;
    if (exacta) return vocab.includes(q) ? m.set(q, 1) : m;
    for (const v of vocab) { const c = calidad(q, v, ultima); if (c) { m.set(v, c); if (c > mejor) mejor = c; } }
    const max = q.length >= 8 ? 2 : q.length >= 5 ? 1 : 0;
    if (mejor < .75 && max) for (const v of vocab) {
      // También a medio escribir: se compara con el principio de la palabra.
      if (!m.has(v) && (distancia(q, v, max) <= max || (v.length > q.length && distancia(q, v.slice(0, q.length), 1) <= 1))) m.set(v, .6);
    }
    return m;
  }

  /* ---------- destinos ---------- */
  const extra = [];            // los que sumen otros módulos
  const sumar = d => { extra.push(d); indice = null; };
  const DATOS = () => root.RexBuscarDatos || { syn: {}, vacias: {}, textos: {} };

  const pag = () => q1(".pagina.visible")?.id.slice(4);
  let turno = 0;
  const visible = el => !!el && el.getClientRects().length > 0 && !el.closest("[hidden]");
  const quieto = () => pref().anim === false || matchMedia("(prefers-reduced-motion: reduce)").matches;

  // Si la persona cambia de pantalla por su cuenta, se deja de esperar. No se compara la página: el cambio
  // de pantalla puede tardar un momento (transición) y parecería que ya se fue a otra.
  if (hayDom) document.addEventListener("click", e => { if (e.isTrusted && e.target.closest?.("#menu .nav-item, [data-pest], #detCerrar")) ++turno; }, true);
  /** Espera a que `fn` dé algo; se cancela si empieza otra búsqueda. */
  function esperar(fn, ms = 4000) {
    const mio = turno, t0 = performance.now();
    return new Promise(res => {
      (function mirar() {
        if (mio !== turno) return res(null);
        const t = performance.now() - t0, v = fn(t);
        if (v || t > ms) return res(v || null);
        setTimeout(mirar, 80);
      })();
    });
  }
  let tDest = 0;
  /** Señala el primer selector visible; los siguientes son de repuesto y esperan un poco. */
  async function destacar(sel) {
    ++turno;
    const lista = [].concat(sel);
    const el = await esperar(t => {
      for (let i = 0; i < lista.length; i++) {
        if (i && t < 1200) break;
        const e = typeof lista[i] === "function" ? lista[i]() : q1(lista[i]);
        if (visible(e)) return e;
      }
    });
    if (!el) return null;
    el.scrollIntoView({ block: "center", behavior: quieto() ? "auto" : "smooth" });
    if (el.matches("input:not([type=checkbox]),select,textarea")) el.focus({ preventScroll: true });
    document.querySelectorAll(".rxq-dest").forEach(e => e.classList.remove("rxq-dest"));
    el.classList.add("rxq-dest");
    clearTimeout(tDest); tDest = setTimeout(() => el.classList.remove("rxq-dest"), 1600); // el de la vez anterior no debe borrar este
    return el;
  }

  async function alLlegar(p, f) { ++turno; if (await esperar(() => pag() === p)) f(); }
  const aPagina = (p, sel) => () => { ir(p); destacar(sel); };
  function aAjuste(k, modulo) {
    root.RexAjustesPagina?.pedir(modulo ?? root.RexAjustes.catalogo.find(a => a.k === k)?.c);
    ir("ajustes");
    destacar(`[data-fila="${k}"]`);
  }
  const TARJETA = { "col.estilo": "ajEstilo", "ui.diseno": "ajDiseno", "fondo.activo": "ajFondoActivo", "fondo.solo": "ajFondoMas", "voz.descarga": "ajVoz", "rend.adaptable": "ajAdaptable", "perfil.cuenta": "ajPerfil" };
  const aTarjeta = k => aAjuste(k, root.RexAjustes.moduloDe(TARJETA[k]));

  function aPestana(j, p, sel) {
    abrirDetalle(j.id); root.RexLateral.abrirPestana(p); destacar(sel);
  }
  function aTraducir(j, sel) {
    // Con otro juego a medio traducir, REX avisa y no hay nada que señalar.
    if (trCorriendo && trCarpeta !== j.carpeta) return traducirJuego(j.carpeta);
    aPestana(j, "traducir", [].concat(sel, "#trGuia"));
  }
  function aFicha(j, sel) { abrirDetalle(j.id); ir("juego"); destacar(sel); }

  /* ---------- trucos: las partidas tardan en llegar ---------- */
  const CAMPOS = { dinero: /dinero|money|monedas|\bcoins?|\boro\b|gold|zeny|cr[eé]ditos?|\bgil\b|cash/i, objetos: /objeto|\bitem|\barma|weapon|armor/i, nivel: /nivel|level|\bexp/i, vida: /vida|salud|health|\bhp\b/i, amor: /\bamor|relaci|afecto|love|affection/i };
  let olvidar = null;
  async function aTrucos(j, op) {
    ++turno; olvidar?.();
    if (chCarpeta !== j.carpeta) { await chCambiar(j.carpeta); if (chCarpeta !== j.carpeta) return; } // dijo que no: hay cambios sin guardar
    abrirDetalle(j.id); ir("guardados");
    if (op.vivo) return destacar(["#detMenuVivo", "#chPartidas"]);
    if (chEd || fiEd) return enEditor(op);
    if (!q1("#chPartidas .partida") && !q1("#chPartidas .esqueleto")) cargarPartidas();
    ++turno;
    if (await esperar(() => !q1("#chPartidas .esqueleto"), 8000) === null) return;
    const partidas = document.querySelectorAll("#chPartidas .partida");
    if (!partidas.length) return destacar(["#detMenuVivo", "#chPartidas"]);
    if (partidas.length === 1) { await abrirPartida(partidas[0].dataset.a); return enEditor(op); }
    destacar("#chPartidas");
    // Cuando elija una, pasa a lo que buscaba. Se olvida al salir de la página.
    const caja = q1("#chPartidas"), hoja = q1("#pag-guardados");
    const elegir = e => { if (e.target.closest(".partida")) { olvidar(); ++turno; enEditor(op); } };
    const mo = new MutationObserver(() => { if (!hoja.classList.contains("visible")) olvidar(); });
    olvidar = () => { caja.removeEventListener("click", elegir); mo.disconnect(); olvidar = null; };
    caja.addEventListener("click", elegir); mo.observe(hoja, { attributes: true, attributeFilter: ["class"] });
  }
  async function enEditor(op) {
    ++turno;
    const cual = await esperar(() => pag() !== "guardados" ? null : (chEd && !q1("#chContenido").hidden) ? "rm" : (fiEd && !q1("#chFicha").hidden) ? "ficha" : null, 8000);
    if (!cual) return destacar(["#detMenuVivo", "#chPartidas"]);
    if (cual === "rm") {
      const b = q1(`#chPestanas [data-t="${op.tab}"]`);
      if (visible(b)) b.click();
      return destacar(op.sel || [`.ch-tab[data-t="${op.tab}"]`, "#chPestanas"]);
    }
    if (op.sel && op.tab === "deshacer") return destacar(op.sel);
    const re = CAMPOS[op.campo];
    if (re) for (let i = 0; i < fiEd.secciones.length; i++) {
      const c = fiEd.secciones[i].campos.find(x => re.test(x.nombre));
      if (!c) continue;
      fiSec = i; pintarFicha();
      const b = q1("#fiBusca"); b.value = c.nombre.match(re)[0]; b.dispatchEvent(new Event("input"));
      return destacar(["#fiCampos .ch-fila", "#fiPestanas"]);
    }
    destacar(["#fiPestanas", "#chFicha"]);
  }

  const G = "Trucos y partidas", H = "Herramientas", A = "Ajustes", PC = "Mi PC", B = "Juegos";
  // [id, título, dónde (partes), acción, opciones]. porJuego: la acción recibe el juego.
  const juegoD = (id, t, d, f, o) => ({ id, t, d, f, porJuego: true, ...o });
  const dest = (id, t, d, f, o) => ({ id, t, d, f, ...o });
  const aj = (id, t, k, mod) => ({ id, t, d: [A, mod], k, f: () => (TARJETA[k] ? aTarjeta(k) : aAjuste(k)) });
  const DESTINOS = [
    juegoD("dinero", "Más dinero", [G, "Dinero"], j => aTrucos(j, { tab: "dinero", sel: ["#chOro", "#chPestanas"], campo: "dinero" })),
    juegoD("objetos", "Objetos, armas y armaduras", [G, "Objetos"], j => aTrucos(j, { tab: "dinero", sel: ["#chBuscaObj", "#chPestanas"], campo: "objetos" })),
    juegoD("nivel", "Subir de nivel y habilidades", [G, "Personajes"], j => aTrucos(j, { tab: "grupo", campo: "nivel" })),
    juegoD("vida", "Vida infinita y trucos en vivo", [G, "En vivo"], j => aTrucos(j, { vivo: true })),
    juegoD("relaciones", "Relaciones y amor", [G, "Relaciones"], j => aTrucos(j, { tab: "amor", campo: "amor" })),
    juegoD("variables", "Interruptores y variables", [G, "Variables"], j => aTrucos(j, { tab: "mundo" })),
    juegoD("deshacer-truco", "Deshacer un truco", [G], j => aTrucos(j, { tab: "deshacer", sel: ["#chDeshacer", "#fiDeshacer"] })),
    juegoD("traducir", "Traducir el juego", ["Traducir"], j => aTraducir(j, "#trGuia")),
    dest("compartidas", "Buscar una traducción lista", ["Traducir"], aPagina("traducir", "#rcoBuscar"), { si: () => !!root.RexCompartidas }),
    juegoD("quitar-trad", "Quitar la traducción", ["Traducir"], j => aTraducir(j, "#btnDeshacer")),
    dest("pantalla", "Traducir lo que sale en pantalla", ["Traducir"], aPagina("traducir", "#rpTarjeta"), { si: () => !!q1("#rpTarjeta") }),
    juegoD("img-texto", "Traducir el texto de las imágenes", ["Traducir"], j => aTraducir(j, "#riTarjeta")),
    dest("voces", "Subtítulos y doblaje de las voces", ["Traducir"], aPagina("traducir", "#rvTarjeta"), { si: () => !!q1("#rvTarjeta") }),
    juegoD("corregir", "Corregir un texto mientras juego (F8)", ["Traducir"], j => aTraducir(j, "#trGuia")),
    juegoD("sin-ia", "Traducir sin IA y sin clave", ["Traducir"], j => aTraducir(j, "#trModos")),
    aj("idioma-rex", "Cambiar el idioma de REX", "idioma.app", "Idioma y región"),
    juegoD("juego-lento", "El juego va lento", ["Rendimiento"], j => aPestana(j, "rendimiento", "#detPerfiles")),
    juegoD("ventana", "Pantalla completa o centrar el juego", ["Rendimiento"], j => aPestana(j, "rendimiento", ["#detVentana"]), { si: () => /Windows/i.test(navigator.userAgent) }),
    juegoD("reescalado", "Más FPS con reescalado", ["Rendimiento"], j => aPestana(j, "rendimiento", ["#detReescalado", "#detTec", "#detPerfiles"])),
    juegoD("rayos", "Ray tracing", ["Rendimiento"], j => aPestana(j, "rendimiento", ["#detRayos", "#detPerfiles"])),
    juegoD("texturas", "Mejorar texturas", ["Rendimiento"], j => aPestana(j, "rendimiento", ["#detTexturas", "#detPerfiles"])),
    dest("pc-lento", "El PC va lento: optimizar", [PC], aPagina("monitor", () => q1("#optRevisar")?.closest(".tarjeta"))),
    dest("ram", "Liberar memoria RAM", [PC], aPagina("monitor", "#optRam")),
    dest("cerrar-apps", "Cerrar otras apps", [PC], aPagina("monitor", "#optCerrar")),
    dest("temperatura", "Se calienta: ver temperaturas", [PC], aPagina("monitor", "#mon-temp")),
    dest("ventiladores", "Ventiladores, procesador y gráfica al máximo", [PC], aPagina("monitor", "#rexRefri")),
    aj("fps", "Ver los FPS mientras juego", "mon.overlay", "Monitoreo del PC"),
    aj("rex-lento", "REX va lento", "ui.modo", "Apariencia"),
    juegoD("no-abre", "Un juego no abre", [H], j => aPestana(j, "herramientas", "#rh-doctor")),
    dest("copia-partida", "Guardar copias de mis partidas", [A, "Cofre de partidas"], () => { root.RexCofre.abrir(); destacar("#ajCofre"); }, { si: () => !!root.RexCofre }),
    juegoD("recuperar", "Recuperar una partida perdida", [H, "Partidas con nombre"], j => aPestana(j, "herramientas", "#rh-ranura")),
    dest("recuperar-cofre", "Recuperar desde el Cofre de partidas", [A, "Cofre de partidas"], () => { root.RexCofre.abrir(); destacar("#ajCofre"); }, { si: () => !!root.RexCofre }),
    juegoD("mods", "Poner mods", ["Mods"], j => aPestana(j, "mods", ["#pag-mods > *", "#pag-mods"])),
    dest("mc-mods", "Poner mods en Minecraft", ["Minecraft"], () => { root.RexMinecraft.en("mods"); aPagina("minecraft", "#mcPanel")(); }, { si: () => !!root.RexMinecraft?.hay() }),
    dest("mc-trucos", "Trucos de Minecraft", ["Minecraft"], () => { root.RexMinecraft.en("trucos"); aPagina("minecraft", "#mcPanel")(); }, { si: () => !!root.RexMinecraft?.hay() }),
    juegoD("mover", "Mover un juego a otro disco", [H], j => aPestana(j, "herramientas", "#rh-mover")),
    dest("espacio", "Liberar espacio en el disco", [PC], aPagina("monitor", "#rh-espacio")),
    dest("agregar", "Agregar un juego", [B], () => { ir("biblioteca"); alLlegar("biblioteca", () => { q1("#bibMas").open = true; destacar("#bibMas > div"); }); }),
    dest("tiendas", "Traer juegos de Steam, Epic, GOG", [B], () => { ir("biblioteca"); alLlegar("biblioteca", () => { q1("#bibMas").open = true; destacar("#bibTiendas"); }); }),
    juegoD("portada", "Cambiar la portada", [B], j => aFicha(j, ["#ptCambiar", "#detPortada"])),
    dest("celular", "Conectar el celular", ["Celular"], aPagina("celular", "#celPanel")),
    juegoD("enviar-cel", "Pasar un juego al celular", [B], j => { abrirDetalle(j.id); ir("juego"); alLlegar("juego", () => { q1("#detMas").open = true; destacar("#detCelular"); }); }),
    dest("consolas", "Juegos de consola (emuladores)", ["Emuladores"], aPagina("emuladores", ["#pag-emuladores > *", "#pag-emuladores"])),
    juegoD("quitar-juego", "Quitar un juego de la lista", [B], j => { abrirDetalle(j.id); ir("juego"); alLlegar("juego", () => { q1("#detMas").open = true; destacar("#detQuitar"); }); }),
    juegoD("mis-partidas", "Ver mis partidas guardadas", [G], j => aPestana(j, "guardados", "#chPartidas")),
    juegoD("clave-ia", "Poner la clave de una IA", ["Traducir"], j => aTraducir(j, ["#campoClave", "#trModos"])),
    dest("mando", "Usar o probar el mando", [PC], aPagina("monitor", "#rh-mando")),
    aj("fondo", "Cambiar el fondo", "fondo.id", "Fondo animado"),
    aj("colores", "Cambiar los colores", "col.paleta", "Colores"),
    aj("letra", "Letra más grande", "ui.texto", "Apariencia"),
    aj("sonido", "Quitar los sonidos", "son.activos", "Sonido y voz"),
    aj("voz", "Voz de REX", "voz.activa", "Sonido y voz"),
    aj("mascota", "Quitar o cambiar la mascota", "masc.activa", "Mascota"),
    aj("avisos", "Quitar los avisos", "not.windows", "Notificaciones"),
    aj("atajos", "Cambiar las teclas rápidas", "at.modMenu", "Atajos"),
    aj("perfil", "Cambiar de perfil", "perfil.cuenta", "Perfil"),
    dest("que-jugar", "No sé qué jugar", ["Sala"], aPagina("sala", ["#pag-sala > *", "#pag-sala"]), { si: () => !!root.RexSala }),
    dest("error", "Algo no funciona", ["Ayuda"], () => root.RexAyuda.abrir(), { si: () => !!root.RexAyuda }),
    dest("actualizar", "Actualizar REX", ["Ayuda"], () => root.RexActualizaciones.abrir(), { si: () => !!root.RexActualizaciones }),
    dest("tutorial", "Cómo se usa REX", ["Ayuda"], () => root.RexRecorrido.abrir(), { si: () => !!root.RexRecorrido }),
  ];
  // Tarjetas de Ajustes que no están en el catálogo.
  const TARJETAS = [["col.estilo", "Estilo Neón, Pop o Suave", "Colores"], ["ui.diseno", "Diseño de la app", "Apariencia"], ["fondo.activo", "Fondo animado", "Fondo animado"],
    ["fondo.solo", "Ver solo el fondo", "Fondo animado"], ["voz.descarga", "Descargar la voz de REX", "Sonido y voz"], ["rend.adaptable", "Modo adaptable", "Rendimiento"]];
  // Comandos que hacen lo mismo que un destino: sale solo el destino.
  const REPETIDOS = { "Buscar una traducción lista": "compartidas", "Traducir": "traducir", "Traducir lo que sale en pantalla": "pantalla", "Subtítulos y doblaje de las voces": "voces", "Agregar juego a la biblioteca": "agregar", "Cofre de partidas": "copia-partida", "Algo no funciona (informe para pedir ayuda)": "error",
    "Tutorial de REX": "tutorial", "Actualizaciones: ver qué trae cada versión": "actualizar", "Optimizar para mi PC": "pc-lento" };
  const EJEMPLOS = ["Más dinero", "Va lento", "Traducir un juego", "Conectar el celular", "Cambiar los colores"];

  /* ---------- índice ---------- */
  let indice = null, firma = "";
  const comandos = () => (typeof COMANDOS !== "undefined" ? COMANDOS : []);
  function armar() {
    const l = idioma(), D = DATOS(), AJ = root.RexAjustes, AI = root.RexAjustesIdiomas || {};
    const lenguas = [...new Set(["es", "en", l])];
    const items = [];
    const meter = (x, titulos, frases, desc) => {
      const W = new Map(), P = [];
      const poner = (texto, peso) => { const n = norm(texto); if (!n) return; if (peso === 3) P.push(n); for (const w of palabras(n)) if (!(W.get(w) >= peso)) W.set(w, peso); };
      desc.forEach(s => poner(s, 1)); titulos.forEach(s => poner(s, 3)); frases.forEach(s => poner(s, 3));
      items.push({ ...x, W, P, T: titulos.map(norm), n: items.length });
    };
    const enLenguas = t => lenguas.map(x => (x === "es" ? t : D.textos[x]?.[t])).filter(Boolean);
    const sinonimos = id => lenguas.flatMap(x => (D.syn[id]?.[x] || "").split("|"));
    const usados = new Set();
    for (const d of [...DESTINOS, ...extra]) {
      if (d.si && !d.si()) continue;
      if (d.k && !AJ) continue;
      if (d.k) usados.add(d.k);
      meter({ ...d, orden: 0 }, enLenguas(d.t), [...sinonimos(d.id), ...(d.frases || [])], (d.d || []).flatMap(enLenguas));
    }
    if (AJ) {
      const cat = (x, id) => AI[x]?._cats?.[id] || AJ.categorias.find(c => c.id === id)?.nombre;
      for (const a of AJ.catalogo) {
        if (a.oculto || usados.has(a.k)) continue;
        const nombre = x => (x === "es" ? a.e : AI[x]?.[a.k]?.[0]);
        const ops = (a.t === "opciones" || a.t === "lista" || a.t === "paletas") && Array.isArray(a.ops) ? a.ops.filter(Array.isArray).map(o => String(o[1])) : [];
        meter({ id: "aj:" + a.k, orden: 1, t: (l !== "es" && AI[l]?.[a.k]?.[0]) || a.e, ya: true, d: [A, cat(l, a.c) || a.c], f: () => aAjuste(a.k, a.c) },
          lenguas.map(nombre).filter(Boolean), ops,
          lenguas.flatMap(x => [x === "es" ? a.d : AI[x]?.[a.k]?.[1], cat(x, a.c)]).filter(Boolean));
      }
      for (const [k, t, m] of TARJETAS) meter({ id: "aj:" + k, orden: 1, t, d: [A, m], f: () => aTarjeta(k) }, enLenguas(t), sinonimos(k), [m]);
    }
    const hay = new Set(items.map(i => i.id));
    for (const c of comandos()) {
      if (hay.has(REPETIDOS[c[0]])) continue;
      meter({ id: "cmd:" + c[0], orden: 2, t: c[0], d: [], f: c[1] }, enLenguas(c[0]).concat(tr(c[0])), c[2] ? [].concat(c[2]) : [], []);
    }
    const df = new Map();
    for (const i of items) for (const w of i.W.keys()) df.set(w, (df.get(w) || 0) + 1);
    const idf = new Map([...df].map(([w, n]) => [w, Math.log(1 + items.length / n)]));
    const vacias = new Set(lenguas.flatMap(x => palabras(norm(D.vacias[x]))));
    return { items, idf, vocab: [...df.keys()], vacias };
  }
  function alDia() {
    const f = [idioma(), comandos().length, extra.length, root.RexAjustes?.catalogo.length, Object.keys(root.RexAjustesIdiomas || {}).length, Object.keys(DATOS().syn).length].join();
    if (!indice || f !== firma) { indice = armar(); firma = f; }
    return indice;
  }

  function puntuar(I, qn, qw, exacta) {
    const par = qw.map((q, i) => parecidas(q, I.vocab, i === qw.length - 1, exacta));
    // Lo que REX no conoce («necesito X para Y») no cuenta en contra: solo se mira lo que sí entendió.
    const conocidas = par.filter(m => [...m.values()].some(c => c > .7)).length || 1;
    const junto = CJK.test(qn) ? qn.replace(/ /g, "") : "";
    const out = [];
    for (const it of I.items) {
      let suma = 0, halladas = 0, fuerte = false; const cuales = [];
      par.forEach((m, i) => {
        let mejor = 0, peso = 0;
        for (const [w, p] of it.W) { const c = m.get(w); if (c) { const v = c * p * I.idf.get(w); if (v > mejor) { mejor = v; peso = p; } } }
        if (mejor) { suma += mejor; halladas++; cuales.push(qw[i]); if (peso === 3) fuerte = true; }
      });
      let pts = halladas / conocidas >= .3 ? suma * Math.min(1, halladas / conocidas) : 0, bono = 0;
      if (pts) for (const p of it.P) { if (p === qn) { bono = 8; break; } if (qn.length >= 3 && (" " + p).includes(" " + qn)) bono = 3; }
      if (pts && bono < 5 && qn.length >= 2 && it.T.some(t => t.startsWith(qn))) bono = 5;
      // japonés, chino y coreano no separan bien las palabras: se busca un sinónimo dentro de lo escrito y al revés
      if (junto) for (const p of it.P) {
        if (!CJK.test(p)) continue;
        const s = p.replace(/ /g, ""), corto = IDEO.test(s) ? 1 : 2;
        const dentro = s.length >= corto && junto.includes(s), fuera = junto.length >= corto && s.includes(junto);
        if (dentro || fuera) { const v = 6 + 8 * Math.min(s.length, junto.length) / Math.max(s.length, junto.length); if (v > bono) bono = v; fuerte = true; }
      }
      pts = (pts + bono) * (it.orden ? .8 : 1); // un destino dice mejor lo que se quiere que un ajuste suelto
      if (pts) out.push({ it, pts, flojo: fuerte ? 0 : 1, cuales });
    }
    return out.sort((a, b) => a.flojo - b.flojo || b.pts - a.pts || a.it.orden - b.it.orden || a.it.n - b.it.n);
  }

  /* ---------- juegos y filas ---------- */
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []);
  const recientes = () => juegos().slice().sort((a, b) => (b.ultima_vez || 0) - (a.ultima_vez || 0));
  // Los nombres de los módulos de Ajustes ya vienen traducidos con el catálogo.
  const enModulo = s => { const id = root.RexAjustes?.categorias.find(c => c.nombre === s)?.id; return id && root.RexAjustesIdiomas?.[idioma()]?._cats?.[id]; };
  const donde = d => (d || []).map(s => enModulo(s) || tr(s)).join(" · ");
  const abrirJuego = j => ({ id: "juego:" + j.id, t: tr("Abrir"), juego: j.nombre, d: tr(B), f: () => abrirDetalle(j.id) });
  function filas(it, fijo, varios) {
    const base = { id: it.id, t: it.ya ? it.t : tr(it.t), d: donde(it.d) };
    if (!it.porJuego) return [{ ...base, f: it.f }];
    let lista = fijo ? [fijo] : [];
    if (!lista.length) {
      const abiertoYa = juegos().find(j => j.id === (typeof abierto !== "undefined" ? abierto : null));
      lista = abiertoYa ? [abiertoYa] : recientes().slice(0, varios ? 3 : 1);
    }
    if (!lista.length) return [{ ...base, d: tr("Primero agrega un juego"), f: () => { ir("biblioteca"); destacar("#bibMas"); } }];
    return lista.map(j => ({ ...base, juego: j.nombre, f: () => it.f(j) }));
  }

  function buscar(texto) {
    const qn = norm(texto);
    if (!qn) return EJEMPLOS.map(t => ({ id: "ej:" + t, t: tr(t), d: tr("Ejemplo"), ejemplo: true }))
      .concat(comandos().map(c => ({ id: "cmd:" + c[0], t: tr(c[0]), d: "", f: c[1] })));
    const I = alDia();
    const todas = palabras(qn);
    const sin = ws => { const r = ws.filter(w => !I.vacias.has(w)); return r.length ? r : ws; };
    const qw = sin(todas);

    // ¿Nombró un juego?
    let mejores = [], cuantas = 0, suyas = [];
    for (const j of recientes()) {
      const n = norm(j.nombre), ws = palabras(n);
      let usa = todas.filter(w => (w.length >= 4 && ws.some(x => x.startsWith(w))) || (w.length === 3 && !I.vacias.has(w) && ws.includes(w)));
      if (qn.length >= 2 && (n === qn || n.startsWith(qn))) usa = todas;
      if (!usa.length || usa.length < cuantas) continue;
      if (usa.length > cuantas) { mejores = []; cuantas = usa.length; suyas = usa; }
      mejores.push(j);
    }
    let res, fijo = null;
    const resto = todas.filter(w => !suyas.includes(w) && !I.vacias.has(w));
    if (mejores.length && resto.length) {
      fijo = mejores[0];
      res = puntuar(I, resto.join(" "), resto);
      const ya = new Set(res.map(r => r.it.id));
      res.push(...puntuar(I, qn, qw, true).filter(r => !ya.has(r.it.id) && r.cuales.some(w => suyas.includes(w))));
    } else res = puntuar(I, qn, qw, !!mejores.length); // con el nombre de un juego, sin adivinar erratas

    const out = mejores.length && !resto.length ? mejores.slice(0, 3).map(abrirJuego) : [];
    let varios = true;
    for (const r of res) {
      if (out.length >= 8) break;
      out.push(...filas(r.it, fijo, varios));
      if (r.it.porJuego) varios = false;
    }
    // Solo se abre el juego nombrado: sirve aunque ninguna otra cosa coincida.
    if (!out.length && mejores.length) out.push(...mejores.slice(0, 3).map(abrirJuego));
    return out.slice(0, 8);
  }

  root.RexBuscar = { buscar, destacar: hayDom ? destacar : null, sumar, destinos: () => DESTINOS.concat(extra), norm };
  if (typeof module === "object" && module.exports) module.exports = root.RexBuscar;
})(typeof window !== "undefined" ? window : globalThis);
