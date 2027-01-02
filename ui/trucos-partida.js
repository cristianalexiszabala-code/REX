/* Menú de trucos · modo «Partida guardada»: cambia la partida con el juego abierto.
   El jugador guarda, sale al menú principal, cambia aquí y carga. Usa los mismos comandos
   que Guardados (cheats_*), con su copia de seguridad y su historial. Autor: CAZU. */
const rexPartida = (() => {
  const T = window.__TAURI__, invoke = (c, a) => T.core.invoke(c, a), $ = s => document.querySelector(s);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const PREFS = "@PlayerPrefs";
  const limpio = s => String(s ?? "").replace(/[\p{Extended_Pictographic}\uFE0F]\s?/gu, "");
  let carpeta = "", lista = [], archivo = "", fecha = 0, ficha = null, cambios = new Map(), ultimos = null;
  let aMano = false, ocupado = false, turno = 0, porLeer = false, propia = false;
  const RECIEN = "Lo que acaba de cambiar";

  const msg = (t, c) => { $("#pMsg").textContent = t; $("#pMsg").className = "msg " + (c || ""); };
  const hora = s => new Date(s * 1000).toLocaleString("es", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", second: "2-digit" });
  const editable = g => g.archivo !== PREFS && !/\(no editable\)/.test(g.titulo);
  const campos = () => (ficha ? ficha.secciones.flatMap(s => s.campos) : []);
  const original = clave => campos().find(c => c.clave === clave)?.valor;
  const enPartida = () => !$("#modoPartida").hidden;

  function vaciar() { lista = []; archivo = ""; fecha = 0; ficha = null; cambios.clear(); aMano = false; $("#pPartidas").innerHTML = ""; $("#pEditor").hidden = $("#pAviso").hidden = true; }

  /** Lee la lista de partidas y abre la más nueva (o la que el jugador eligió). */
  async function cargar(avisarNueva) {
    const t = ++turno; porLeer = false;
    try {
      if (!carpeta) { const c = await invoke("mem_carpeta"); if (t !== turno) return; carpeta = c; }
      const l = await invoke("cheats_listar", { carpeta });
      if (t !== turno) return;
      lista = l.guardados;
    } catch (e) { if (t === turno) { vaciar(); msg(String(e), "mal"); } return; }
    if (!lista.length) { vaciar(); msg("Aún no hay partidas. Guarda una vez dentro del juego y REX la verá sola."); return; }
    const elegida = (aMano && lista.find(g => g.archivo === archivo)) || lista.find(editable) || lista[0];
    const nueva = elegida.archivo !== archivo || elegida.fecha !== fecha;
    // Con cambios a medias no se cambia de partida sin preguntar: se avisa.
    if (avisarNueva && nueva && cambios.size && elegida.archivo !== archivo) { msg("Hay una partida más nueva. Guarda o descarta tus cambios para verla."); return; }
    $("#pPartidas").innerHTML = lista.map(g => `<option value="${esc(g.archivo)}">${esc(limpio(g.titulo))}${g.archivo === PREFS ? "" : " · " + esc(hora(g.fecha))}</option>`).join("");
    $("#pPartidas").value = elegida.archivo;
    $("#pDeshacer").disabled = !elegida.copias;
    if (nueva || !ficha) await abrir(elegida, avisarNueva && fecha > 0);
  }

  async function abrir(g, nueva) {
    const t = ++turno, misma = g.archivo === archivo;
    try {
      const f = await invoke("cheats_ficha", { carpeta, archivo: g.archivo });
      if (t !== turno) return;
      let seccion = misma ? +$("#pSeccion").value : 0;
      // «Lo que acaba de cambiar»: guardas, gastas dinero, guardas otra vez… y ahí está el dato sin nombre.
      if (misma) {
        const habia = ficha?.secciones[0]?.titulo === RECIEN;
        if (habia) seccion = Math.max(0, seccion - 1);
        const antes = new Map((propia ? [] : campos()).map(c => [c.clave, c.valor]));
        const vistos = new Set();
        const otros = f.secciones.flatMap(s => s.campos).filter(c => !vistos.has(c.clave) && vistos.add(c.clave) && antes.has(c.clave) && antes.get(c.clave) !== c.valor).slice(0, 60);
        if (nueva && otros.length) {
          f.secciones.unshift({ titulo: RECIEN, explica: "Lo que es distinto a la partida de antes (antes → ahora).", campos: otros.map(c => ({ ...c, nombre: `${c.nombre} (${antes.get(c.clave)} → ${c.valor})` })) });
          seccion = 0;
        } else if (habia && !nueva) f.secciones.unshift(ficha.secciones[0]), seccion++;
      }
      archivo = g.archivo; fecha = g.fecha; ficha = f;
      if (!misma) cambios.clear();
      cambios.forEach((v, k) => { const o = original(k); if (o === undefined || o === v) cambios.delete(k); });
      $("#pSeccion").innerHTML = f.secciones.map((s, i) => `<option value="${i}">${esc(limpio(s.titulo))} (${s.campos.length})</option>`).join("");
      $("#pSeccion").value = f.secciones[seccion] ? seccion : 0;
      $("#pEditor").hidden = false;
      $("#pAviso").hidden = g.archivo !== PREFS;
      $("#pAviso").textContent = "Ojo: estos datos están en el registro de Windows y el juego suele leerlos solo al arrancar. Para ellos cierra el juego, cámbialos en REX › Guardados y vuelve a abrirlo.";
      const pisados = !!ultimos && ultimos.archivo === archivo && [...ultimos.cambios].some(([k, v]) => original(k) !== undefined && original(k) !== v);
      $("#pRepetir").hidden = !pisados;
      if (nueva && pisados) msg("El juego volvió a guardar y pisó tus cambios. Sal al menú principal y pulsa «Repetir».", "mal");
      else msg(nueva ? "REX vio la partida que acabas de guardar. Sal al menú principal y cambia lo que quieras." : `Partida de ${hora(g.fecha)}.`, nueva ? "ok" : "");
      pintar();
    } catch (e) {
      if (t !== turno) return;
      // Se recuerda cuál es para no volver a intentarlo cada vez que se mira la lista.
      archivo = g.archivo; fecha = g.fecha; ficha = { secciones: [] }; cambios.clear(); $("#pEditor").hidden = true; msg(String(e), "mal");
    }
  }

  /** Un número alto que el juego aguante, según qué es el dato. */
  function mucho(c) {
    const n = /💰|⭐/u.test(c.nombre) || c.clave === "oro" ? 999999 : /❤|⚡/u.test(c.nombre) || /^(hp|mp):/.test(c.clave) ? 9999 : 99;
    return Math.max(c.valor, Math.min(c.max, n));
  }

  function pintar() {
    const s = ficha?.secciones[+$("#pSeccion").value]; if (!s) { $("#pLista").innerHTML = ""; return botones(); }
    const q = $("#pBusca").value.trim().toLowerCase();
    $("#pExplica").textContent = limpio(s.explica);
    // Un número busca, en todas las secciones, los datos que valen eso.
    const num = q !== "" && isFinite(q.replace(",", ".")) ? +q.replace(",", ".") : null;
    const vistos = new Set();
    const l = num === null ? s.campos.filter(c => !q || c.nombre.toLowerCase().includes(q))
      : ficha.secciones.filter(x => x.titulo !== RECIEN).flatMap(x => x.campos).filter(c => c.valor === num && !vistos.has(c.clave) && vistos.add(c.clave));
    $("#pLista").innerHTML = l.slice(0, 200).map(c => {
      const v = cambios.has(c.clave) ? cambios.get(c.clave) : c.valor, dif = v !== c.valor;
      const nombre = `<span title="${esc(limpio(c.nombre))}">${esc(limpio(c.nombre))}${dif ? ` <small class="ayuda">antes ${esc(c.valor)}</small>` : ""}</span>`;
      return `<div class="res${dif ? " cambiada" : ""}" data-k="${esc(c.clave)}">${/^(hab|int):/.test(c.clave)
        ? `${nombre}<input type="checkbox"${v ? " checked" : ""}>`
        : `${nombre}<input type="number" step="${c.entero ? 1 : "any"}" value="${esc(v)}"><button class="b" data-a="mucho" title="Pone un número alto">Mucho</button>`}</div>`;
    }).join("") + (l.length > 200 ? `<div class="ayuda">Hay ${l.length}. Escribe un nombre para ver los demás.</div>` : "") || '<div class="ayuda">Nada con ese nombre ni con ese número.</div>';
    const de = new Map(l.map(c => [c.clave, c]));
    $("#pLista").querySelectorAll(".res").forEach(r => {
      const c = de.get(r.dataset.k), i = r.querySelector("input");
      const poner = v => { if (!isFinite(v)) v = c.valor; v = Math.max(c.min, Math.min(c.max, c.entero ? Math.round(v) : v)); if (v === c.valor) cambios.delete(c.clave); else cambios.set(c.clave, v); pintar(); };
      i.onchange = () => poner(i.type === "checkbox" ? +i.checked : i.value === "" ? NaN : +i.value);
      const m = r.querySelector("[data-a=mucho]"); if (m) m.onclick = () => poner(mucho(c));
    });
    botones();
  }
  function botones() {
    const n = cambios.size;
    $("#pGuardar").disabled = ocupado || !n || archivo === PREFS; $("#pDescartar").disabled = !n;
    $("#pGuardar").textContent = n ? `Guardar cambios (${n})` : "Guardar cambios";
  }

  /** Hace una cosa a la vez: ni doble clic ni una lectura en medio de una escritura. */
  async function solo(hacer) {
    if (ocupado) return;
    ocupado = true; botones();
    try { await hacer(); } catch (e) { msg(String(e), "mal"); }
    ocupado = false; botones();
  }
  const guardar = () => solo(async () => {
    if (!cambios.size) return;
    const mios = new Map(cambios);
    let r;
    try {
      r = await invoke("cheats_ficha_guardar", { carpeta, archivo, cambios: Object.fromEntries(mios), vistos: Object.fromEntries([...mios.keys()].map(k => [k, original(k)])) });
    } catch (e) {
      if (/volvió a guardar/.test(e)) { fecha = 0; await cargar(); }
      throw e;
    }
    ultimos = { archivo, cambios: mios }; cambios.clear(); fecha = 0;
    propia = true; await cargar(); propia = false; // lo que cambió REX no es «lo que acaba de cambiar»
    msg(`${r.cambios.length} cambio(s) en tu partida. Ahora cárgala en el juego. Si el juego guarda antes de cargarla, se pierden y puedes repetirlos.`, "ok");
  });
  const deshacer = () => solo(async () => {
    const t = await invoke("cheats_deshacer", { carpeta, archivo });
    ultimos = null; cambios.clear(); fecha = 0; propia = true; await cargar(); propia = false; msg(t + " Vuelve a cargarla en el juego.", "ok");
  });

  $("#pGuardar").onclick = guardar;
  $("#pDeshacer").onclick = deshacer;
  $("#pDescartar").onclick = () => { cambios.clear(); pintar(); };
  $("#pRepetir").onclick = () => { ultimos?.cambios.forEach((v, k) => { const o = original(k); if (o !== undefined && o !== v) cambios.set(k, v); }); $("#pRepetir").hidden = true; pintar(); msg("Puse otra vez tus cambios. Revísalos y pulsa «Guardar cambios»."); };
  $("#pRefrescar").onclick = () => solo(() => cargar());
  $("#pSeccion").onchange = () => { $("#pBusca").value = ""; pintar(); };
  $("#pBusca").oninput = pintar;
  $("#pPartidas").onchange = () => { const g = lista.find(x => x.archivo === $("#pPartidas").value); if (g) { aMano = true; cambios.clear(); $("#pDeshacer").disabled = !g.copias; abrir(g); } };

  function modo(partida) {
    $("#modoPartida").hidden = !partida; $("#modoVivo").hidden = partida;
    $("#modoBtnPartida").classList.toggle("activo", partida); $("#modoBtnVivo").classList.toggle("activo", !partida);
    if (partida) solo(() => cargar());
  }
  $("#modoBtnVivo").onclick = () => modo(false);
  $("#modoBtnPartida").onclick = () => modo(true);
  // Mira cada pocos segundos si el jugador acaba de guardar.
  setInterval(() => { if ((porLeer || (enPartida() && carpeta)) && !document.hidden) solo(() => cargar(true)); }, 4000);

  const ICONO = { Dinero: "💰", Vida: "❤", "Energía": "⚡", Experiencia: "⭐" };
  return {
    /** REX pidió abrir las partidas de este juego. Devuelve si hay alguna que se pueda cambiar. */
    async abrirDe(c, ver) {
      while (ocupado) await new Promise(r => setTimeout(r, 100));
      turno++; ultimos = null; vaciar(); msg("Buscando tus partidas…"); carpeta = c;
      if (ver) modo(true); else solo(() => cargar());
      while (ocupado) await new Promise(r => setTimeout(r, 100));
      return lista.some(editable);
    },
    modo,
    aMedias: () => cambios.size > 0,
    /** Otro juego conectado: se olvida el anterior y se lee su partida en silencio. */
    conectado() { turno++; carpeta = ""; ultimos = null; vaciar(); msg(""); porLeer = ocupado; solo(() => cargar()); },
    /** El dato de la última partida que el asistente en vivo puede proponer: { nombre, valor }. */
    valorDe(que) {
      const c = ICONO[que] && archivo !== PREFS && campos().find(c => c.nombre.startsWith(ICONO[que]) && !c.nombre.includes("(máximo)"));
      return c ? { nombre: limpio(c.nombre.split(" · ").slice(1).join(" · ") || c.nombre), valor: c.valor } : null;
    },
  };
})();
