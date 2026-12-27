// Panel encima del juego de consola: partida, trucos, ajustes y ayuda. Los trucos son los mismos del celular
// (android/rex-movil/kotlin/RexTrucos.kt): mismo orden, mismos datos y mismos textos.
"use strict";
(() => {
  const T = window.__TAURI__;
  const invoke = (c, a) => T.core.invoke(c, a);
  const orden = (que, v = {}) => invoke("emu_orden", { que, v });
  const $ = s => document.querySelector(s);
  const NOMBRES = { ps1: "PS1", psp: "PSP", ps2: "PS2", ps3: "PS3", ps4: "PS4" };
  const cuerpo = $("#cuerpo");

  /** Un elemento. Los textos van siempre como texto: un nombre raro nunca se convierte en HTML. */
  function h(tag, props = {}, ...hijos) {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (k.startsWith("on")) e[k] = v;
      else if (k === "cls") e.className = v;
      else if (v !== null && v !== undefined && v !== false) e.setAttribute(k, v === true ? "" : v);
    }
    e.append(...hijos.flat(Infinity).filter(x => x !== null && x !== undefined && x !== false));
    return e;
  }
  const boton = (texto, f, cls = "", extra = {}) => h("button", { type: "button", cls, onclick: f, ...extra }, texto);
  const gris = t => h("p", { cls: "gris" }, t);
  const propio = t => h("span", { "data-no-traducir": true }, t);
  const tarjeta = (...x) => h("div", { cls: "tarjeta" }, ...x);
  const fila = (...x) => h("div", { cls: "fila" }, ...x);
  const interruptor = (texto, puesto, f) => {
    const c = h("input", { type: "checkbox", onchange: () => f(c.checked) });
    c.checked = puesto;
    return h("label", { cls: "interruptor" }, c, h("span", {}, texto));
  };
  const campo = (pista, numero = true) => h("input", { type: "text", placeholder: pista, "aria-label": pista, inputmode: numero ? "decimal" : "text", autocomplete: "off", spellcheck: "false" });
  /** Lo que no se puede deshacer pide un segundo toque. */
  function confirmar(texto, f, pregunta = "¿Seguro? Toca otra vez", necesita = () => true) {
    const b = boton(texto, async () => {
      if (b.dataset.seguro || !necesita()) { delete b.dataset.seguro; b.textContent = texto; b.classList.remove("pelig"); return f(); }
      b.dataset.seguro = "1"; b.textContent = pregunta; b.classList.add("pelig");
    });
    b.onblur = () => { delete b.dataset.seguro; b.textContent = texto; b.classList.remove("pelig"); };
    return b;
  }

  let relojAviso;
  function avisar(t) {
    const a = $("#aviso");
    a.textContent = t; a.hidden = !t;
    clearTimeout(relojAviso);
    if (t) relojAviso = setTimeout(() => { a.hidden = true; }, 6000);
  }

  /* ---------------- estado ---------------- */
  let J = null, tab = "", vista = null, turno = 0;
  let hechos = null, deQuien = "", receta = null, marcador = null, ancho = 0;

  const volver = () => invoke("emu_panel", { mostrar: false }).catch(e => avisar(String(e)));
  $("#volver").onclick = volver;

  /** Cambia lo que se ve. `f(nodos, vigente)` arma la pantalla; puede esperar al juego. */
  async function ver(f) {
    vista = f;
    const mio = ++turno, nodos = [];
    const vigente = () => mio === turno;
    // Se arma aparte y se pone de una: así no parpadea ni se mezclan dos pantallas.
    const poner = (...x) => { nodos.push(...x.flat(Infinity).filter(Boolean)); if (vigente()) cuerpo.replaceChildren(...nodos); };
    const antes = cuerpo.contains(document.activeElement) ? [...cuerpo.querySelectorAll(FOCO)].indexOf(document.activeElement) : -1;
    try { await f(poner, vigente); }
    catch (e) {
      if (!vigente()) return;
      if (String(e) === "SIN_JUEGO") return entrar();
      poner(gris(String(e)), boton("Probar otra vez", () => ver(f), "p"));
    }
    if (vigente() && antes >= 0) cuerpo.querySelectorAll(FOCO)[antes]?.focus();
  }
  /** Una orden desde un botón: si falla, se dice. */
  async function pedir(que, v, luego) {
    let r;
    try { r = await orden(que, v); } catch (e) { if (String(e) === "SIN_JUEGO") return entrar(); return avisar(String(e)); }
    return luego ? luego(r) : r;
  }

  function pestanas() {
    const l = J.consola === "ps4" ? [] : [...(J.dentro ? [["partida", "Partida"]] : []), ["trucos", "Trucos"], ["ajustes", "Ajustes"], ...(J.dentro ? [["controles", "Controles"]] : []), ["ayuda", "Ayuda"]];
    if (!l.some(x => x[0] === tab)) tab = l[0]?.[0] || "";
    $("#pestanas").replaceChildren(...l.map(([id, n]) => boton(n, () => irA(id), "", { role: "tab", "data-tab": id, "aria-selected": String(id === tab) })));
  }
  function irA(id) {
    tab = id; avisar("");
    for (const b of $("#pestanas").children) b.setAttribute("aria-selected", String(b.dataset.tab === id));
    ver({ partida, trucos, ajustes, controles, ayuda }[id]);
  }

  /** Al abrir el panel (la primera vez y cada vez que se vuelve a mostrar). */
  async function entrar() {
    let a = null;
    try { a = await invoke("emu_abierto"); } catch (e) { avisar(String(e)); }
    if (!a) {
      J = null; turno++;
      $("#titulo").textContent = ""; $("#consola").textContent = "REX"; $("#pestanas").replaceChildren();
      cuerpo.replaceChildren(gris("No hay ningún juego de consola abierto."), boton("Cerrar", volver, "p"));
      return;
    }
    if (!J || J.id !== a.id || J.consola !== a.consola) { hechos = receta = marcador = vista = null; ancho = 0; tab = ""; $("#marcha").textContent = ""; avisar(""); }
    J = a;
    $("#caja").dataset.c = J.consola;
    $("#consola").textContent = NOMBRES[J.consola] || J.consola;
    $("#titulo").textContent = J.titulo;
    pestanas();
    if (J.consola === "ps4") { turno++; return cuerpo.replaceChildren(gris("En PS4 REX no tiene trucos, momentos guardados ni ajustes: el juego se maneja desde shadPS4."), boton("Volver al juego", volver, "p")); }
    if (J.dentro) await orden("pausa", { si: true }).catch(() => {});
    else if (!(await conectar())) return;
    if (vista) ver(vista); else irA(tab);
    if (!cuerpo.contains(document.activeElement)) $("#pestanas [aria-selected=true]")?.focus();
  }
  /** PS2 y PS3: entrar al juego por la puerta del emulador. */
  async function conectar() {
    const mio = ++turno;
    cuerpo.replaceChildren(h("h3", {}, "Entrando al juego…"));
    try {
      const r = await orden("conectar");
      if (r?.aviso) avisar(r.aviso);
      if (r?.titulo) $("#titulo").textContent = J.titulo || r.titulo;
      return mio === turno;
    } catch (e) {
      if (mio !== turno) return false;
      cuerpo.replaceChildren(h("h3", {}, "Todavía no puedo entrar al juego"), gris(String(e)),
        gris(J.consola === "ps2" ? "Espera a que el juego termine de abrir. Si sigue igual, ciérralo y ábrelo otra vez desde REX." : "Espera a que el juego termine de abrir. La primera vez, cierra RPCS3 del todo y abre el juego desde REX."),
        boton("Probar otra vez", entrar, "p"));
      return false;
    }
  }

  /* ---------------- partida (solo dentro de REX) ---------------- */
  async function partida(poner, vigente) {
    const [rapidas, discos] = await Promise.all([orden("rapidas"), orden("discos").catch(() => null)]);
    if (!vigente()) return;
    const lugares = [1, 2, 3].map(n => {
      const hay = !!rapidas[n];
      const guardar = confirmar("Guardar", () => pedir("guardar", { n }, () => { avisar("Guardado"); ver(partida); }), "¿Pisarlo?", () => hay);
      const cargar = boton("Cargar", () => pedir("cargar", { n }, volver), "p", { disabled: !hay });
      const borrar = confirmar("Borrar", () => pedir("borrar_rapida", { n }, () => ver(partida)), "¿Borrar?");
      borrar.disabled = !hay;
      return h("div", { cls: "lugar", "data-lugar": n }, h("span", {}, h("b", {}, "Lugar"), propio(` ${n} · `), h("span", { cls: "gris" }, hay ? "Guardado" : "Vacío")), guardar, cargar, borrar);
    });
    poner(tarjeta(h("h3", {}, "Momentos guardados"), ...lugares));
    poner(tarjeta(
      interruptor("Cámara rápida", false, si => pedir("rapido", { si })),
      boton("Pantalla completa", () => pedir("llena", {}))));
    if (discos?.cuantos > 1) poner(tarjeta(h("h3", {}, "Discos"), fila(Array.from({ length: discos.cuantos }, (_, i) =>
      boton([h("span", {}, "Disco"), propio(` ${i + 1}`)], () => pedir("disco", { n: i }, () => { avisar("Disco cambiado"); ver(partida); }), "", { "aria-pressed": String(i === discos.puesto) })))));
    poner(fila(confirmar("Reiniciar el juego", () => pedir("reiniciar", {}, volver), "¿Reiniciar? Toca otra vez"),
      boton("Guardar y salir", () => pedir("salir", {}), "p")));
  }

  /* ---------------- trucos ---------------- */
  const MAESTRO = 255;
  const vida = ["❤️", "Vida infinita", "Escribe la vida que ves. Si solo hay una barra, toca «No veo el número»."];
  const dinero = ["💰", "Dinero infinito", "Escribe el dinero que tienes ahora, sin puntos ni comas."];
  const otro = ["🔢", "Otro número", "Goles, tiempo, puntos, energía… cualquier número del juego."];
  /** Las cuatro búsquedas cambian con el juego. */
  function recetas() {
    const t = J.titulo.toLowerCase();
    if (/fifa|\bpes\b|pro evolution|winning eleven/.test(t)) return [["⚽", "Goles", "Escribe tus goles. Vuelve, mete uno y escribe el nuevo."], dinero, ["⏱", "Tiempo", "Escribe los minutos del reloj, deja que pase uno y escribe el nuevo."], otro];
    if (/dragon ?ball|\bdbz\b/.test(t)) return [vida, ["✨", "Ki", "Es una barra: toca «No veo el número», gasta o carga ki y di si subió o bajó."], ["💰", "Zeni", "Escribe el zeni que tienes ahora, sin puntos ni comas."], otro];
    return [vida, dinero, ["🔫", "Balas infinitas", "Escribe las balas que te quedan."], otro];
  }
  const guiaCodigo = () => ({ psp: ["CWCheat de PSP", "_L 0x20123456 0x000003E7"], ps2: ["RAW o PNACH de PS2", "20123456 000003E7"], ps3: ["de parche de RPCS3", "be32 0x30012345 0x3E7"] }[J.consola] || ["GameShark de PS1", "800A1234 03E7"]);
  const esPes = () => ["psp", "ps2"].includes(J.consola) && /\bpes\b|pes ?20|pro ?evolution|winning ?eleven|jikkyou/i.test(J.titulo);
  const corto = v => String(Math.floor(v) === v ? Math.trunc(v) : v);
  const numero = t => { const n = t.trim() === "" ? NaN : Number(t.replace(",", ".")); return Number.isFinite(n) ? n : null; };
  const enTrucos = () => tab === "trucos";
  const atras = () => boton("← Trucos", () => { receta = marcador = null; ver(trucos); });
  /** Antes de tocar nada se guarda el momento, por si un truco daña algo. */
  const antesDeTocar = () => orden("antes").catch(() => {});

  async function trucos(poner, vigente) {
    const r = await orden("resultados");
    if (!vigente()) return;
    if (r.empezada && receta) return ver(busqueda);
    const listos = tarjeta(h("h3", {}, "⚡ Toca y listo"), gris("Buscando los trucos de este juego…"));
    const yo = tarjeta(h("h3", {}, "🔍 Encontrarlo yo"),
      gris("1. Elige qué quieres y escribe el número que ves. 2. Vuelve al juego y haz que cambie. 3. Escribe el nuevo. REX lo deja fijo."),
      fila(recetas().map(x => boton([propio(x[0] + " "), h("span", {}, x[1])], () => { receta = x; antesDeTocar(); ver(busqueda); }, "", { "data-receta": x[1] }))),
      esPes() && J.consola === "psp" ? boton("⚽ Cambiar el marcador", () => { antesDeTocar(); ver(verMarcador); }, "p") : null,
      fila(boton("👤 Cambiar un jugador o personaje", () => { antesDeTocar(); ver(ficha); }), boton("⌨ Escribir un código", () => ver(editarCodigo(null)))));
    poner(listos, yo, h("h3", {}, "Mis trucos de este juego"));
    const mios = await orden("trucos");
    if (!vigente()) return;
    if (!mios.length) poner(gris("Aún no hay. Los que dejes fijos aparecen aquí con un interruptor."));
    mios.forEach((t, i) => {
      const s = interruptor(propio(t.nombre), t.activo, si => { t.activo = si; pedir("trucos_poner", mios); });
      poner(h("div", { cls: "fila" }, h("div", { cls: "texto" }, s),
        boton("✎", () => ver(editarCodigo(i)), "corto", { title: "Editar truco", "aria-label": "Editar truco" }),
        borrarTruco(mios, i)));
    });
    const hay = await orden("hay_antes").catch(() => null);
    if (!vigente()) return;
    if (hay?.si) poner(boton("↶ Volver a como estaba antes de los trucos", () => pedir("volver_antes", {}, volver)));
    // La lista se baja la primera vez: mientras tanto ya se puede usar lo de abajo.
    cargarListas().then(async mal => { if (vigente()) await verRapidos(listos, mal); }).catch(e => listos.replaceChildren(listos.firstChild, gris(String(e))));
  }

  function borrarTruco(mios, i) {
    const b = confirmar("🗑", () => { mios.splice(i, 1); pedir("trucos_poner", mios, () => ver(trucos)); }, "¿Borrar?");
    b.classList.add("corto");
    b.setAttribute("aria-label", "Borrar truco");
    return b;
  }

  /* ---- trucos ya hechos ---- */
  async function cargarListas() {
    if (hechos) return null;
    const de = J.id;
    try {
      const r = await orden("listas");
      if (J?.id !== de) return null;
      hechos = r.lista; deQuien = r.de || "";
      return null;
    } catch (e) { return String(e); }
  }
  const claveVersion = () => "rex.emu.version." + J.titulo;
  const elegido = () => localStorage.getItem(claveVersion()) || "";
  const versiones = x => (x.juego || "").split("\n").filter(Boolean);
  const suyo = x => { const v = versiones(x); return !v.length || v.includes(elegido()); };
  /** Los del juego escogido, sin los «Master Code» (esos van solos con el primero que se encienda). */
  const visibles = () => (hechos || []).filter(x => x.tema !== MAESTRO && suyo(x));
  const deFps = x => x.fps || /\b(20|30|40|60) ?fps\b/i.test(x.nombre);

  /** «¿Cuál es tu juego?»: cuando la lista tiene varios parecidos, no se adivina. */
  function preguntarJuego(sitio, luego) {
    const juegos = [...new Set((hechos || []).flatMap(versiones))];
    if (!juegos.length) return false;
    if (juegos.includes(elegido())) {
      // Quien escogió mal la cambia aquí: se apagan los trucos ya hechos y se vuelve a preguntar.
      sitio.append(boton([propio(elegido()), " · ", h("span", {}, "Cambiar")], () => pedir("trucos", {}, mios => {
        const nombres = new Set(hechos.map(x => x.nombre));
        mios.filter(x => nombres.has(x.nombre)).forEach(x => { x.activo = false; });
        localStorage.removeItem(claveVersion());
        return pedir("trucos_poner", mios, luego);
      })));
      return false;
    }
    sitio.append(gris("¿Cuál es tu juego? La lista tiene varios parecidos o varias versiones. Si no sabes, prueba una; si el truco no hace nada, cambia."),
      ...juegos.map(j => boton(propio(j), () => { localStorage.setItem(claveVersion(), j); luego(); })));
    return true;
  }

  function encender(mios, h_, codigo, si) {
    let t = mios.find(x => x.nombre === h_.nombre);
    if (!t) mios.push(t = { nombre: h_.nombre });
    t.codigo = codigo; t.activo = si;
    // Cada truco pide su «Master Code»: entra con el primero que lo necesita y sale con el último.
    const suyos = (hechos || []).filter(suyo);
    const pedidos = new Set(suyos.filter(d => d.tema !== MAESTRO && mios.some(x => x.activo && x.nombre === d.nombre)).flatMap(d => (d.maestro || "").split("\n")));
    for (const x of suyos.filter(d => d.tema === MAESTRO)) {
      const va = pedidos.has(x.nombre);
      let mio = mios.find(m => m.nombre === x.nombre);
      if (!mio && va) mios.push(mio = { nombre: x.nombre, codigo: x.codigo });
      if (mio) mio.activo = va;
    }
    return pedir("trucos_poner", mios, () => { if (si) avisar("✓ Puesto. Vuelve al juego para verlo."); });
  }

  /** Las listas vienen en inglés: se traducen las palabras de siempre y el resto queda igual. */
  const PALABRAS = [
    ["(infinite|unlimited|inf\\.?) (health|hp|life|energy)", "Vida infinita"], ["(infinite|unlimited|inf\\.?) lives", "Vidas infinitas"], ["(infinite|unlimited|inf\\.?) (money|gold|cash|zeni)", "Dinero infinito"],
    ["(infinite|unlimited|inf\\.?) (ammo|bullets)", "Balas infinitas"], ["(infinite|unlimited|inf\\.?) time", "Tiempo infinito"], ["(infinite|unlimited|inf\\.?) (ki|mp|magic)", "Energía infinita"], ["(infinite|unlimited|inf\\.?)", "Infinito:"],
    ["max(imum)? (money|gold|cash|zeni)", "Dinero al máximo"], ["max(imum)? (health|hp|life)", "Vida al máximo"], ["max(imum)?", "Máximo:"], ["(always|have) ", ""], ["one hit kills?", "Matar de un golpe"], ["invincib(le|ility)", "Invencible"],
    ["unlock(ed)? all characters|all characters( unlocked)?", "Todos los personajes"], ["unlock(ed)? all teams|all teams( unlocked)?", "Todos los equipos"], ["unlock(ed)? (all|everything)|all unlocked", "Desbloquear todo:"], ["all (items|weapons)", "Todos los objetos"],
    ["player ([12])", "Jugador $1"], ["\\bp([12])\\b", "Jugador $1"], ["([12])p", "Jugador $1"],
    ["freeze timer?", "Reloj parado"], ["skip to extra time", "Ir a la prórroga"], ["home( team)?", "local"], ["away( team)?|visit[eo]r|outside", "visitante"], ["goals?|scores?", "goles"], ["no damage", "Sin daño"], ["low (health|life)|no health", "Vida baja"], ["\\bhealth\\b", "vida"], ["\\bmoney\\b", "dinero"], ["\\bpoints\\b", "puntos"], ["\\bammo\\b", "balas"], ["\\btimer?\\b", "tiempo"],
  ].map(([a, b]) => [new RegExp(`\\b(?:${a})(?!\\w)`, "gi"), b]);
  function enEspanol(t) {
    if ((window.RexIdioma?.actual || "es") !== "es") return t;
    const x = PALABRAS.reduce((x, [a, b]) => x.replace(a, b), t);
    return x === t ? t : `${x} (${t})`;
  }

  /** Un interruptor, o una fila «normal · 0 · 99» con los que se contradicen. */
  function pintarHecho(sitio, mios, x) {
    const puesto = y => mios.some(m => m.nombre === y.nombre && m.activo);
    if (!x.opcion) return sitio.append(interruptor(propio(enEspanol(x.nombre)), puesto(x), si => encender(mios, x, x.codigo, si)));
    const opciones = visibles().filter(y => y.opcion === x.opcion), cifra = /\s*\d+$/;
    const botones = h("div", { cls: "fila" });
    const pintar = () => botones.replaceChildren(...[null, ...opciones].map(o => boton(o ? propio(o.nombre.match(cifra)?.[0].trim() || o.nombre) : "normal", async () => {
      for (const y of opciones) if (y !== o && puesto(y)) await encender(mios, y, y.codigo, false);
      if (o) await encender(mios, o, o.codigo, true);
      pintar();
    }, "", { "aria-pressed": String(o ? puesto(o) : !opciones.some(puesto)) })));
    pintar();
    sitio.append(h("p", {}, propio(enEspanol(x.nombre.replace(cifra, "")))), botones);
  }

  async function verRapidos(sitio, mal) {
    const titulo = sitio.firstChild;
    sitio.replaceChildren(titulo);
    if (mal) return sitio.append(gris(mal), boton("Probar otra vez", () => ver(trucos)));
    if (!hechos.length) return sitio.append(gris("Nadie ha publicado trucos para esta versión del juego. Abajo REX te ayuda a encontrarlos."));
    if (preguntarJuego(sitio, () => ver(trucos))) return;
    const mios = await orden("trucos");
    const grupos = new Set();
    // El orden y los grupos los pone la lista (ps1/src/listas.rs): aquí solo se pintan seis filas.
    visibles().filter(x => !x.pide && !x.fps).sort((a, b) => a.tema - b.tema).filter(x => !x.opcion || (!grupos.has(x.opcion) && grupos.add(x.opcion))).slice(0, 6).forEach(x => pintarHecho(sitio, mios, x));
    sitio.append(fila(boton([h("span", {}, "📚 Ver todos"), propio(` (${visibles().length})`)], () => ver(listas("")), "p"),
      hechos.some(x => x.fps) ? boton("🎞 Más FPS", () => ver(listas("fps"))) : null));
  }

  /** `filtro` «fps» deja solo los de FPS. */
  const listas = filtro => async (poner, vigente) => {
    const solo = filtro === "fps";
    poner(h("h2", {}, solo ? "🎞 Más FPS" : "📚 Trucos ya hechos"));
    if (!hechos) {
      const buscando = gris("Buscando los de este juego… La primera vez se baja la lista.");
      poner(buscando);
      const mal = await cargarListas();
      if (!vigente()) return;
      buscando.remove();
      if (mal) return poner(gris(mal), boton("Probar otra vez", () => ver(listas(filtro))), atras());
    }
    if (!hechos.length) return poner(gris("No hay lista para esta versión del juego. Usa «Vida», «Dinero» o «Balas» y REX los busca contigo."), atras());
    const pregunta = tarjeta();
    if (preguntarJuego(pregunta, () => ver(listas(filtro)))) return poner(pregunta, atras());
    const mios = await orden("trucos");
    if (!vigente()) return;
    const sitio = h("div", { cls: "lista", style: "display:flex;flex-direction:column;gap:10px" });
    function pintar(q) {
      sitio.replaceChildren();
      const grupos = new Set(), palabras = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
      const van = visibles().filter(x => (solo ? x.fps : palabras.every(p => (enEspanol(x.nombre) + " " + x.nombre + " " + x.grupo).toLowerCase().includes(p))))
        .filter(x => !x.opcion || (!grupos.has(x.opcion) && grupos.add(x.opcion)));
      if (!van.length) sitio.append(gris(solo ? "Nadie ha publicado un código de 60 FPS para esta versión del juego." : "Ninguno con ese nombre. Muchos están en inglés: prueba «money», «health» o «ammo»."));
      for (const x of van.slice(0, 60)) {
        const t = tarjeta();
        if (!x.pide) pintarHecho(t, mios, x);
        else {
          const v = campo(`0 - ${x.pide}`);
          t.append(h("p", {}, propio(enEspanol(x.nombre))), fila(v, boton("Poner", () => {
            const n = numero(v.value);
            if (n === null || !Number.isInteger(n) || n < 0 || n > x.pide) return avisar("Escribe un número de 0 a " + x.pide);
            encender(mios, x, x.codigo.replace(/\?+/g, m => n.toString(16).toUpperCase().padStart(m.length, "0").slice(-m.length)), true);
          }, "p")));
        }
        if (x.nota) t.append(h("p", { cls: "gris", "data-no-traducir": true }, x.nota));
        sitio.append(t);
      }
      if (van.length > 60) sitio.append(gris([h("span", {}, "Hay más: escribe arriba para encontrarlos."), propio(` (+${van.length - 60})`)]));
    }
    if (solo) poner(gris("Son códigos hechos por la comunidad para que el juego corra a 60 de verdad. Piden más de tu PC: si va lento, apágalos."));
    else {
      const busca = campo("Busca: vida, dinero, balas…", false);
      busca.id = "buscaTruco"; busca.oninput = () => pintar(busca.value);
      poner(busca);
    }
    pintar("");
    poner(sitio, gris([h("span", {}, "Si uno se comporta raro, apágalo y vuelve a abrir el juego. Listas de"), propio(` ${deQuien}.`)]), atras());
  };

  /* ---- búsqueda guiada ---- */
  async function busqueda(poner, vigente) {
    if (!receta) return ver(trucos);
    const [icono, nombre, ayuda_] = receta;
    const r = await orden("resultados");
    if (!vigente()) return;
    const n = r.cuantos || 0;
    poner(h("h2", {}, propio(icono + " "), h("span", {}, nombre)));
    const buscar = async (pide, v) => {
      if (v > 4294967295 || (ancho >= 1 && ancho <= 2 && v >= 1 << (8 * ancho))) return avisar("Ese número es muy grande: elige un tamaño mayor");
      avisar("Buscando…");
      await pedir("buscar", { pide, valor: v, ancho }, () => { avisar(""); ver(busqueda); });
    };
    const conNumero = (v, falta) => () => { const x = numero(v.value); return x === null ? avisar(falta) : buscar("igual", x); };
    const otra = () => pedir("buscar_nuevo", {}, () => ver(busqueda));
    if (!r.empezada) {
      const v = campo("Número que ves ahora");
      v.onkeydown = e => { if (e.key === "Enter") conNumero(v, "Escribe un número")(); };
      poner(h("p", {}, h("b", {}, "Paso 1. "), h("span", {}, ayuda_)), v, boton("🔍 Buscar", conNumero(v, "Escribe un número"), "p"),
        boton("No veo el número (es una barra)", () => buscar("cambio", 0)),
        gris("Cómo guarda el juego el número. Deja «Automático»; si no aparece, prueba con otro."),
        fila([[0, "Automático"], [5, "Con decimales"], [1, "Hasta 255"], [2, "Hasta 65.535"], [4, "Más grande"]].map(([a, t]) => boton(t, () => { ancho = a; ver(busqueda); }, "", { "aria-pressed": String(ancho === a) }))));
    } else if (!n) {
      poner(h("p", {}, "No quedó ninguno. A veces el juego guarda el número con otro tamaño o de otra forma."), boton("Empezar otra vez", otra, "p"));
    } else {
      if (n > 8) {
        const v = campo("Número nuevo");
        v.onkeydown = e => { if (e.key === "Enter") conNumero(v, "Escribe el número nuevo")(); };
        poner(h("p", {}, h("b", {}, "Paso 2. "), h("span", {}, "Sitios posibles:"), propio(` ${n}. `), h("span", {}, "Vuelve al juego, haz que cambie (que te peguen, gasta, dispara) y regresa aquí.")),
          boton("▶ Volver al juego", volver, "p"), v, boton("🔍 Buscar el nuevo", conNumero(v, "Escribe el número nuevo")),
          gris("¿No ves el número? Di qué pasó desde la última vez:"),
          fila(boton("⬆ Subió", () => buscar("subio", 0)), boton("⬇ Bajó", () => buscar("bajo", 0)), boton("＝ Sigue igual", () => buscar("igualito", 0))));
      } else poner(h("p", {}, h("b", {}, "¡Lo encontré!"), " ", h("span", {}, n === 1 ? "Es este:" : "Es uno de estos. Prueba cambiando uno por uno:")));
      if (n <= 30) {
        const l = r.lista;
        if (n >= 2 && n <= 8) {
          const v = campo("Número que quieres");
          v.value = icono === "🔢" ? corto(l[0][1]) : "999";
          poner(fila(v, boton([h("span", {}, "♾ Dejar fijos todos"), propio(` (${n})`)], () => fijarTodos(nombre, l, numero(v.value)), "p")), gris("O uno por uno:"));
        }
        for (const [d, ahora, a] of l) {
          const v = campo("Nuevo"); v.value = corto(ahora);
          const valor = () => numero(v.value) ?? ahora;
          poner(fila(v, boton("Cambiar", () => pedir("poner", { d, ancho: a, valor: valor() }, () => avisar("Listo. Vuelve al juego y mira.")), "corto"),
            boton("♾ Dejar fijo", () => fijar(nombre, d, a, valor()), "p corto")));
        }
      }
      poner(boton("Empezar otra vez", otra));
    }
    poner(boton("← Trucos", () => { receta = null; pedir("buscar_nuevo", {}, () => ver(trucos)); }));
  }

  async function sumar(nombre, codigo) {
    const l = await orden("trucos");
    let n = nombre, i = 2;
    while (l.some(x => x.nombre === n)) n = `${nombre} ${i++}`;
    l.push({ nombre: n, codigo, activo: true });
    await orden("trucos_poner", l);
  }
  async function encontrado(nombre) {
    receta = marcador = null;
    await orden("buscar_nuevo");
    ver(trucos);
    avisar("✓ Encendido. Vuelve al juego y mira: " + nombre);
  }
  /** Escribe el valor y lo deja en «Mis trucos». */
  async function fijar(nombre, d, a, valor) {
    try {
      const { codigo } = await orden("codigo", { d, ancho: a, valor });
      await orden("poner", { d, ancho: a, valor });
      await sumar(nombre, codigo);
      await encontrado(nombre);
    } catch (e) { avisar(String(e)); }
  }
  async function fijarTodos(nombre, l, valor) {
    if (valor === null) return avisar("Escribe un número");
    try {
      const c = [];
      // En un sitio de un solo byte no cabe más de 255.
      for (const [d, , a] of l) c.push((await orden("codigo", { d, ancho: a, valor: a === 1 ? Math.min(valor, 255) : a === 2 ? Math.min(valor, 65535) : valor })).codigo);
      await sumar(nombre, c.join("\n"));
      await encontrado(nombre);
    } catch (e) { avisar(String(e)); }
  }

  /* ---- PES de PSP: el marcador se busca con los goles de los dos a la vez ---- */
  async function verMarcador(poner) {
    const van = marcador?.length;
    const a = campo("Local"), b = campo("Visitante");
    poner(h("h2", {}, "⚽ Cambiar el marcador"),
      van ? h("p", {}, h("span", {}, "Sitios posibles:"), propio(` ${van}. `), h("span", {}, "Vuelve al juego y, cuando haya otro gol, escribe aquí el marcador nuevo."))
        : h("p", {}, "Con el partido en juego, escribe los goles que ves. Tiene que haber al menos un gol."),
      fila(a, b),
      boton("🔍 Buscar", () => {
        const l = numero(a.value), v = numero(b.value);
        if (l === null || v === null) return avisar("Escribe los goles de los dos equipos");
        avisar("Buscando…");
        pedir("pes_marcador", { local: l, visita: v, antes: marcador }, x => {
          avisar("");
          marcador = x.lista;
          if (!marcador.length) { marcador = null; avisar("No lo encontré. Mira que sea el marcador de ahora y prueba otra vez."); }
          else if (x.bueno) return ver(ponerMarcador(x.bueno, l, v));
          ver(verMarcador);
        });
      }, "p"),
      van ? fila(boton("▶ Volver al juego", volver), boton("Empezar otra vez", () => { marcador = null; ver(verMarcador); })) : null,
      atras());
  }
  const ponerMarcador = (d, l, v) => async poner => {
    const a = campo("Local"), b = campo("Visitante");
    a.value = l; b.value = v;
    const goles = () => {
      const g = [[d, numero(a.value)], [d + 0x2F4, numero(b.value)]];
      if (g.some(x => x[1] === null || x[1] < 0 || x[1] > 99)) { avisar("Pon de 0 a 99 goles"); return null; }
      return g;
    };
    poner(h("h2", {}, "⚽ ¡Lo encontré!"), fila(h("span", {}, "Local"), h("span", {}, "Visitante")), fila(a, b),
      fila(boton("Cambiar", async () => {
        const g = goles();
        if (!g) return;
        for (const [s, n] of g) await pedir("poner", { d: s, ancho: 4, valor: n });
        avisar("✓ Listo. Vuelve al partido para verlo.");
      }, "p"), boton("♾ Dejar fijo", async () => {
        const g = goles();
        if (!g) return;
        try {
          const c = [];
          for (const [s, n] of g) c.push((await orden("codigo", { d: s, ancho: 4, valor: n })).codigo);
          await sumar(`Marcador ${g[0][1]} a ${g[1][1]}`, c.join("\n"));
          await encontrado("Marcador");
        } catch (e) { avisar(String(e)); }
      })), atras());
  };

  /* ---- jugadores ---- */
  const HABILIDADES = ["Ataque", "Defensa", "Equilibrio", "Resistencia", "Velocidad", "Aceleración", "Reacción", "Agilidad", "Regate: control", "Regate: rapidez",
    "Pase corto: precisión", "Pase corto: rapidez", "Pase largo: precisión", "Pase largo: rapidez", "Tiro: puntería", "Tiro: potencia", "Tiro: técnica", "Tiro libre", "Efecto", "Cabeceo", "Salto",
    "Técnica", "Agresividad", "Mentalidad", "Portero", "Trabajo en equipo"];
  const PORTERO = 24;
  const a99 = (...i) => v => i.forEach(x => { v[x] = 99; });
  /** Mejoras de un toque: suben lo suyo y no tocan lo demás. */
  const MOLDES = [["⭐ Todo a 99", v => v.forEach((_, i) => { if (i !== PORTERO) v[i] = 99; })], ["🎯 Goleador", a99(0, 14, 15, 16, 19, 21, 6)], ["🚀 Rapidísimo", a99(3, 4, 5, 7, 8, 9)],
    ["🪄 Creador de juego", a99(10, 11, 12, 13, 17, 18, 21, 25)], ["🧱 Defensa imbatible", a99(1, 2, 3, 4, 6, 20, 22, 23)], ["🧤 Porterazo", a99(1, 2, 6, 20, 24)]];
  const GRUPOS = [["⚽ Ataque y tiro", [0, 14, 15, 16, 17, 18, 19]], ["🏃 Velocidad y regate", [4, 5, 6, 7, 8, 9, 21]], ["🎯 Pase", [10, 11, 12, 13, 25]], ["🛡 Defensa y físico", [1, 2, 3, 20, 22, 23]], ["🧤 Portero", [24]]];
  const plano = t => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

  /** Una lista de apellidos, todos al máximo de una vez. */
  async function mejorarVarios(nombres, reforma) {
    const bien = [], mal = [];
    for (const n of nombres) {
      const todos = (await orden("pes_buscar", { nombre: n })).lista;
      // «Silva» sale en muchos: solo se cambia si es uno.
      const casan = todos.filter(j => plano(j.nombre).split(/[ .]/).includes(plano(n)) || plano(n) === plano(j.nombre) || plano(n) === plano(j.camiseta || ""));
      const suyo_ = casan.length === 1 ? casan[0] : todos.length === 1 ? todos[0] : null;
      if (!suyo_) { mal.push(n); continue; }
      const v = [...suyo_.v];
      reforma(v);
      const cambios = v.map((x, i) => ({ i, v: x })).filter(c => c.v !== suyo_.v[c.i]);
      if (cambios.length) await orden("pes_cambiar", { nombre: suyo_.nombre, forma: suyo_.forma, sitios: suyo_.sitios, cambios });
      bien.push(suyo_.nombre);
    }
    return [bien.length ? "✓ Cambiados: " + bien.join(", ") : "", mal.length ? "No los encontré, o hay varios con ese nombre: " + mal.join(", ") : ""].filter(Boolean).join(" · ");
  }

  /** Estadísticas seguidas de un jugador: se escriben como se ven y REX busca dónde están juntas. */
  async function ficha(poner) {
    poner(h("h2", {}, "👤 Cambiar un jugador o personaje"));
    if (esPes()) {
      const quien = campo("Apellido, por ejemplo Falcao", false), donde = h("div", { style: "display:flex;flex-direction:column;gap:8px" });
      const buscar = () => {
        avisar("Buscando…");
        pedir("pes_buscar", { nombre: quien.value }, x => {
          avisar("");
          donde.replaceChildren();
          if (x.estado === "nombre") donde.append(gris("Encontré el nombre, pero no sus números. Prueba abajo con 4 números seguidos de su ficha."));
          if (x.estado === "nada") donde.append(gris("No veo ese nombre. Abre en el juego la pantalla de ese jugador y prueba otra vez, o escribe el nombre de la camiseta. En la versión japonesa los nombres no salen: usa los números, aquí abajo."));
          for (const j of x.lista) donde.append(boton(propio(`${j.nombre} · ${j.camiseta} · ${j.v[0]} / ${j.v[4]}`), () => ver(jugador(j))));
        });
      };
      quien.onkeydown = e => { if (e.key === "Enter") buscar(); };
      poner(h("p", {}, "Escribe el apellido del jugador y REX busca sus habilidades. Si no sale, abre en el juego la pantalla de ese jugador y prueba otra vez."),
        quien, boton("🔍 Buscar jugador", buscar, "p"), donde);
      const varios = campo("Falcao, Guarín, Yepes", false), dice = gris("");
      poner(tarjeta(h("h3", {}, "⭐ Varios jugadores de una vez"), gris("Escribe los apellidos separados por comas y toca lo que quieres para todos."), varios,
        fila(MOLDES.map(([n, f]) => boton(n, async () => {
          const l = [...new Set(varios.value.split(/[,\n]/).map(x => x.trim()).filter(x => x.length > 2))].slice(0, 30);
          if (!l.length) return avisar("Escribe al menos un apellido");
          dice.textContent = "Buscando…";
          try { dice.textContent = await mejorarVarios(l, f); } catch (e) { dice.textContent = String(e); }
        }))), dice), h("h3", {}, "O con sus números"));
    }
    const v = campo("78 82 65 90", false), sitio = h("div", { style: "display:flex;flex-direction:column;gap:8px" });
    const buscar = () => {
      const n = v.value.split(/[^0-9]+/).filter(Boolean).map(Number);
      pedir("ficha", { valores: n }, l => {
        sitio.replaceChildren();
        if (!l.length) sitio.append(gris("No aparecen juntos. Este juego puede guardarlos en otro orden o comprimidos; prueba con otros números o cámbialos con el editor de jugadores del propio juego."));
        l.forEach(([d, paso, a], i) => {
          const campos = n.map(x => { const c = campo(""); c.value = x; return c; });
          const cambiados = () => campos.map((c, k) => [d + k * paso, numero(c.value), k]).filter(([, x, k]) => x !== null && x !== n[k]);
          sitio.append(tarjeta(h("h3", {}, h("span", {}, l.length === 1 ? "La encontré" : "Ficha"), l.length === 1 ? null : propio(` ${i + 1} / ${l.length}`)), fila(campos),
            fila(boton("Cambiar", async () => {
              for (const [dd, x] of cambiados()) await pedir("poner", { d: dd, ancho: a, valor: x });
              avisar("Listo. Sal y entra a la pantalla del jugador para verlo.");
            }), boton("♾ Dejar fijo", async () => {
              const c = cambiados();
              if (!c.length) return avisar("Cambia primero algún número");
              try {
                const codigos = [];
                for (const [dd, x] of c) codigos.push((await orden("codigo", { d: dd, ancho: a, valor: x })).codigo);
                await sumar("Jugador cambiado", codigos.join("\n"));
                ver(trucos);
              } catch (e) { avisar(String(e)); }
            }, "p"))));
        });
      });
    };
    v.onkeydown = e => { if (e.key === "Enter") buscar(); };
    poner(h("p", {}, "Abre en el juego la pantalla con sus estadísticas. Escribe aquí 4 o más números seguidos, en el mismo orden y con espacios. Ejemplo: 78 82 65 90"), v,
      boton("🔍 Buscar la ficha", buscar, "p"), sitio, atras());
  }

  /** Las 26 habilidades de un jugador de PES, en el orden de pes.rs. */
  const jugador = j => async poner => {
    const antes = [...j.v], hoy = [...j.v], numeros = [];
    const pintar = i => { numeros[i].textContent = hoy[i]; numeros[i].classList.toggle("nuevo", hoy[i] !== antes[i]); };
    const todos = () => hoy.forEach((_, i) => pintar(i));
    const guardar = () => {
      const cambios = hoy.map((v, i) => ({ i, v })).filter(c => c.v !== antes[c.i]);
      if (!cambios.length) return avisar("Cambia primero algún número");
      pedir("pes_cambiar", { nombre: j.nombre, forma: j.forma, sitios: j.sitios, cambios }, () => {
        antes.splice(0, antes.length, ...hoy); j.v = [...hoy]; todos();
        avisar("✓ Listo. Para que quede para siempre, guarda los datos dentro del juego.");
      });
    };
    const grupos = GRUPOS.map(([grupo, cuales]) => tarjeta(h("h3", {}, grupo), ...cuales.map(i => {
      numeros[i] = h("b", { cls: "corto", style: "min-width:32px;text-align:center", "data-no-traducir": true });
      return h("div", { cls: "fila" }, h("span", { cls: "texto" }, HABILIDADES[i]),
        boton("−", () => { hoy[i] = Math.max(1, hoy[i] - 5); pintar(i); }, "corto"), numeros[i],
        boton("+", () => { hoy[i] = Math.min(99, hoy[i] + 5); pintar(i); }, "corto"));
    })));
    todos();
    poner(h("h2", {}, propio("👤 " + j.nombre)),
      fila(boton("✓ Guardar cambios", guardar, "p"), boton("⭐ Todo a 99", () => { MOLDES[0][1](hoy); todos(); }), boton("↺ Como estaba", () => { hoy.splice(0, hoy.length, ...antes); todos(); })),
      fila(MOLDES.slice(1).map(([n, f]) => boton(n, () => { f(hoy); todos(); }))), grupos,
      boton("✓ Guardar cambios", guardar, "p"), boton("← Buscar otro", () => ver(ficha)));
  };

  const editarCodigo = cual => async (poner, vigente) => {
    const l = await orden("trucos");
    if (!vigente()) return;
    const t = cual === null ? null : l[cual], [tipo, ejemplo] = guiaCodigo();
    const nombre = campo("Nombre del truco", false), codigo = h("textarea", { placeholder: ejemplo, "aria-label": "Código", spellcheck: "false" });
    nombre.value = t?.nombre || ""; codigo.value = t?.codigo || "";
    poner(h("h2", {}, t ? "✎ Editar truco" : "⌨ Código nuevo"),
      gris([h("span", {}, "Uno por renglón. Deben ser de la misma versión de tu juego (América, Europa o Japón). Tipo de código:"), propio(" " + tipo)]),
      nombre, codigo,
      // Si el código está mal, REX lo dice y no se guarda.
      boton("Guardar", () => {
        const x = { ...(t || { activo: true }), nombre: nombre.value.trim() || "Truco", codigo: codigo.value };
        const nueva = t ? l.map(y => (y === t ? x : y)) : [...l, x];
        antesDeTocar();
        pedir("trucos_poner", nueva, () => ver(trucos));
      }, "p"), atras());
  };

  /* ---------------- ajustes ---------------- */
  const paraPc = t => String(t).replace(/tu celular/g, "tu PC").replace(/el celular/g, "el PC").replace(/al celular/g, "al PC");
  async function ajustes(poner, vigente) {
    const opciones = await orden("opciones");
    if (!vigente()) return;
    const p = EmuComun.leer(J.id);
    // Fuera de REX se sabe cómo está cada ajuste; dentro, lo que se eligió.
    const hoy = J.dentro ? EmuComun.valores(opciones, p) : Object.fromEntries(opciones.map(o => [o.id, o.hoy]));
    const calidadHoy = J.dentro ? p.calidad : EmuComun.CALIDADES.find(([c]) => opciones.every(o => o.hoy === o[c]))?.[0];
    const guardar = (calidad, aj) => EmuComun.guardar(J.id, { ...p, calidad, aj, visto: EmuComun.huella(calidad, EmuComun.valores(opciones, { calidad, aj })) });
    async function aplicar(calidad, aj, cambiadas) {
      try {
        if (J.dentro) await orden("ajustes", { calidad, ajustes: EmuComun.valores(opciones, { calidad, aj }) });
        else {
          let aviso_ = "";
          const v = EmuComun.valores(opciones, { calidad, aj });
          for (const o of cambiadas) aviso_ = (await orden("opcion", { id: o.id, valor: v[o.id] })).aviso || aviso_;
          avisar(aviso_);
        }
        guardar(calidad, aj);
        ver(ajustes);
      } catch (e) { avisar(String(e)); }
    }
    if (!opciones.length) return poner(gris("Este juego no tiene ajustes que REX pueda cambiar."));
    poner(fila(EmuComun.CALIDADES.map(([c, n, d]) => boton([h("b", {}, n), h("br"), h("small", {}, d)], () => aplicar(c, {}, opciones), "", { "data-calidad": c, "aria-pressed": String(c === calidadHoy) }))));
    if (!J.dentro) poner(gris("Se cambian al momento. Algunos se notan al volver a abrir el juego."));
    const uno = h("div", {}, ...opciones.map(o => {
      const s = h("select", { "data-ajuste": o.id, onchange: () => aplicar(p.calidad, { ...(J.dentro ? p.aj : {}), [o.id]: s.value }, [o]) }, o.valores.map(x => h("option", { value: x.v }, paraPc(x.t))));
      s.value = hoy[o.id] ?? "";
      return h("label", { cls: "ajuste" }, h("b", {}, paraPc(o.nombre)), h("span", { cls: "gris" }, paraPc(o.explica)), s);
    }));
    const d = h("details", { ontoggle: () => { abiertoUno = d.open; } }, h("summary", {}, "Ajustes uno por uno"), uno);
    d.open = abiertoUno;
    poner(d);
  }
  let abiertoUno = false;

  /* ---------------- ayuda ---------------- */
  /* ---------------- controles (solo dentro de REX): se guardan y valen al momento ---------------- */
  async function controles(poner) { poner(window.RexControles.montar({ consola: J.consola, id: J.id, nombre: J.titulo })); }

  async function ayuda(poner) {
    const teclas = (t, q) => h("div", { cls: "fila" }, h("span", { cls: "corto" }, t.map(k => [h("kbd", { "data-no-traducir": true }, k), " "])), h("span", { cls: "texto" }, q));
    const mio = J.dentro ? await window.RexControles.leer(J.consola, J.id) : null;
    const suyas = mio && window.RexControles.filas(J.consola, mio).map(([t, n]) => teclas(t.map(k => window.RexIdioma?.t?.(window.RexControlesDatos.nombre(k)) ?? window.RexControlesDatos.nombre(k)), propio(n)));
    if (J.dentro) {
      poner(tarjeta(h("h3", {}, "Teclado"), ...(suyas || [teclas(["↑", "↓", "←", "→"], "Cruz"), teclas(["Z"], "Equis"), teclas(["X"], "Círculo"), teclas(["A"], "Cuadrado"), teclas(["S"], "Triángulo"),
        teclas(["Q", "W"], "L1 y R1"), teclas(["1", "2"], "L2 y R2"), teclas(["Enter"], "Start"), teclas(["Shift ⇧"], "Select (el de la derecha)"), teclas(["I", "J", "K", "L"], "Palanca izquierda")])),
        tarjeta(h("h3", {}, "Atajos"), teclas(["F5", "F9"], "Guardar y volver al lugar 1"), teclas(["F11"], "Pantalla completa"), suyas ? null : teclas(["Espacio"], "Cámara rápida"), teclas(["Esc", "F1", "Insert"], "Este panel")),
        tarjeta(h("h3", {}, "Mando"), h("p", {}, "El botón del medio, o Select y Start a la vez, abre este panel. En el panel: la cruz mueve, A toca y B vuelve.")));
    } else poner(tarjeta(h("h3", {}, "Cómo usar este panel"), h("p", {}, "El juego sigue corriendo: ponlo en pausa antes de usar el panel. Los controles son los de tu emulador."),
      h("p", {}, "Se abre con la tecla de trucos de REX o desde la ficha del juego. En el panel: la cruz mueve, A toca y B vuelve.")));
  }

  /* ---------------- teclado y mando ---------------- */
  const FOCO = "button:not(:disabled), input, select, textarea, summary";
  function mover(paso) {
    const l = [...document.querySelectorAll(FOCO)].filter(e => e.offsetParent);
    const i = l.indexOf(document.activeElement);
    const e = l[i < 0 ? 0 : (i + paso + l.length) % l.length];
    e?.focus();
    e?.scrollIntoView({ block: "nearest" });
  }
  addEventListener("keydown", e => {
    if (e.key === "Escape" || e.key === "Insert" || e.key === "F1") { e.preventDefault(); return volver(); }
    const t = document.activeElement?.tagName;
    const escribe = t === "TEXTAREA" || t === "SELECT" || (t === "INPUT" && document.activeElement.type === "text");
    const vertical = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
    const lado = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0;
    if (vertical && t !== "TEXTAREA" && t !== "SELECT") { e.preventDefault(); mover(vertical); }
    else if (lado && !escribe) { e.preventDefault(); mover(lado); }
  });
  /** B del mando: un paso atrás, y desde la primera pantalla, al juego. */
  function retroceder() {
    const b = [...cuerpo.querySelectorAll("button")].reverse().find(x => x.textContent.startsWith("←"));
    if (b) b.click(); else volver();
  }
  let apretados = {};
  setInterval(() => {
    if (document.hidden || !navigator.getGamepads) return;
    // Mientras se elige un botón o se prueba, el mando no mueve el panel (y al volver hay que soltar antes).
    if (document.querySelector(".rxc-captura, .rxc-prueba:focus")) { apretados = { arriba: true, abajo: true, izq: true, der: true, a: true, b: true }; return; }
    const m = [...navigator.getGamepads()].find(Boolean);
    if (!m) return;
    const ya = { arriba: m.buttons[12]?.pressed || m.axes[1] < -0.6, abajo: m.buttons[13]?.pressed || m.axes[1] > 0.6, izq: m.buttons[14]?.pressed || m.axes[0] < -0.6, der: m.buttons[15]?.pressed || m.axes[0] > 0.6, a: m.buttons[0]?.pressed, b: m.buttons[1]?.pressed };
    const toca = k => ya[k] && !apretados[k];
    const e = document.activeElement;
    if (toca("arriba")) mover(-1);
    if (toca("abajo")) mover(1);
    for (const [k, paso] of [["izq", -1], ["der", 1]]) if (toca(k)) {
      if (e?.tagName === "SELECT") { e.selectedIndex = Math.max(0, Math.min(e.options.length - 1, e.selectedIndex + paso)); e.dispatchEvent(new Event("change")); }
      else mover(paso);
    }
    if (toca("a")) e?.click();
    if (toca("b")) retroceder();
    apretados = ya;
  }, 80);

  /* ---------------- lo que cuenta el juego ---------------- */
  T.event.listen("emu", ({ payload: e }) => {
    if (e.evento === "panel") entrar();
    else if (e.evento === "marcha") $("#marcha").textContent = `${e.fps} FPS · ${e.velocidad} %`;
    else if (e.evento === "aviso") avisar(e.texto);
    else if (e.evento === "listo" && e.aviso) avisar(e.aviso);
  });
  // PS3 dice sus FPS si se le pregunta.
  setInterval(async () => {
    if (!J || J.dentro || J.consola === "ps4" || document.hidden) return;
    const r = await orden("fps").catch(() => null);
    if (r?.fps) $("#marcha").textContent = `${Math.round(r.fps)} FPS`;
  }, 2000);
  entrar();
})();
