// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Página «Emuladores»: la biblioteca de juegos de consola como en el celular (barra de consolas, cajas
// con lomo y ficha con sinopsis), con el emulador de cada una a un botón. Rust: juegos_consola.rs,
// emuladores.rs (PCSX2, RPCS3, shadPS4, PPSSPP, Kyty), consola.rs (REX Consola + núcleos libretro) y
// emu_juego.rs (PS1 y PSP dentro de REX; PS2 y PS3 con panel encima).
"use strict";
(() => {
  const raiz = document.getElementById("emuLista");
  if (!raiz) return;
  const CONSOLAS = [["ps1", "PS1"], ["psp", "PSP"], ["ps2", "PS2"], ["ps3", "PS3"], ["ps4", "PS4"], ["ps5", "PS5"], ["cl", "Clásicas"]];
  const CLASICAS = [["nes", "NES"], ["snes", "SNES"], ["gb", "GB/GBC"], ["gba", "GBA"], ["md", "Mega Drive"], ["nds", "DS"]];
  const NOMBRES = Object.fromEntries([...CONSOLAS.slice(0, 5), ...CLASICAS]);
  // Con qué se juega cada una: un emulador aparte o un núcleo dentro de REX.
  const APARTE = { ps2: "pcsx2", psp: "ppsspp", ps3: "rpcs3", ps4: "shadps4", ps5: "kyty" };
  const NUCLEO = { nes: "fceumm", snes: "snes9x", gb: "gambatte", gba: "mgba", md: "genesis_plus_gx", nds: "melondsds" };
  const EXTENSIONES = ["iso", "bin", "cue", "chd", "cso", "pbp", "m3u", "nes", "fds", "sfc", "smc", "gb", "gbc", "gba", "md", "gen", "smd", "sms", "gg", "nds"];
  const POR_PANEL = ["ps1", "psp", "ps2", "ps3", "ps4"]; // se abren con emu_jugar
  const DENTRO = ["ps1", "psp"]; // siempre dentro de REX; PS2 solo donde hay PS2REX (lo dice emu_motor)
  const dentroDe = c => DENTRO.includes(c) || (c === "ps2" && !!MOTORES.ps2?.dentro);
  /** ¿Ese juego va al emulador aparte? PSP: si se marcó. PS2: con PCSX2 instalado abre PCSX2, salvo que se quite la marca. */
  const aparteDe = j => (j.consola === "psp" ? !!EmuComun.leer(j.id).aparte
    : j.consola === "ps2" && (!dentroDe("ps2") || (!!externo("pcsx2")?.instalado && (EmuComun.leer(j.id).aparte ?? true))));
  const PARTIDAS = ["ps1", "psp", "ps2"];
  const COMPRIMIDO = /\.(zip|7z|rar|r\d\d|00\d)$/i;
  const TECLAS_DENTRO = "Flechas, Z/X/A/S, Q/W, Enter = Start · F5 guardar, F9 cargar, F11 pantalla completa, Espacio = rápido, Esc = panel del juego. Mandos USB o Bluetooth: el botón del medio abre el panel.";
  const TECLAS = "Flechas, Z/X/A/S, Q/W, Enter = Start · F5 guardar, F9 cargar, F6 píxeles originales o limpios, Espacio = rápido, Esc = salir. En Nintendo DS el ratón es el lápiz. Mandos USB o Bluetooth: cada uno es un jugador (hasta 4), se pueden conectar con el juego abierto.";

  let B = { carpetas: [], juegos: [] }, NUCLEOS = [], EXTERNOS = [], HALLADOS = null, BAJANDO = new Set();
  let tab = localStorage.getItem("rex.emu.consola") || "ps1";
  if (!CONSOLAS.some(c => c[0] === tab)) tab = "ps1";
  let filtro = "", cargado = false, error = "", buscando = false, buscado = false;
  const ARTE = new Map();
  const MOTORES = {}, FALLOS = new Map();
  let refrescarFicha = null;

  const idioma = () => window.RexIdioma?.actual || "es";
  const peso = b => (b > 1e9 ? (b / 1e9).toFixed(1).replace(".", ",") + " GB" : Math.max(1, Math.round(b / 1e6)) + " MB");
  const juego = id => B.juegos.find(j => j.id === id);
  const enTab = j => (tab === "cl" ? CLASICAS.some(c => c[0] === j.consola) && (!filtro || j.consola === filtro) : j.consola === tab);
  const cuantos = c => B.juegos.filter(j => (c === "cl" ? CLASICAS.some(x => x[0] === j.consola) : j.consola === c)).length;
  const dialogo = o => TAURI.dialog.open(o);

  /* ---------------- el emulador de cada consola ---------------- */
  const nucleo = id => NUCLEOS.find(n => n.id === id);
  const externo = id => EXTERNOS.find(e => e.id === id);
  const hallado = id => HALLADOS?.find(h => h.id === id);

  /** La ficha es un diálogo modal y tapa lo demás: la pregunta tiene que ir dentro. */
  function preguntar(titulo, html, si, no) {
    const r = window.RexPreguntar(titulo, html, si, no);
    const d = document.querySelector(".emuFicha[open]"), c = [...document.querySelectorAll("body > .rxs-capa")].pop();
    if (d && c) { d.append(c); c.querySelector('[data-r="0"]').focus(); }
    return r;
  }
  // Emuladores experimentales: la persona acepta el aviso una vez (se recuerda en este equipo).
  async function aceptado(id) {
    const e = externo(id);
    if (!e?.experimental || localStorage.getItem("rex-emu-exp-" + id)) return true;
    const ok = window.RexPreguntar ? await preguntar(`${e.nombre}: experimental`, `<p>${esc(e.experimental)}</p>`, "Entiendo, usarlo", "Cancelar") : confirm(e.experimental);
    if (ok) localStorage.setItem("rex-emu-exp-" + id, "1");
    return ok;
  }

  const btn = (a, texto, cls = "boton sec", extra = "") => `<button class="${cls}" data-a="${a}" ${extra}>${texto}</button>`;
  function franja() {
    if (!cargado) return "";
    let titulo = "", sub = "", principal = "", mas = "", aviso_ = "";
    const bajando = k => BAJANDO.has(k);
    const ps2rex = dentroDe("ps2") && MOTORES.ps2.nombre;
    if (dentroDe(tab) && !(tab === "ps2" && externo("pcsx2")?.instalado)) {
      const m = MOTORES[tab];
      titulo = "REX Consola";
      sub = "Se juega dentro de REX, sin BIOS";
      if (m?.propio) sub = "PSREX, el motor de PSP de REX, sin BIOS";
      if (tab === "ps2") sub = `${m.nombre}, sin BIOS. Abre menos juegos que PCSX2, pero no pide BIOS`;
      principal = !m ? "" : m.listo ? `<span class="emuListo">✓ Listo</span>`
        : bajando("motor-" + tab) || bajando("sistema-" + tab) ? btn("", "Bajando…", "boton sec", "disabled") : btn("bajar-motor", "Bajar (unos MB)", "boton", `data-n="${tab}"`);
      if (m?.listo && m.propio != null && !bajando("motor-psp")) {
        if (m.viejo) mas += btn("motor-propio", "Actualizar PSREX", "boton", 'data-si="1" data-al-dia="1"');
        mas += m.propio
        ? btn("motor-propio", "Volver al motor de siempre") : btn("motor-propio", "Probar PSREX, el PSP de REX", "boton sec", 'data-si="1"');
      }
      if (/^ps[12]$/.test(tab) && m?.listo && m.viejo) mas += bajando("motor-" + tab) ? btn("", "Bajando…", "boton", "disabled") : btn("bajar-motor", `Actualizar ${m.nombre || "el motor"}`, "boton", `data-n="${tab}"`);
      // PSP y PS2: PPSSPP y PCSX2 quedan como segunda opción, aparte.
      const sid = tab === "psp" ? "ppsspp" : tab === "ps2" ? "pcsx2" : "", e = externo(sid);
      if (e) {
        const h = hallado(sid);
        if (bajando("emulador-" + sid)) mas += btn("", "Bajando de GitHub…", "boton sec", "disabled");
        else {
          if (!e.instalado && h) mas += btn("usar", `Usar el ${e.nombre} que ya tengo`, "boton sec", `data-e="${sid}"`);
          if (e.instalado && e.abre_solo) mas += btn("abrir", `Abrir ${e.nombre}`, "boton sec", `data-e="${sid}"`);
          if (!e.manual) mas += btn("instalar", e.instalado ? `Actualizar ${e.nombre}` : `Bajar ${e.nombre}`, "boton sec", `data-e="${sid}"`);
          mas += btn("ubicar", `Elegir un ${e.nombre} que ya tengo`, "boton sec", `data-e="${sid}"`);
        }
      }
      mas += `<p class="ayuda" data-teclas="${tab}">${TECLAS_DENTRO}</p>`;
    } else if (tab === "cl") {
      const ids = filtro ? [NUCLEO[filtro]] : [...new Set(B.juegos.filter(j => enTab(j)).map(j => NUCLEO[j.consola]))];
      const faltan = ids.filter(i => nucleo(i) && !nucleo(i).instalado);
      titulo = "REX Consola";
      sub = "Se juega dentro de REX";
      principal = !ids.length ? "" : faltan.length
        ? (faltan.some(i => bajando("nucleo-" + i)) ? btn("", "Bajando…", "boton sec", "disabled") : btn("bajar-nucleo", "Bajar (unos MB)", "boton", `data-n="${esc(faltan.join(","))}"`))
        : `<span class="emuListo">✓ Listo</span>`;
      mas = (filtro === "nds" ? btn("bios", "Carpeta de BIOS") : "") + `<p class="ayuda" data-teclas="${filtro}">${TECLAS}</p>`;
    } else {
      const id = APARTE[tab], e = externo(id);
      if (!e) return "";
      titulo = e.nombre;
      sub = e.necesita;
      aviso_ = e.experimental;
      const h = hallado(id);
      if (bajando("emulador-" + id)) principal = btn("", "Bajando de GitHub…", "boton sec", "disabled");
      else if (e.instalado) principal = `<span class="emuListo">✓ Listo</span>`;
      else if (h) principal = btn("usar", "Elegir el que ya tengo", "boton", `data-e="${id}"`);
      else if (e.manual) principal = btn("ubicar", "Elegir el que ya tengo", "boton", `data-e="${id}"`);
      else principal = btn("instalar", "Bajar", "boton", `data-e="${id}"`);
      if (e.instalado && e.abre_solo) mas += btn("abrir", "Abrir el emulador", "boton sec", `data-e="${id}"`);
      if (!e.manual && (e.instalado || h)) mas += btn("instalar", e.propio ? "Usar el de REX" : e.instalado ? "Actualizar" : "Bajar", "boton sec", `data-e="${id}"`);
      if (e.instalado || !e.manual) mas += btn("ubicar", "Elegir otro que ya tengo", "boton sec", `data-e="${id}"`);
      if (e.version) sub = `${sub} · versión ${e.version}`;
      if (tab === "ps2" && ps2rex) mas += `<p class="ayuda">${ps2rex} juega sin BIOS: quita la marca de PCSX2 en la ficha del juego.</p>`;
    }
    return `<div class="emuFranja tarjeta" data-c="${tab}">
      <div class="emuFranjaTxt"><b data-no-traducir>${esc(titulo)}</b><small>${esc(sub)}</small></div>
      <div class="emuFranjaBts">${principal}${PARTIDAS.includes(tab) || tab === "cl" ? btn("controles", "🎮 Controles") : ""}${mas ? `<details class="emuMas"><summary class="boton sec">Más</summary><div>${mas}</div></details>` : ""}</div>
      ${aviso_ ? `<p class="emuAviso">⚠️ ${esc(aviso_)}</p>` : ""}</div>`;
  }

  /* ---------------- cajas ---------------- */
  const letras = n => esc((n.match(/[\p{L}\p{N}]+/gu) || [n]).slice(0, 2).map(p => [...p][0]).join("").toUpperCase());
  function caratula(j) {
    const img = ARTE.get(j.id)?.icono;
    return img ? `<span class="ico"><img src="${esc(img)}" alt=""></span>` : `<span class="ico gen"><span class="emuLetras" data-no-traducir>${letras(j.nombre)}</span></span>`;
  }
  const lomo = j => (j.consola ? esc(NOMBRES[j.consola] || j.consola) : "?");
  function caja(j, ultimo) {
    return `<button class="emuJuego${ultimo ? " emuUltimo" : ""}${j.existe ? "" : " emuFalta"}" data-a="ficha" data-id="${esc(j.id)}" data-c="${esc(j.consola)}">
      <span class="emuLomo">${lomo(j)}</span>${caratula(j)}
      <span class="emuDatos">${ultimo ? '<span class="emuEtq">Último que jugaste</span>' : ""}<b data-no-traducir>${esc(j.nombre)}</b>
      <small>${j.existe ? (j.consola ? peso(j.bytes) : "¿De qué consola es?") : "No está el archivo"}</small></span></button>`;
  }

  /* ---------------- emuladores que ya tiene ---------------- */
  function panelHallados() {
    if (!HALLADOS) return "";
    if (!HALLADOS.length) return `<div class="tarjeta emuHallados"><p class="ayuda">No encontré emuladores instalados en este PC.</p>${btn("cerrar-hallados", "Cerrar")}</div>`;
    return `<div class="tarjeta emuHallados"><h2>Emuladores que ya tienes</h2>
      <p class="ayuda">REX solo los lee. Toca «Usar estos» para usar el emulador y agregar sus juegos.</p>
      ${HALLADOS.map((h, i) => `<div class="emuFila"><span><b data-no-traducir>${esc(h.nombre)}</b><small data-no-traducir>${esc(h.carpeta)}</small>
        <small><span>Carpetas de juegos</span>: <span data-no-traducir>${h.carpetas.length}</span> · <span>Juegos</span>: <span data-no-traducir>${h.juegos.length}</span></small></span>
        ${btn("usar-estos", "Usar estos", "boton", `data-i="${i}"`)}</div>`).join("")}
      ${btn("cerrar-hallados", "Cerrar")}</div>`;
  }

  function carpetas() {
    if (!B.carpetas.length) return "";
    return `<details class="emuCarpetas tarjeta"><summary>Mis carpetas de juegos</summary>
      ${B.carpetas.map((c, i) => `<div class="emuFila"><small data-no-traducir>${esc(c)}</small>${btn("quitar-carpeta", "Quitar de la lista", "boton sec mini2", `data-i="${i}"`)}</div>`).join("")}
      <div class="emuBts">${btn("elegir-carpeta", "Elegir mi carpeta de juegos")}${btn("buscar", "Buscar juegos")}${btn("detectar", "Buscar emuladores que ya tengo")}</div></details>`;
  }

  function cuerpo() {
    if (!cargado) return `<div class="tarjeta"><p class="ayuda">Cargando…</p></div>`;
    if (error) return `<div class="tarjeta"><p class="ayuda">${esc(error)}</p></div>`;
    if (tab === "ps5") return `<div class="tarjeta"><p class="ayuda">PS5 no tiene lista de juegos: el juego se elige dentro de Kyty.</p></div>`;
    const mios = B.juegos.filter(enTab).sort((a, b) => a.nombre.localeCompare(b.nombre));
    const dudosos = B.juegos.filter(j => !j.consola).sort((a, b) => a.nombre.localeCompare(b.nombre));
    let html = "";
    if (tab === "cl") {
      html += `<div class="emuFiltro">${[["", "Todas"], ...CLASICAS].map(([c, n]) => btn("filtro", n, "chip" + (filtro === c ? " on" : ""), `data-c="${c}" aria-pressed="${filtro === c}"`)).join("")}</div>`;
    }
    if (mios.length) {
      const ultimo = mios.filter(j => j.ultima_vez && j.existe).sort((a, b) => b.ultima_vez - a.ultima_vez)[0];
      html += `<div class="emuRejilla">${ultimo ? caja(ultimo, true) : ""}${mios.map(j => caja(j)).join("")}
        <button class="emuNueva" data-a="agregar" data-c="${tab}"><span><i>＋</i>Agregar juego</span></button></div>`;
    } else {
      html += `<div class="tarjeta emuVacia"><h2>${B.juegos.length ? "Todavía no hay juegos de esta consola" : "Aquí van tus juegos"}</h2>
        <p class="ayuda">Elige la carpeta donde los tienes, o deja que REX busque los emuladores que ya usas. REX no trae juegos ni BIOS.</p>
        <div class="emuBts">${btn("elegir-carpeta", "Elegir mi carpeta de juegos", "boton")}${btn("detectar", "Buscar emuladores que ya tengo")}${btn("agregar", "＋ Agregar juego")}</div></div>`;
    }
    if (dudosos.length) html += `<h2 class="emuTit">¿De qué consola es?</h2><div class="emuRejilla">${dudosos.map(j => caja(j)).join("")}</div>`;
    return html;
  }

  function pintar() {
    const foco = document.activeElement, clave = foco && raiz.contains(foco) ? [foco.dataset.a, foco.dataset.id, foco.dataset.c, foco.dataset.tab] : null;
    const abiertas = [...raiz.querySelectorAll("details")].map(d => d.open);
    raiz.dataset.c = tab;
    raiz.innerHTML = `<div class="emuTabs" role="tablist">${CONSOLAS.map(([c, n]) => `<button role="tab" data-a="tab" data-tab="${c}" data-c="${c}" aria-selected="${c === tab}"><b>${n}</b><small data-no-traducir>${c === "ps5" ? "" : cuantos(c) || ""}</small></button>`).join("")}</div>
      ${franja()}${buscando ? '<p class="ayuda" role="status">Buscando juegos…</p>' : ""}${panelHallados()}${cuerpo()}${cargado && !error ? carpetas() : ""}`;
    raiz.querySelectorAll("details").forEach((d, i) => { d.open = !!abiertas[i]; });
    if (clave) [...raiz.querySelectorAll("button")].find(b => [b.dataset.a, b.dataset.id, b.dataset.c, b.dataset.tab].join() === clave.join())?.focus({ preventScroll: true });
    window.RexControles?.ponerFrases(raiz);
    pedirArte();
  }

  /* Las carátulas llegan después, de una en una: leer un disco no frena la pantalla. */
  let pidiendo = false;
  async function pedirArte() {
    if (pidiendo) return;
    pidiendo = true;
    for (;;) {
      const el = [...raiz.querySelectorAll(".emuJuego")].find(e => !ARTE.has(e.dataset.id));
      if (!el) break;
      const id = el.dataset.id, a = await invoke("emu_arte", { id }).catch(() => ({ icono: "", fondo: "" }));
      ARTE.set(id, a);
      const j = juego(id);
      if (j && a.icono) raiz.querySelectorAll(".emuJuego").forEach(e => { if (e.dataset.id === id) e.querySelector(".ico").outerHTML = caratula(j); });
    }
    pidiendo = false;
  }

  /* ---------------- cargar ---------------- */
  const poner = b => { if (b?.juegos) B = b; };
  async function estado() {
    BAJANDO = new Set(await invoke("descargas_en_curso").catch(() => []));
    [NUCLEOS, EXTERNOS] = await Promise.all([invoke("consola_nucleos"), invoke("emuladores_lista")]);
    await Promise.all([...DENTRO, "ps2"].map(async c => { MOTORES[c] = await invoke("emu_motor", { consola: c }).catch(() => null); }));
  }
  async function buscar() {
    if (buscando) return;
    buscando = true; pintar();
    try { poner(await invoke("emu_buscar")); } catch (e) { aviso(String(e), "#f55"); }
    buscando = false; ARTE.clear(); pintar();
  }
  let turno = 0;
  async function abrir() {
    const mio = ++turno;
    try {
      const [b] = await Promise.all([invoke("emu_biblioteca"), estado()]);
      if (mio !== turno) return;
      poner(b); error = "";
    } catch (e) { error = String(e); }
    cargado = true;
    pintar();
    // La primera vez de cada sesión se revisan las carpetas por detrás.
    if (!error && !buscado && (B.carpetas.length || B.juegos.length)) { buscado = true; buscar(); }
  }

  /* ---------------- jugar ---------------- */
  async function bajarNucleos(ids) {
    for (const id of ids) { BAJANDO.add("nucleo-" + id); pintar(); try { await invoke("consola_bajar", { id }); } finally { BAJANDO.delete("nucleo-" + id); } }
    NUCLEOS = await invoke("consola_nucleos");
  }
  async function abrirPanel() { try { await invoke("emu_panel", { mostrar: true }); } catch (e) { aviso(String(e), "#f55"); } }
  async function bajarMotor(consola, propio = null) {
    BAJANDO.add("motor-" + consola); pintar();
    try { await invoke("emu_motor_bajar", { consola, propio }); }
    finally { BAJANDO.delete("motor-" + consola); MOTORES[consola] = await invoke("emu_motor", { consola }).catch(() => null); pintar(); }
  }
  /** El único sitio que abre un juego. */
  async function jugarJuego(j, { seguir = false } = {}) {
    if (!j.existe) return aviso("Ese archivo ya no está. Conecta el disco o quítalo de la lista.", "#f5b400");
    if (!j.consola) return aviso("Primero dile a REX de qué consola es", "#f5b400");
    await estado();
    if (!(j.consola === "psp" && EmuComun.leer(j.id).aparte)) await window.RexControles?.primeraVez(j);
    if (POR_PANEL.includes(j.consola)) {
      const abierto = await invoke("emu_abierto");
      if (abierto) {
        const si = await preguntar("Ya hay un juego abierto", `<p data-no-traducir>${esc(abierto.titulo)}</p>`, "Abrir su panel", "Cancelar");
        if (si) await abrirPanel();
        return;
      }
      const aparte = aparteDe(j);
      const emu = aparte || !dentroDe(j.consola) ? APARTE[j.consola] : "";
      if (emu && !(await aceptado(emu))) return;
      const motor = await invoke("emu_motor", { consola: j.consola, aparte });
      const p = EmuComun.adoptar(j.id, await invoke("emu_recuerdo", { consola: j.consola, id: j.id }).catch(() => null));
      const pedido = { consola: j.consola, ruta: j.ruta, id: j.id, serie: j.serie || "", titulo: j.nombre, calidad: p.calidad, ajustes: EmuComun.valores(motor.opciones, p), seguir, llena: false, aparte };
      FALLOS.delete(j.id);
      try { await invoke("emu_jugar", { juego: pedido }); }
      catch (e) {
        if (String(e) === "FALTA_EMULADOR") return aviso("Primero baja el emulador o elige el que ya tienes", "#f5b400");
        if (String(e) !== "FALTA_MOTOR") throw e;
        aviso("Bajando lo que falta para jugar…");
        await bajarMotor(j.consola);
        await invoke("emu_jugar", { juego: pedido });
      }
    } else if (APARTE[j.consola]) {
      if (!(await aceptado(APARTE[j.consola]))) return;
      if (!externo(APARTE[j.consola])?.instalado) return aviso("Primero baja el emulador o elige el que ya tienes", "#f5b400");
      await invoke("emulador_jugar", { id: APARTE[j.consola], juego: j.ruta });
    } else {
      const n = NUCLEO[j.consola];
      if (!nucleo(n)?.instalado) { aviso("Bajando lo que falta para jugar…"); await bajarNucleos([n]); }
      await invoke("consola_jugar", { rom: j.ruta, nucleo: n, consola: j.consola, juego: j.id });
    }
    poner(await invoke("emu_editar", { id: j.id, jugado: true }));
    pintar();
    refrescarFicha?.();
  }

  /* ---- tiempo jugado y lo que cuenta el juego ---- */
  const claveTiempo = id => "rex.emu.jugado." + id;
  const jugado = id => +localStorage.getItem(claveTiempo(id)) || 0;
  const duracion = s => (s < 60 ? "menos de 1 min" : s < 3600 ? `${Math.floor(s / 60)} min` : `${Math.floor(s / 3600)} h ${Math.floor(s / 60) % 60} min`);
  function delJuego(e) {
    if (e.evento === "aviso") aviso(e.texto);
    else if (e.evento === "listo") { if (e.aviso) aviso(e.aviso); refrescarFicha?.(); }
    else if (e.evento === "fin") {
      if (e.segundos > 0 && e.abrio !== false) try { localStorage.setItem(claveTiempo(e.id), jugado(e.id) + Math.round(e.segundos)); } catch {}
      if (e.error) { FALLOS.set(e.id, e.error); aviso(e.error, "#f55"); }
      refrescarFicha?.();
    }
  }

  /* ---- lo de cada juego en su ficha: calidad, seguir, panel y tiempo ---- */
  const paraPc = t => String(t).replace(/tu celular/g, "tu PC").replace(/el celular/g, "el PC").replace(/al celular/g, "al PC");
  let turnoExtra = 0;
  async function extra(j, d) {
    const hueco = d.querySelector(".emuExtra"), mio = ++turnoExtra;
    if (!hueco || !j.consola) return;
    const porPanel = POR_PANEL.includes(j.consola);
    const [motor, rec, abierto] = await Promise.all([
      porPanel && j.consola !== "ps4" ? invoke("emu_motor", { consola: j.consola, aparte: aparteDe(j) }).catch(() => null) : null,
      porPanel ? invoke("emu_recuerdo", { consola: j.consola, id: j.id }).catch(() => null) : null,
      porPanel ? invoke("emu_abierto").catch(() => null) : null,
    ]);
    if (mio !== turnoExtra || !hueco.isConnected) return;
    const aparte = aparteDe(j);
    const abiertoEste = abierto && abierto.id === j.id;
    const opciones = motor?.opciones || [];
    const p = EmuComun.adoptar(j.id, rec);
    const valor = EmuComun.valores(opciones, p);
    const unoAbierto = !!hueco.querySelector("details")?.open, foco = hueco.contains(document.activeElement) ? document.activeElement.dataset : null;
    const clave = foco ? [foco.x, foco.calidad, foco.ajuste].join() : "";
    const fallo = FALLOS.get(j.id);
    hueco.innerHTML = `${fallo ? `<p class="emuFallo" role="alert">⚠️ ${esc(fallo)}</p>` : ""}
      ${abiertoEste ? '<button class="boton" data-x="panel">Abrir panel del juego</button>' : ""}
      ${!abierto && rec?.seguir && dentroDe(j.consola) && !aparte ? '<button class="boton sec" data-x="seguir">Seguir donde quedaste</button>' : ""}
      ${opciones.length ? `<div class="emuCalidad" role="group" aria-label="Calidad">${EmuComun.CALIDADES.map(([c, n, t]) => `<button class="chip${p.calidad === c ? " on" : ""}" data-calidad="${c}" aria-pressed="${p.calidad === c}"><b>${n}</b><small>${t}</small></button>`).join("")}</div>
      <details class="emuUno"><summary class="boton sec">Ajustes uno por uno</summary><div>${opciones.map(o => `<label><b>${esc(paraPc(o.nombre))}</b><small>${esc(paraPc(o.explica))}</small>
        <select data-ajuste="${esc(o.id)}">${o.valores.map(v => `<option value="${esc(v.v)}">${esc(paraPc(v.t))}</option>`).join("")}</select></label>`).join("")}</div></details>` : ""}
      ${PARTIDAS.includes(j.consola) ? '<button class="boton sec" data-x="partidas">💾 Partidas guardadas</button>' : ""}
      ${jugado(j.id) ? `<p class="emuJugado"><span>Jugado</span>: <span data-no-traducir>${duracion(jugado(j.id))}</span></p>` : ""}`;
    hueco.querySelectorAll("select").forEach(x => { x.value = valor[x.dataset.ajuste]; });
    const uno = hueco.querySelector("details");
    if (uno) uno.open = unoAbierto;
    if (clave) [...hueco.querySelectorAll("button, select")].find(x => [x.dataset.x, x.dataset.calidad, x.dataset.ajuste].join() === clave)?.focus({ preventScroll: true });
    hueco.onclick = async ev => {
      const b = ev.target.closest("button");
      if (!b) return;
      if (b.dataset.calidad) { EmuComun.guardar(j.id, { ...EmuComun.leer(j.id), calidad: b.dataset.calidad, aj: {} }); extra(j, d); }
      else if (b.dataset.x === "panel") abrirPanel();
      else if (b.dataset.x === "partidas") RexEmuPartidas.abrir(j);
      else if (b.dataset.x === "seguir") { b.disabled = true; try { await jugarJuego(j, { seguir: true }); } catch (e) { aviso(String(e), "#f55"); } b.disabled = false; }
    };
    hueco.onchange = ev => {
      const id = ev.target.dataset.ajuste;
      if (!id) return;
      const q = EmuComun.leer(j.id);
      EmuComun.guardar(j.id, { ...q, aj: { ...q.aj, [id]: ev.target.value } });
    };
    // PSP y PS2: con su emulador aparte, por juego.
    const mas = d.querySelector(".emuOpciones > div");
    if (mas && j.consola === "psp") texturas(j, d, mas);
    mas?.querySelector(".emuAparte")?.remove();
    const otro = j.consola === "psp" ? externo("ppsspp") : j.consola === "ps2" && dentroDe("ps2") ? externo("pcsx2") : null;
    if (mas && otro?.instalado) {
      mas.insertAdjacentHTML("afterbegin", `<label class="emuAparte"><input type="checkbox"> <span>Abrir este juego en ${otro.nombre} (programa aparte)</span></label>`);
      const c = mas.querySelector(".emuAparte input");
      c.checked = aparte;
      c.onchange = () => { EmuComun.guardar(j.id, { ...EmuComun.leer(j.id), aparte: c.checked }); extra(j, d); };
    }
  }

  /** Paquete de texturas HD de un juego de PSP (solo dentro de REX): ponerlo, cambiarlo o quitarlo. */
  async function texturas(j, d, mas) {
    const serie = j.serie || "", hay = serie ? await invoke("emu_texturas", { serie }).catch(() => false) : false;
    if (!mas.isConnected) return;
    mas.querySelector(".emuTexturas")?.remove();
    mas.insertAdjacentHTML("afterbegin", `<div class="emuTexturas"><div class="emuBts"><button class="boton sec" data-t="poner">${hay ? "Cambiar texturas HD" : "Poner texturas HD"}</button>${hay ? '<button class="boton sec" data-t="quitar">Quitar texturas HD</button>' : ""}</div>
      <p class="ayuda" role="status">Elige el .zip de un paquete de texturas hecho para este juego. REX no baja ni recomienda paquetes. Se nota al abrir el juego dentro de REX.</p></div>`);
    const caja = mas.querySelector(".emuTexturas"), estado = caja.querySelector("[role=status]");
    const marcar = si => {
      const p = EmuComun.leer(j.id), aj = { ...p.aj };
      delete aj.texture_replacement;
      EmuComun.guardar(j.id, { ...p, aj, hd: si });
      extra(j, d);
    };
    caja.onclick = async e => {
      const que = e.target.closest("button")?.dataset.t;
      if (!que) return;
      try {
        if (que === "quitar") {
          if (!(await preguntar("¿Quitar las texturas HD?", "<p>Se borran del equipo. Tu paquete .zip no se toca.</p>", "Quitar", "Cancelar"))) return;
          await invoke("emu_texturas_quitar", { serie });
          marcar(false);
          return aviso("Texturas HD quitadas");
        }
        const ruta = await dialogo({ title: "Elige el paquete de texturas HD", filters: [{ name: "Comprimidos", extensions: ["zip", "7z", "rar"] }] });
        if (!ruta) return;
        if (hay && !(await preguntar("Ya hay un paquete", "<p>¿Lo cambio por este?</p>", "Cambiarlo", "Cancelar"))) return;
        caja.querySelectorAll("button").forEach(b => { b.disabled = true; });
        const soltar = await window.__TAURI__.event.listen("texturas-avance", ({ payload }) => { estado.textContent = `Poniendo las texturas… ${payload} %`; });
        try { await invoke("emu_texturas_poner", { ruta, serie, reemplazar: hay }); } finally { soltar(); }
        marcar(true);
        aviso("Texturas HD puestas");
      } catch (x) {
        aviso(String(x), "#f55");
        caja.querySelectorAll("button").forEach(b => { b.disabled = false; });
      }
    };
  }

  /* ---------------- ficha ---------------- */
  const DE = { mia: "Escrita por ti", Steam: "De Steam", Wikipedia: "De Wikipedia", VNDB: "De VNDB" };
  function ficha(id) {
    let j = juego(id);
    if (!j) return;
    document.querySelector(".emuFicha")?.remove();
    const d = document.createElement("dialog");
    d.className = "emuFicha";
    d.setAttribute("aria-modal", "true");
    document.body.append(d);
    let sin, sinEstado = "", abierta = false;
    const avisos = document.getElementById("avisos"); // los avisos van dentro mientras la ficha esté abierta
    const cerrar = () => { refrescarFicha = null; document.body.append(avisos); d.close(); d.remove(); raiz.querySelector(`.emuJuego[data-id="${CSS.escape(id)}"]`)?.focus({ preventScroll: true }); };
    d.addEventListener("cancel", e => { e.preventDefault(); d.querySelector(".rxs-capa") || cerrar(); });
    d.addEventListener("keydown", e => {
      if (e.key !== "Escape") return;
      e.preventDefault(); e.stopPropagation();
      const no = d.querySelector('.rxs-capa [data-r="0"]');
      if (no) no.click(); else cerrar();
    });

    function sinopsis() {
      const c = d.querySelector(".emuSinopsis");
      if (!c) return;
      const boton = (a, t, cls = "boton sec") => `<button class="${cls}" data-s="${a}">${t}</button>`;
      if (sinEstado === "buscando") c.innerHTML = '<p class="ayuda">Buscando sinopsis…</p>';
      else if (sinEstado === "escribir") {
        c.innerHTML = `<textarea rows="6" maxlength="2500" aria-label="Sinopsis" placeholder="Escribe de qué va el juego…"></textarea><div class="emuBts">${boton("guardar", "Guardar", "boton")}${boton("volver", "Cancelar")}</div>`;
        const t = c.querySelector("textarea"); t.value = sin?.texto || ""; t.focus();
      } else if (sin) {
        c.innerHTML = `<p class="emuTexto${abierta ? " abierta" : ""}" data-no-traducir>${esc(sin.texto)}</p>${boton("mas", abierta ? "Leer menos" : "Leer más", "emuEnlace emuLeer")}
          <div class="emuPie"><span>${DE[sin.fuente] || ""}</span>${boton("escribir", "✏️ Escribirla", "emuEnlace")}</div>`;
        requestAnimationFrame(() => { const p = c.querySelector(".emuTexto"), m = c.querySelector(".emuLeer"); if (p && m) m.hidden = !abierta && p.scrollHeight <= p.clientHeight + 1; });
      } else {
        const falta = sinEstado === "nada" ? '<p class="ayuda">No encontré la sinopsis de este juego.</p>' : sinEstado === "fallo" ? '<p class="ayuda">No pude buscar. Revisa tu internet.</p>' : "";
        c.innerHTML = `${falta}<div class="emuBts">${boton("buscar", "🔎 Buscar sinopsis en internet")}${boton("escribir", "✏️ Escribirla")}</div><p class="ayuda">REX manda solo el nombre del juego a Wikipedia.</p>`;
      }
    }
    async function buscarSinopsis() {
      sinEstado = "buscando"; sinopsis();
      try { sin = await invoke("emu_sinopsis", { id, idioma: idioma(), buscar: true }); sinEstado = sin ? "" : "nada"; }
      catch { sinEstado = "fallo"; }
      sinopsis();
    }

    function dibujar() {
      const a = ARTE.get(id) || {}, fondo = a.fondo || a.icono;
      d.dataset.c = j.consola;
      d.innerHTML = `<div class="emuFondo">${fondo ? `<img class="${a.fondo ? "" : "borroso"}" src="${esc(fondo)}" alt="">` : ""}</div>
        <button class="emuCerrar" data-a="cerrar" aria-label="Cerrar">✕</button>
        <div class="emuCuerpo">
          <div class="emuPortada" data-c="${esc(j.consola)}"><span class="emuLomo">${lomo(j)}</span>${caratula(j)}</div>
          <div class="emuInfo">
            <h2 data-no-traducir>${esc(j.nombre)}</h2>
            <dl><div><dt>Consola</dt><dd>${esc(NOMBRES[j.consola] || "¿De qué consola es?")}</dd></div><div><dt>Peso</dt><dd data-no-traducir>${peso(j.bytes)}</dd></div>${j.serie ? `<div><dt>Serie</dt><dd data-no-traducir>${esc(j.serie)}</dd></div>` : ""}</dl>
            ${j.consola ? "" : `<label class="emuPregunta">¿De qué consola es? ${selector()}</label>`}
            <button class="boton grande emuJugar" data-a="jugar"${j.existe ? "" : " disabled"}>▶ Jugar</button>
            ${PARTIDAS.includes(j.consola) || NUCLEO[j.consola] ? '<button class="boton sec" data-a="controles">🎮 Controles</button>' : ""}
            <div class="emuSinopsis"></div>
            <div class="emuExtra" data-id="${esc(id)}" data-consola="${esc(j.consola)}"></div>
            <details class="emuOpciones"><summary class="boton sec">Más</summary><div>
              <form class="emuNombre"><input name="nombre" maxlength="200" aria-label="Nombre" value="${esc(j.nombre)}"><button class="boton sec">Cambiar nombre</button></form>
              <label>Consola ${selector()}</label>
              <div class="emuBts"><button class="boton sec" data-a="portada">Poner portada</button><button class="boton sec" data-a="sin-portada">Quitar mi portada</button>
              <button class="boton sec" data-a="carpeta">Abrir su carpeta</button><button class="boton sec" data-a="quitar">Quitar de la lista</button></div>
              <p class="ayuda">Quitar de la lista no borra ningún archivo.</p></div></details>
          </div></div>`;
      d.append(avisos);
      d.querySelectorAll("select").forEach(s => { s.value = j.consola; });
      sinopsis();
      extra(j, d);
    }
    const selector = () => `<select name="consola"><option value="">La que detecte REX</option>${Object.entries(NOMBRES).map(([c, n]) => `<option value="${c}">${n}</option>`).join("")}</select>`;

    async function editar(cambios) {
      poner(await invoke("emu_editar", { id, ...cambios }));
      if ("portada" in cambios) { ARTE.delete(id); ARTE.set(id, await invoke("emu_arte", { id })); }
      j = juego(id);
      pintar();
      if (!j) return cerrar();
      dibujar();
    }
    d.addEventListener("submit", e => { e.preventDefault(); editar({ nombre: e.target.nombre.value }).catch(x => aviso(String(x), "#f55")); });
    d.addEventListener("change", e => { if (e.target.name === "consola") editar({ consola: e.target.value }).catch(x => aviso(String(x), "#f55")); });
    d.addEventListener("click", async e => {
      if (e.target === d) return cerrar();
      const b = e.target.closest("button");
      if (!b) return;
      const { a, s } = b.dataset;
      try {
        if (a === "cerrar") cerrar();
        if (a === "controles") RexControles.abrir({ tipo: "consola", consola: j.consola, id: j.id, nombre: j.nombre });
        if (a === "jugar") { b.disabled = true; try { await jugarJuego(j); } finally { b.disabled = false; } }
        if (a === "portada") { const r = await dialogo({ title: "Elige la portada", filters: [{ name: "Imágenes", extensions: ["png", "jpg", "jpeg", "webp", "gif"] }] }); if (r) await editar({ portada: r }); }
        if (a === "sin-portada") await editar({ portada: "" });
        if (a === "carpeta") { const i = Math.max(j.ruta.lastIndexOf("/"), j.ruta.lastIndexOf("\\")); await invoke("seguridad_mostrar", { carpeta: j.ruta.slice(0, i + 1), ruta: j.ruta.slice(i + 1) }); }
        if (a === "quitar") await editar({ oculto: true });
        if (s === "buscar") { localStorage.setItem("rex.sinopsis", "1"); await buscarSinopsis(); }
        if (s === "mas") { abierta = !abierta; sinopsis(); }
        if (s === "escribir") { sinEstado = "escribir"; sinopsis(); }
        if (s === "volver") { sinEstado = ""; sinopsis(); }
        if (s === "guardar") { sin = await invoke("emu_sinopsis_guardar", { id, texto: d.querySelector("textarea").value }); sinEstado = ""; sinopsis(); }
      } catch (x) { aviso(String(x), "#f55"); }
    });

    refrescarFicha = () => { if (d.isConnected) extra(j, d); };
    dibujar();
    d.showModal();
    d.querySelector(".emuJugar").focus();
    (async () => {
      if (!ARTE.has(id)) ARTE.set(id, await invoke("emu_arte", { id }).catch(() => ({ icono: "", fondo: "" })));
      sin = await invoke("emu_sinopsis", { id, idioma: idioma(), buscar: false }).catch(() => null);
      if (!d.isConnected) return;
      const a = ARTE.get(id);
      if (a.icono || a.fondo) { dibujar(); d.querySelector(".emuJugar").focus(); } else sinopsis();
      // Ya dio permiso antes: se busca sola.
      if (!sin && localStorage.getItem("rex.sinopsis") === "1") buscarSinopsis();
    })();
  }

  /* ---------------- juegos en .zip, .7z y .rar ---------------- */
  let alAvanzar = null;
  const LADO = "Se saca a una carpeta al lado del comprimido. El original no se toca.";
  function hoja(html) {
    const d = document.createElement("dialog");
    d.className = "emuHoja emuSacar";
    d.innerHTML = `<div class="emuHojaCuerpo">${html}<p class="ayuda">${LADO}</p></div>`;
    document.body.append(d);
    d.showModal();
    return d;
  }
  /** La clave solo pasa por aquí: no se guarda ni sale en avisos. null = la persona no quiso. */
  const pedirClave = (archivo, mala) => new Promise(res => {
    const d = hoja(`<h2>Este archivo tiene clave</h2><p class="ayuda" data-no-traducir>${esc(archivo)}</p>
      ${mala ? '<p class="emuFallo" role="alert">Esa clave no abre este archivo</p>' : ""}
      <form><label><span>Clave</span><input type="password" name="clave" autocomplete="off" spellcheck="false" required></label>
      <label class="emuVer"><input type="checkbox" name="ver"> <span>Ver la clave</span></label>
      <div class="emuBts"><button class="boton">Abrir</button><button type="button" class="boton sec">Cancelar</button></div></form>`);
    const f = d.querySelector("form");
    const fin = r => { f.reset(); d.close(); d.remove(); res(r); };
    f.ver.onchange = () => { f.clave.type = f.ver.checked ? "text" : "password"; };
    f.onsubmit = e => { e.preventDefault(); if (f.clave.value) fin(f.clave.value); };
    f.querySelector('[type="button"]').onclick = () => fin(null);
    d.oncancel = e => { e.preventDefault(); fin(null); };
    f.clave.focus();
  });
  /** Saca el juego al lado del comprimido y devuelve su ruta (con `pc`, la carpeta del juego). null = cancelado. */
  async function sacar(ruta, pc = false) {
    const archivo = ruta.split(/[\\/]/).pop();
    let clave = null;
    for (;;) {
      const d = hoja(`<h2>Sacando el juego…</h2><p class="ayuda" data-no-traducir>${esc(archivo)}</p>
        <progress max="100" value="0" aria-label="Avance"></progress><p class="ayuda emuPct" role="status" data-no-traducir>0 %</p><button type="button" class="boton sec">Cancelar</button>`);
      const cancelar = () => invoke("emu_sacar_cancelar").catch(() => {});
      d.querySelector("button").onclick = cancelar;
      d.oncancel = e => { e.preventDefault(); cancelar(); };
      alAvanzar = a => {
        const p = Math.min(100, Math.floor((a.hechos / (a.total || 1)) * 100));
        d.querySelector("progress").value = p;
        d.querySelector(".emuPct").textContent = p + " %";
      };
      let mal = "";
      try { return await invoke("emu_sacar", { ruta, clave, pc }); }
      catch (e) { mal = String(e); }
      finally { alAvanzar = null; d.close(); d.remove(); }
      if (mal === "Cancelado") return null;
      if (mal !== "clave:pide" && mal !== "clave:mala") throw mal;
      clave = await pedirClave(archivo, mal === "clave:mala");
      if (clave === null) return null;
    }
  }

  async function agregarJuego(r) {
    if (COMPRIMIDO.test(r) && !(r = await sacar(r))) return;
    poner(await invoke("emu_agregar", { ruta: r }));
    ARTE.clear();
    const j = B.juegos.find(x => x.ruta === r);
    if (j?.consola) { tab = CLASICAS.some(c => c[0] === j.consola) ? "cl" : j.consola; filtro = ""; localStorage.setItem("rex.emu.consola", tab); }
    pintar();
  }
  // «Abrir juego» también recibe comprimidos: los de PC salen a su carpeta y los de consola siguen por aquí.
  window.RexComprimido = {
    es: r => COMPRIMIDO.test(r),
    sacar: r => sacar(r, true),
    async consola(r) { ir("emuladores"); await agregarJuego(r); },
  };

  /* ---------------- acciones de la página ---------------- */
  async function elegirCarpeta() {
    const c = await dialogo({ directory: true, title: "Carpeta de tus juegos de consola" });
    if (!c) return;
    poner(await invoke("emu_carpeta", { ruta: c, quitar: false }));
    buscado = true;
    await buscar();
  }
  async function usarHallado(h) {
    if (!(await aceptado(h.id))) return;
    await invoke("emulador_ubicar", { id: h.id, carpetaUsuario: h.carpeta });
    for (const c of h.carpetas) await invoke("emu_carpeta", { ruta: c, quitar: false });
    let fallos = 0;
    for (const r of h.juegos) await invoke("emu_agregar", { ruta: r }).catch(() => fallos++);
    await estado();
    aviso("Listo");
    await buscar();
    if (fallos) aviso("Algunos juegos anotados en el emulador no se pudieron leer", "#f5b400");
  }

  raiz.addEventListener("click", async ev => {
    const b = ev.target.closest("button[data-a]");
    if (!b) return;
    const { a, e: emu, i, id } = b.dataset;
    try {
      if (a === "tab") { tab = b.dataset.tab; filtro = ""; localStorage.setItem("rex.emu.consola", tab); pintar(); }
      else if (a === "filtro") { filtro = b.dataset.c; pintar(); }
      else if (a === "ficha") ficha(id);
      else if (a === "controles") RexControles.abrir(tab === "cl" ? { tipo: "consola", consola: filtro || B.juegos.find(j => CLASICAS.some(c => c[0] === j.consola))?.consola || "snes", elegir: CLASICAS.map(c => c[0]) } : { tipo: "consola", consola: tab });
      else if (a === "elegir-carpeta") await elegirCarpeta();
      else if (a === "buscar") await buscar();
      else if (a === "quitar-carpeta") { poner(await invoke("emu_carpeta", { ruta: B.carpetas[+i], quitar: true })); pintar(); }
      else if (a === "agregar") {
        const r = await dialogo({ title: "Elige el juego", filters: [{ name: "Juegos", extensions: [...EXTENSIONES, "zip", "7z", "rar"] }] });
        if (r) await agregarJuego(r);
      }
      else if (a === "detectar") {
        b.disabled = true; b.textContent = "Buscando…";
        try { HALLADOS = await invoke("emu_detectar"); } finally { pintar(); }
        raiz.querySelector(".emuHallados")?.scrollIntoView({ block: "nearest" });
      }
      else if (a === "cerrar-hallados") { HALLADOS = null; pintar(); }
      else if (a === "usar-estos") { b.disabled = true; await usarHallado(HALLADOS[+i]); }
      else if (a === "usar") await usarHallado(hallado(emu));
      else if (a === "bios") await invoke("consola_bios");
      else if (a === "bajar-nucleo") { await bajarNucleos(b.dataset.n.split(",")); aviso("Listo para jugar"); pintar(); }
      else if (a === "motor-propio") {
        const si = !!b.dataset.si;
        await bajarMotor("psp", si);
        aviso(b.dataset.alDia ? "PSREX quedó al día" : si ? "PSREX quedó puesto. Sus partidas rápidas van aparte; las del juego son las mismas" : "Volvió el motor de siempre");
      }
      else if (a === "bajar-motor") { await bajarMotor(b.dataset.n); aviso("Listo para jugar"); }
      else if (a === "abrir") { if (await aceptado(emu)) await invoke("emulador_jugar", { id: emu, juego: null }); }
      else if (a === "instalar") {
        if (!(await aceptado(emu))) return;
        BAJANDO.add("emulador-" + emu); pintar();
        try { aviso(`Instalado (${await invoke("emulador_instalar", { id: emu })})`); }
        finally { await estado(); pintar(); }
      }
      else if (a === "ubicar") {
        if (!(await aceptado(emu))) return;
        const c = await dialogo({ directory: true, title: "Carpeta del emulador" });
        if (!c) return;
        await invoke("emulador_ubicar", { id: emu, carpetaUsuario: c }); aviso("Listo");
        await estado(); pintar();
      }
    } catch (err) { aviso(String(err), "#f55"); pintar(); }
  });

  // Se pone al día cada vez que se abre la página.
  const pag = document.getElementById("pag-emuladores");
  new MutationObserver(ms => { if (pag.classList.contains("visible") && !ms.every(m => m.oldValue?.includes("visible"))) abrir(); }).observe(pag, { attributes: true, attributeFilter: ["class"], attributeOldValue: true });
  addEventListener("DOMContentLoaded", () => { // espera a app.js (invoke, esc)
    window.__TAURI__?.event?.listen("emu", ({ payload }) => delJuego(payload));
    window.__TAURI__?.event?.listen("emu-sacar", ({ payload }) => alAvanzar?.(payload));
    abrir();
  });
})();
