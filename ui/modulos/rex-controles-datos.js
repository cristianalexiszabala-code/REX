// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Controles a gusto: nombres de teclas, botones de cada consola y las plantillas. Sin pantalla (rex-controles.js).
// Los nombres de tecla son KeyboardEvent.code; deben coincidir con rex-consola/src/controles.rs.
(function (root) {
  "use strict";
  const PS = ["ps1", "ps2", "psp"];
  const CLASICAS = { nes: "NES", snes: "SNES", gb: "GB/GBC", gba: "GBA", md: "Mega Drive", nds: "DS" };
  const NOMBRES = { ps1: "PS1", ps2: "PS2", psp: "PSP", ...CLASICAS };

  const CRUZ = ["arriba", "abajo", "izquierda", "derecha"];
  const LI = ["li_arriba", "li_abajo", "li_izquierda", "li_derecha"];
  const LD = ["ld_arriba", "ld_abajo", "ld_izquierda", "ld_derecha"];
  const BOTONES = {
    ps1: ["equis", "circulo", "cuadrado", "triangulo", "l1", "r1", "l2", "r2", "l3", "r3", "start", "select"],
    psp: ["equis", "circulo", "cuadrado", "triangulo", "l1", "r1", "start", "select"],
    nes: ["equis", "circulo", "start", "select"],
    snes: ["equis", "circulo", "cuadrado", "triangulo", "l1", "r1", "start", "select"],
    gb: ["equis", "circulo", "start", "select"],
    gba: ["equis", "circulo", "l1", "r1", "start", "select"],
    md: ["cuadrado", "equis", "circulo", "l1", "triangulo", "r1", "start", "select"],
    nds: ["equis", "circulo", "cuadrado", "triangulo", "l1", "r1", "start", "select"],
  };
  BOTONES.ps2 = BOTONES.ps1;
  const palancas = c => (c === "ps1" || c === "ps2" ? [...LI, ...LD] : c === "psp" ? LI : []);
  const acciones = c => [...CRUZ, ...palancas(c), ...BOTONES[c], "rapido"];

  // Lo que se enseña en cada botón. En las clásicas, «equis» es la B de la consola (ids libretro).
  const PSIM = { equis: "✕", circulo: "○", cuadrado: "□", triangulo: "△", l1: "L1", r1: "R1", l2: "L2", r2: "R2", l3: "L3", r3: "R3", start: "Start", select: "Select" };
  const LETRAS = { equis: "B", circulo: "A", cuadrado: "Y", triangulo: "X", l1: "L", r1: "R", start: "Start", select: "Select" };
  const MD = { ...LETRAS, cuadrado: "A", equis: "B", circulo: "C", l1: "X", triangulo: "Y", r1: "Z", select: "Mode" };
  const FLECHA = { arriba: "↑", abajo: "↓", izquierda: "←", derecha: "→" };
  const simbolo = (c, a) => FLECHA[a.replace(/^l[id]_/, "")] || (a === "rapido" ? "⏩" : (PS.includes(c) ? PSIM : c === "md" ? MD : LETRAS)[a]);
  const nombreAccion = (c, a) => {
    if (a === "rapido") return "Cámara rápida";
    const lado = a.match(/^(l[id])_(.+)/);
    if (lado) return `${lado[1] === "li" ? "Palanca izquierda" : "Palanca derecha"} ${FLECHA[lado[2]]}`;
    return CRUZ.includes(a) ? `Cruz ${FLECHA[a]}` : simbolo(c, a);
  };

  /* ---------- teclas, ratón y mando ---------- */
  const TECLAS = {
    ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→", Space: "Espacio", Enter: "Enter", Tab: "Tab", Backspace: "Borrar", Delete: "Supr",
    Home: "Inicio", End: "Fin", PageUp: "Re Pág", PageDown: "Av Pág", CapsLock: "Bloq Mayús", ShiftLeft: "Shift izq", ShiftRight: "Shift der",
    ControlLeft: "Ctrl izq", ControlRight: "Ctrl der", AltLeft: "Alt", AltRight: "Alt Gr", Comma: ",", Period: ".", Slash: "/", Semicolon: ";", Quote: "'",
    Backquote: "`", Backslash: "\\", BracketLeft: "[", BracketRight: "]", Minus: "-", Equal: "=", NumpadAdd: "Num +", NumpadSubtract: "Num -",
    NumpadMultiply: "Num *", NumpadDivide: "Num /", NumpadDecimal: "Num .", NumpadEnter: "Num Enter",
    Raton0: "Clic izq", Raton1: "Clic rueda", Raton2: "Clic der", RuedaArriba: "Rueda ↑", RuedaAbajo: "Rueda ↓",
  };
  const PAD = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "Select", "Start", "L3", "R3", "↑", "↓", "←", "→", "Guía"];
  function nombre(e) {
    if (TECLAS[e]) return TECLAS[e];
    let m = /^Key([A-Z])$|^Digit(\d)$/.exec(e); if (m) return m[1] || m[2];
    m = /^Numpad(\d)$/.exec(e); if (m) return "Num " + m[1];
    m = /^Pad(\d+)$/.exec(e); if (m) return "🎮 " + (PAD[m[1]] ?? m[1]);
    return e === "Escape" ? "Esc" : e;
  }
  const conocida = e => e in TECLAS || /^(Key[A-Z]|Digit\d|Numpad\d)$/.test(e);
  /** Las que son de REX jugando en consola. */
  const RESERVADAS = ["Escape", "F1", "Insert", "F5", "F6", "F9", "F11"];

  /* ---------- plantillas de consola ---------- */
  const VER = ["KeyW", "KeyA", "KeyS", "KeyD"];
  const WASD = ["KeyW", "KeyS", "KeyA", "KeyD"], FLECHAS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"], NUM = ["Numpad8", "Numpad2", "Numpad4", "Numpad6"];
  const poner = (t, acc, teclas) => acc.forEach((a, i) => { (t[a] ||= []).push(teclas[i]); });
  /** Movimiento con WASD: PS1 = cruz y palanca izquierda; PSP y PS2 = palanca y las flechas para la cruz; clásicas = cruz. */
  function movimiento(c) {
    const t = {};
    if (c === "psp" || c === "ps2") { poner(t, LI, WASD); poner(t, CRUZ, FLECHAS); }
    else { poner(t, CRUZ, WASD); if (c === "ps1") poner(t, LI, WASD); }
    if (palancas(c).includes("ld_arriba")) poner(t, LD, NUM);
    return t;
  }
  // Para lo que la plantilla no nombra: ningún botón de la consola se queda sin tecla.
  const RESERVA = { start: ["Enter"], select: ["Backspace"], rapido: ["Tab", "Space"], l2: ["Digit1"], r2: ["Digit2"], l3: ["KeyV", "ShiftLeft"], r3: ["KeyB"], l1: ["KeyQ"], r1: ["KeyE"] };
  const SOBRAS = ["KeyG", "KeyH", "KeyT", "KeyY", "KeyM", "KeyN", "KeyC", "KeyX", "KeyZ", "Digit3", "Digit4", "Digit5", "Digit6"];
  function completar(c, t) {
    const usadas = new Set(Object.values(t).flat()), van = {};
    for (const a of acciones(c)) {
      if (!t[a]?.length) { const k = [...(RESERVA[a] || []), ...SOBRAS].find(k => !usadas.has(k)); t[a] = [k]; usadas.add(k); }
      van[a] = [...t[a]];
    }
    return van;
  }
  /** `extra`: entrada → acción. Si la consola no tiene ese botón, el clic pasa a B (izq) o A (der). */
  function armar(c, extra) {
    const t = movimiento(c), hay = new Set(acciones(c));
    for (const [e, a] of extra) {
      const va = hay.has(a) ? a : e === "Raton0" ? "equis" : e === "Raton2" ? "circulo" : null;
      if (va && !(t[va] || []).includes(e) && (t[va] || []).length < 2) (t[va] ||= []).push(e);
    }
    return completar(c, t);
  }
  const COMUNES = [["Enter", "start"], ["Backspace", "select"], ["Tab", "rapido"]];
  const ESTILOS = {
    accion: { con: "raton", nombre: "Acción", frase: "WASD para moverte y los clics para atacar.", ver: [...VER, "Raton0", "Raton2", "Space"],
      extra: [["Raton0", "cuadrado"], ["Raton2", "triangulo"], ["Space", "equis"], ["KeyE", "circulo"], ["KeyQ", "l1"], ["ShiftLeft", "r1"], ["KeyR", "r2"], ["KeyF", "l2"], ["Raton1", "r3"], ...COMUNES],
      mueve: c => (c === "ps1" || c === "ps2" ? "der" : "") },
    disparos: { con: "raton", nombre: "Disparos", frase: "Apuntas con el ratón y disparas con el clic.", ver: [...VER, "Raton0", "Raton2", "RuedaArriba"],
      extra: [["Raton0", "r1"], ["Raton2", "l1"], ["Space", "equis"], ["KeyR", "cuadrado"], ["KeyE", "triangulo"], ["ControlLeft", "circulo"], ["ShiftLeft", "l3"], ["RuedaArriba", "l2"], ["RuedaAbajo", "r2"], ...COMUNES],
      mueve: c => (c === "ps1" || c === "ps2" ? "der" : c === "psp" ? "cruz" : "") },
    futbol: { con: "teclado", nombre: "Fútbol", frase: "Corres con WASD y pasas y pateas con J K L I.", ver: [...VER, "KeyJ", "KeyK", "KeyL", "KeyI"],
      extra: [["KeyK", "equis"], ["KeyL", "circulo"], ["KeyJ", "cuadrado"], ["KeyI", "triangulo"], ["ShiftLeft", "r1"], ["KeyQ", "l1"], ["KeyE", "r2"], ["KeyO", "l2"], ...COMUNES] },
    peleas: { con: "teclado", nombre: "Peleas", frase: "Golpes en U I J K, defensa y agarres al lado.", ver: [...VER, "KeyU", "KeyI", "KeyJ", "KeyK"],
      extra: [["KeyU", "cuadrado"], ["KeyI", "triangulo"], ["KeyJ", "equis"], ["KeyK", "circulo"], ["KeyO", "r1"], ["KeyL", "r2"], ["KeyY", "l1"], ["KeyH", "l2"], ...COMUNES] },
    clasica: { con: "teclado", nombre: "Clásica de REX", frase: "La de siempre: flechas y Z X A S.", ver: [...FLECHAS, "KeyZ", "KeyX", "KeyA", "KeyS"] },
    mando: { con: "mando", nombre: "Mando normal", frase: "Cada botón donde lo esperas.", ver: ["Pad0", "Pad1", "Pad2", "Pad3"] },
    mando_ab: { con: "mando", nombre: "Mando con A y B cambiados", frase: "Para quien viene de Nintendo.", ver: ["Pad1", "Pad0"] },
  };
  /** La tabla de siempre de rex-consola. */
  function deSiempre(c) {
    const t = {};
    poner(t, CRUZ, FLECHAS);
    poner(t, ["equis", "cuadrado", "select", "start", "circulo", "triangulo", "l1", "r1", "rapido"], ["KeyZ", "KeyA", "ShiftRight", "Enter", "KeyX", "KeyS", "KeyQ", "KeyW", "Space"]);
    if (PS.includes(c)) { poner(t, ["l2", "r2"], ["Digit1", "Digit2"]); poner(t, LI, ["KeyI", "KeyK", "KeyJ", "KeyL"]); poner(t, LD, NUM); }
    if (c === "ps2") poner(t, LI, FLECHAS); // muchos juegos de PS2 solo se mueven con la palanca
    const hay = new Set(acciones(c));
    return Object.fromEntries(Object.entries(t).filter(([a]) => hay.has(a)));
  }
  function mandoNormal(c, ab) {
    const pads = { equis: 0, circulo: 1, cuadrado: 2, triangulo: 3, l1: 4, r1: 5, l2: 6, r2: 7, select: 8, start: 9, l3: 10, r3: 11, arriba: 12, abajo: 13, izquierda: 14, derecha: 15 };
    if (ab) [pads.equis, pads.circulo] = [1, 0];
    // Mega Drive: sus seis botones repartidos como en la consola (el mando los da en el orden de siempre).
    return Object.fromEntries(acciones(c).filter(a => a in pads).map(a => [a, ["Pad" + pads[a]]]));
  }
  const RATON = { mueve: "", fuerza: 5, invertir: false };
  /** El perfil completo de una plantilla para esa consola. */
  function plantilla(c, id, antes) {
    const e = ESTILOS[id];
    const p = { con: e.con, plantilla: id, teclas: antes?.teclas || deSiempre(c), raton: { ...RATON, ...antes?.raton }, mando: antes?.mando || mandoNormal(c) };
    if (e.con === "mando") p.mando = mandoNormal(c, id === "mando_ab");
    else {
      p.teclas = id === "clasica" ? completar(c, deSiempre(c)) : armar(c, e.extra);
      p.raton.mueve = e.mueve?.(c) ?? "";
    }
    return p;
  }
  const estilosDe = (c, con) => Object.keys(ESTILOS).filter(id => ESTILOS[id].con === con && !(c === "nds" && con === "raton"));
  /** El perfil guardado, con lo que falte puesto como siempre. */
  function completo(c, v) {
    const o = x => x && typeof x === "object" && !Array.isArray(x);
    const lista = m => Object.fromEntries(acciones(c).filter(a => Array.isArray(m[a])).map(a => [a, m[a].filter(x => typeof x === "string").slice(0, 2)]));
    const con = ["teclado", "raton", "mando"].includes(v?.con) && !(c === "nds" && v.con === "raton") ? v.con : "teclado";
    return {
      con, plantilla: typeof v?.plantilla === "string" ? v.plantilla : "clasica",
      teclas: o(v?.teclas) ? lista(v.teclas) : deSiempre(c), raton: { ...RATON, ...(o(v?.raton) ? v.raton : {}) }, mando: o(v?.mando) ? lista(v.mando) : mandoNormal(c),
    };
  }

  /* ---------- juegos de PC: lo que aprietas → lo que recibe el juego ---------- */
  const flechas = { KeyW: "ArrowUp", KeyS: "ArrowDown", KeyA: "ArrowLeft", KeyD: "ArrowRight" };
  const PC = {
    rpg_wasd: { nombre: "RPG: WASD y clics", frase: "Caminas con WASD; clic para aceptar y clic derecho para salir.", motores: /rpg ?maker|wolf/i,
      reglas: { ...flechas, Raton0: "Enter", Raton2: "Escape", KeyE: "Enter", KeyQ: "PageUp", KeyR: "PageDown" } },
    rpg_mano: { nombre: "RPG: solo mano izquierda", frase: "Todo con una mano: WASD, Espacio, Q y E.", motores: /rpg ?maker|wolf/i,
      reglas: { ...flechas, Space: "Enter", KeyQ: "Escape", KeyE: "PageDown" } },
    rpg_raton: { nombre: "RPG: solo ratón", frase: "La rueda sube y baja; los clics aceptan y salen.", motores: /rpg ?maker|wolf/i,
      reglas: { RuedaArriba: "ArrowUp", RuedaAbajo: "ArrowDown", Raton0: "Enter", Raton2: "Escape" } },
    novelas: { nombre: "Novelas", frase: "Espacio avanza, la rueda pulsada salta y Q retrocede. Los clics quedan igual.", motores: /ren.?py|tyrano|kirikiri/i,
      reglas: { Space: "Enter", Raton1: "ControlLeft", KeyQ: "PageUp" } },
    propia: { nombre: "A mi manera", frase: "Empiezas en blanco y pones las tuyas.", reglas: {} },
  };
  const conocidaPc = e => e !== "F9" && (conocida(e) || e === "Escape" || /^F([1-9]|1[0-2])$/.test(e));

  root.RexControlesDatos = { PS, CLASICAS, NOMBRES, CRUZ, LI, LD, BOTONES, acciones, palancas, simbolo, nombreAccion, nombre, conocida, conocidaPc, RESERVADAS, ESTILOS, estilosDe, plantilla, completo, deSiempre, mandoNormal, PC };
  if (typeof module !== "undefined") module.exports = root.RexControlesDatos;
})(typeof window !== "undefined" ? window : globalThis);
