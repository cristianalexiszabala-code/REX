// Lo que comparten la ficha del juego y el panel (misma página de origen: el localStorage es de los dos).
"use strict";
window.EmuComun = (() => {
  const CALIDADES = [["ahorro", "Ahorro", "Lo más fluido"], ["equilibrado", "Equilibrado", "Bien y bonito"], ["bonito", "Bonito", "Más nítido"]];
  const clave = id => "rex.emu.j." + id;
  /** `{calidad, aj, aparte, visto}`: lo elegido para ese juego. `aj` = solo lo cambiado uno por uno. */
  function leer(id) {
    let p = null;
    try { p = JSON.parse(localStorage.getItem(clave(id))); } catch {}
    return { calidad: "equilibrado", aj: {}, ...p };
  }
  const guardar = (id, p) => { try { localStorage.setItem(clave(id), JSON.stringify(p)); } catch {} };
  /** Todos los valores: los de la calidad, con lo cambiado encima. */
  // `hd`: ese juego tiene paquete de texturas HD; queda encendido en cualquier calidad, salvo que se apague a mano.
  const valores = (opciones, p) => Object.fromEntries((opciones || []).map(o => [o.id, p.aj[o.id] ?? (p.hd && o.id === "texture_replacement" ? "enabled" : o[p.calidad] ?? o.equilibrado)]));
  /** Huella de unos ajustes, sin importar el orden en que vengan. */
  const huella = (calidad, aj) => JSON.stringify([calidad, Object.entries(aj || {}).sort()]);
  /** Lo que se cambió jugando manda, una sola vez por cambio: lo que se elija después en la ficha se respeta. */
  function adoptar(id, recuerdo) {
    const p = leer(id);
    if (!recuerdo?.calidad) return p;
    const visto = huella(recuerdo.calidad, recuerdo.ajustes);
    if (p.visto === visto) return p;
    const n = { ...p, calidad: recuerdo.calidad, aj: { ...recuerdo.ajustes }, visto };
    guardar(id, n);
    return n;
  }
  return { CALIDADES, leer, guardar, valores, huella, adoptar };
})();
