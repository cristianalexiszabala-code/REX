const T = window.__TAURI__;
const invoke = (c, a) => T.core.invoke(c, a);
const $ = s => document.querySelector(s);
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
let juego = "", guardados = [];
// Los nombres llegan con un icono delante (sirve para agrupar): en pantalla no se pinta.
const limpio = s => String(s ?? "").replace(/[\p{Extended_Pictographic}\uFE0F]\s?/gu, "");
// La tecla elegida en Ajustes › Atajos (la deja rex-escritorio.js).
const teclaMenu = () => localStorage.getItem("rex.teclaMenu") || "Insert";
const pintarTecla = () => { $(".tecla").textContent = teclaMenu(); $("#ocultar").title = `Ocultar (vuelve con ${teclaMenu()})`; };
pintarTecla(); addEventListener("storage", pintarTecla);

function msg(t, tipo) { const m = $("#msg"); m.textContent = t; m.className = "msg " + (tipo || ""); }

async function procesos() {
  const l = await invoke("mem_procesos");
  $("#procesos").innerHTML = l.map(p => `<option value="${+p.pid}" data-n="${esc(p.nombre)}">${esc(p.nombre)} · ${+p.ram_mb} MB</option>`).join("");
}

async function estado() {
  const e = await invoke("mem_estado");
  $("#juego").textContent = e.conectado ? e.nombre : "sin juego";
  $("#secJuego").classList.toggle("conectado", !!e.conectado);
  if (e.conectado && juego !== e.nombre) {
    juego = e.nombre; await cargarGuardados(); gMotor(); rexPartida.conectado();
    // Recién conectado no hay nada fijo todavía, aunque la otra vez lo estuviera.
    if (!e.congelados) { guardados.forEach(t => { if (t.congelar) t.suelto = true; }); pintarGuardados(); }
  }
}

function pintar(r) {
  msg(r.total === 0 ? "No quedó nada. Haz una búsqueda nueva." : r.recortado ? `Hay demasiados resultados (paré en ${r.total.toLocaleString("es")}): cambia el número en el juego y usa «Siguiente».` : `${r.total.toLocaleString("es")} resultados${r.total > 60 ? " (muestro 60)" : ""}`, r.total ? "ok" : "mal");
  const tipo = $("#tipo").value;
  $("#resultados").innerHTML = r.total > 400 ? '<div class="ayuda">Todavía hay muchos: cambia el número en el juego y vuelve a filtrar.</div>' :
    r.muestra.map(([d, v]) => `<div class="res" data-d="${esc(d)}"><span><code>${esc(d)}</code> = <b>${esc(v)}</b></span><input type="number" value="${esc(v)}"><button class="b" data-a="poner">Poner</button><button class="b" data-a="congelar" title="Lo mantiene fijo">Fijar</button></div>`).join("");
  $("#resultados").querySelectorAll(".res").forEach(f => f.querySelectorAll("button").forEach(b => b.onclick = async () => {
    const v = +f.querySelector("input").value;
    try {
      const t = await invoke("mem_poner", { dir: f.dataset.d, valorNuevo: v, tipoValor: tipo, congelar: b.dataset.a === "congelar" });
      msg(t, /devolvió/.test(t) ? "mal" : "ok");
      const nombre = $("#nombreTruco").value.trim(); $("#nombreTruco").value = "";
      if (nombre) { guardados.push({ nombre, tipo, valor: v, congelar: b.dataset.a === "congelar" }); await invoke("mem_trucos_guardar", { juego, trucos: guardados }); pintarGuardados(); }
    } catch (e) { msg(String(e), "mal"); }
  }));
}

async function cargarGuardados() { guardados = await invoke("mem_trucos", { juego }); pintarGuardados(); }
function pintarGuardados() {
  $("#guardados").innerHTML = guardados.length ? guardados.map((t, i) => `<div class="res"><span>${esc(t.nombre)}</span><span>${esc(t.valor)}${t.congelar ? (t.suelto ? " · búscalo otra vez" : " · fijo") : ""}</span><button class="b" data-i="${i}" data-a="usar" title="Pone el número para buscarlo otra vez">Buscar</button><button class="b" data-i="${i}" data-a="borrar">Borrar</button></div>`).join("")
    : '<div class="ayuda">Aún no hay. Cuando pongas un valor, REX te ofrece guardarlo con un nombre.</div>';
  $("#guardados").querySelectorAll("button").forEach(b => b.onclick = async () => {
    const t = guardados[+b.dataset.i];
    if (b.dataset.a === "borrar") { guardados.splice(+b.dataset.i, 1); await invoke("mem_trucos_guardar", { juego, trucos: guardados }); pintarGuardados(); }
    else if (t.tipo === "auto") { const c = $(`#gQue [data-q="${CSS.escape(t.nombre)}"]`) || $('#gQue [data-q="Otro"]'); c.click(); gPendiente = t.valor; gMsg(`Escribe cuánto ves ahora de «${t.nombre}»; al encontrarlo, ponle ${t.valor}.`); }
    else { $("#tipo").value = t.tipo; $("#valor").focus(); msg(`Busca el valor actual de «${t.nombre}» y luego ponle ${t.valor}.`); }
  });
}

$("#refrescar").onclick = procesos;
$("#conectar").onclick = async () => {
  const o = $("#procesos").selectedOptions[0]; if (!o) return;
  // El aviso va junto al botón: el de «Modo avanzado» suele estar cerrado y no se veía.
  const cm = (t, c) => { $("#cMsg").textContent = t; $("#cMsg").className = "msg " + c; };
  try { cm(await invoke("mem_abrir", { pid: +o.value, nombre: o.dataset.n }) + `. Pulsa ${teclaMenu()} en el juego para mostrar u ocultar este menú.`, "ok"); juego = uAuto = ""; uValores = []; uGrupos(); uPintar(); await estado(); } catch (e) { cm(String(e), "mal"); }
};
$("#buscar").onclick = async () => {
  const v = $("#valor").value; if (v === "") return msg("Escribe el número que ves en el juego", "mal");
  $("#buscar").disabled = true; msg("Buscando… (unos segundos)");
  try { pintar(await invoke("mem_buscar", { valorBuscado: +v, tipoValor: $("#tipo").value })); } catch (e) { msg(String(e), "mal"); }
  $("#buscar").disabled = false; $("#barra").style.width = "0";
};
$("#buscarDesc").onclick = async () => {
  $("#buscarDesc").disabled = true; msg("Guardando cómo está la memoria ahora… (unos segundos)");
  try {
    const r = await invoke("mem_buscar", { valorBuscado: null, tipoValor: $("#tipo").value });
    $("#resultados").innerHTML = "";
    msg(`Listo: REX recuerda ${r.total.toLocaleString("es")} valores. Ahora haz que suba o baje en el juego y pulsa «Subió» o «Bajó».`, "ok");
  } catch (e) { msg(String(e), "mal"); }
  $("#buscarDesc").disabled = false; $("#barra").style.width = "0";
};
document.querySelectorAll("[data-f]").forEach(b => b.onclick = async () => {
  const f = b.dataset.f, v = $("#valor").value;
  if (f === "exacto" && v === "") return msg("Escribe el valor nuevo arriba", "mal");
  try { pintar(await invoke("mem_siguiente", { filtro: f, valorBuscado: f === "exacto" ? +v : null })); } catch (e) { msg(String(e), "mal"); }
});
$("#ocultar").onclick = () => invoke("menu_flotante", { mostrar: false });
T.event.listen("mem-avance", e => { $("#barra").style.width = (e.payload.hechos / Math.max(1, e.payload.total) * 100) + "%"; });
T.event.listen("mem-cerrado", () => {
  $("#cMsg").textContent = "El juego se cerró."; $("#cMsg").className = "msg mal";
  // Lo encontrado ya no vale: al abrirlo otra vez los datos están en otro sitio de la memoria.
  juego = uAuto = ""; uValores = []; uGrupos(); $("#uLista").innerHTML = $("#resultados").innerHTML = "";
  gPaso = 0; gRes = null; gBarra = false; gMostrar(); procesos(); estado();
});
T.event.listen("mem-soltado", e => {
  msg(`Dejé de congelar ${(e.payload || []).length} valor(es): el juego movió ese dato en memoria. Búscalo otra vez.`, "mal");
  // Los trucos fijados ya no están fijos: se marcan para buscarlos otra vez.
  guardados.forEach(t => { if (t.congelar) t.suelto = true; });
  pintarGuardados(); estado();
});
T.event.listen("mem-tecla", e => msg(e.payload, "mal"));
$("#valor").addEventListener("keydown", e => { if (e.key === "Enter") $("#buscar").click(); });
/* ---------- Unity: encontrar los datos solo ---------- */
let uValores = [], uAuto = "";
function uMsg(t, tipo) { const m = $("#uMsg"); m.textContent = t; m.className = "msg " + (tipo || ""); }
let uGrupo = "";
/** «Vida (máximo)» y «Vida» van en el mismo grupo: el del icono que traen delante. */
const uIcono = v => v.sencillo.split(" ")[0];
function uGrupos() {
  const g = new Map();
  uValores.forEach(v => { if (v.sencillo) { const i = uIcono(v); g.set(i, g.get(i) || v.sencillo.replace(" (máximo)", "")); } });
  if (!g.has(uGrupo)) uGrupo = g.keys().next().value || "";
  $("#uGrupos").innerHTML = [...g].map(([i, n]) => `<button class="b chip${i === uGrupo ? " activo" : ""}" data-g="${esc(i)}">${esc(limpio(n))}</button>`).join("");
  $("#uGrupos").querySelectorAll("button").forEach(b => b.onclick = () => { uGrupo = b.dataset.g; $("#uTodo").checked = false; uGrupos(); uPintar(); });
}
function uPintar() {
  const f = $("#uFiltro").value.trim().toLowerCase(), num = f !== "" && isFinite(f) ? +f : null, todos = $("#uTodo").checked;
  // Un número busca entre lo encontrado el dato que ahora vale eso; un texto, por nombre.
  const l = uValores.filter(v => (todos || (v.sencillo && (f && num === null || uIcono(v) === uGrupo)))
    && (!f || (num !== null ? Math.abs(v.valor - num) < 1 : `${v.sencillo} ${v.clase} ${v.etiqueta} ${v.campo}`.toLowerCase().includes(f)))).slice(0, 150);
  const tope = v => /^(❤|⚡|🗡|🛡)/.test(v.sencillo) ? 9999 : /^(📈|💪|🎒|⚔|💗)/.test(v.sencillo) ? 99 : /^👟/.test(v.sencillo) ? 15 : 999999;
  $("#uLista").innerHTML = l.map(v => `<div class="res" data-d="${esc(v.direccion)}" data-t="${esc(v.tipo)}" data-n="${esc(limpio(v.sencillo) || v.campo)}" data-o="${esc(v.valor)}" data-m="${tope(v)}">
    <span title="${esc(v.clase)} · ${esc(v.campo)} @ ${esc(v.objeto)}">${v.sencillo ? `<b>${esc(limpio(v.sencillo))}</b> <small>${esc(v.etiqueta || v.campo)}</small>` : `${v.etiqueta ? `<b>${esc(v.etiqueta)}</b> · ` : `<code>${esc(v.clase)}</code> · `}${esc(v.campo)}`}</span>
    <input type="number" step="any" value="${esc(v.valor)}"><button class="b" data-a="poner">Poner</button><button class="b" data-a="max" title="Pone un número alto">Mucho</button><button class="b" data-a="congelar" title="Lo mantiene fijo aunque el juego lo cambie">Fijar</button><button class="b" data-a="atras" title="Vuelve al número que tenía cuando REX lo encontró">Como estaba</button></div>`).join("")
    || `<div class="ayuda">${uValores.length ? "Nada con ese filtro. Prueba otro grupo, o cambia algo en el juego y pulsa «Buscar»." : ""}</div>`;
  $("#uLista").querySelectorAll(".res").forEach(r => r.querySelectorAll("button").forEach(b => b.onclick = async () => {
    const inp = r.querySelector("input"), a = b.dataset.a;
    if (a === "max") inp.value = Math.max(+r.dataset.m, +inp.value);
    if (a === "atras") inp.value = r.dataset.o;
    try { const t = await invoke("mem_poner", { dir: r.dataset.d, valorNuevo: +inp.value, tipoValor: r.dataset.t, congelar: a === "congelar" }); uMsg(r.dataset.n + ": " + t, /devolvió/.test(t) ? "mal" : "ok"); }
    catch (e) { uMsg(String(e), "mal"); }
  }));
}
$("#uBuscar").onclick = async () => {
  const nombres = $("#uNombres").value.split(/[,\s]+/).map(s => s.trim()).filter(Boolean);
  $("#uBuscar").disabled = true; uMsg("Buscando en el juego… (menos de un minuto)");
  try {
    const r = await invoke("unity_explorar", { nombres: nombres.length ? nombres : null, clase: null });
    uValores = r.valores; $("#uFiltro").value = ""; $("#uTodo").checked = nombres.length > 0; uGrupos();
    const n = r.valores.filter(v => v.sencillo).length;
    uMsg(n ? "Listo. Toca un grupo, cambia el número y pulsa «Poner», o «Mucho». Si el juego lo devuelve a como estaba, pulsa «Fijar»."
      : "Los datos de este juego no tienen nombres que REX entienda. Búscalo por su número, o usa «Cambiar mi partida guardada».", n ? "ok" : ""); uPintar();
  } catch (e) { uMsg(String(e), "mal"); }
  $("#uBuscar").disabled = false; $("#uBarra").style.width = "0";
};
$("#uFiltro").oninput = uPintar;
$("#uNumero").onclick = () => { $("#secFacil").hidden = false; $("#secFacil").scrollIntoView({ behavior: "smooth" }); };
$("#uNombres").addEventListener("keydown", e => { if (e.key === "Enter") $("#uBuscar").click(); });
$("#uTodo").onchange = uPintar;
$("#uPreset").onchange = () => { const v = $("#uPreset").value; if (!v) return; $("#uNombres").value = v.replace(/ /g, ", "); $("#uPreset").value = ""; $("#uBuscar").click(); };
T.event.listen("unity-avance", e => { $("#uBarra").style.width = (e.payload.hechos / Math.max(1, e.payload.total) * 100) + "%"; uMsg(e.payload.paso + "…"); });
/* ---------- Asistente fácil: búsqueda guiada en cualquier motor ---------- */
const PISTAS = {
  Dinero: ["el dinero (oro, monedas…)", "Compra o vende algo barato"],
  Vida: ["la vida (HP)", "Deja que te golpeen una vez, o cúrate"],
  "Energía": ["la energía o el maná (MP)", "Usa una magia o habilidad"],
  Objeto: ["la cantidad de un objeto", "Usa, compra o recoge uno de ese objeto"],
  Experiencia: ["la experiencia", "Gana un combate o completa algo"],
  Otro: ["ese número", "Haz algo en el juego para que cambie"],
};
let gQue = "", gPaso = 0, gRes = null, gPendiente = "", gBarra = false;
function gMsg(t, tipo) { const m = $("#gMsg"); m.textContent = t; m.className = "msg " + (tipo || ""); }
function gMostrar() {
  const [que, como] = PISTAS[gQue] || PISTAS.Otro;
  $("#gFila").hidden = !gQue || gBarra; $("#gListo").hidden = true;
  $("#gSinNum").hidden = gPaso === 0;
  $("#gBarraBtn").hidden = !gQue || gPaso !== 0;
  $("#gAtras").hidden = !gRes?.hay_atras;
  if (!gQue) { $("#gPaso").innerHTML = "¿Qué quieres cambiar? Toca una opción."; return; }
  if (gPaso === 0) {
    $("#gPaso").innerHTML = `<b>Paso 1.</b> Mira en el juego ${esc(que)} y escribe el número exacto que ves.`;
    $("#gSeguir").textContent = "Buscar"; $("#gNum").value = ""; $("#gNum").focus();
    // Si REX sabe leer la partida guardada, ya sabe el número: el jugador solo confirma.
    const de = rexPartida.valorDe(gQue);
    if (de) { $("#gNum").value = de.valor; $("#gPaso").innerHTML = `<b>Paso 1.</b> En tu última partida guardada, ${esc(de.nombre)} vale <b>${esc(de.valor)}</b>. ¿Es lo que ves ahora en el juego? Pulsa «Buscar». Si no, escribe el número que ves.`; }
    return;
  }
  const n = gRes.total;
  if (n > 12 || gRes.sin_numero) {
    $("#gPaso").innerHTML = `<b>Paso ${gPaso + 1}.</b> ${esc(como)} para que ${gBarra ? "la barra cambie. Luego pulsa «Subió», «Bajó» o «No cambió»." : "el número cambie. Luego escribe el número nuevo que ves."}<br><small class="ayuda">Quedan ${n.toLocaleString("es")} posibles. Cada vez que repites quedan menos.</small>`;
    $("#gSeguir").textContent = "Seguir"; $("#gNum").value = ""; if (!gBarra) $("#gNum").focus();
  } else gListo();
}
function gListo() {
  const r = gRes;
  $("#gPaso").innerHTML = ""; $("#gFila").hidden = true; $("#gSinNum").hidden = true; $("#gListo").hidden = false;
  // Con una barra el número no se ve en el juego: se enseña lo que hay en memoria.
  const vale = gBarra && r.pistas.length ? ` Ahora vale ${[...new Set(r.pistas.map(p => +p.numero.toFixed(3)))].join(", ")}.` : "";
  $("#gDetalle").textContent = (r.total === 1 ? "Es una sola dirección" : `Quedan ${r.total} copias; REX cambia todas a la vez (el juego suele guardar el número en más de un sitio)`) + (r.forma ? `. Forma: ${r.forma}.` : ".") + vale;
  $("#gNuevo").value = gPendiente; gPendiente = ""; $("#gNuevo").focus();
}
/** Lo que responde cada paso del asistente. */
function gPintar(r) {
  if (r.total === 0) {
    gMsg("No lo encontré. Revisa que el número sea exacto (sin puntos ni comas). Si es una barra sin número, pulsa «Es una barra».", "mal");
    gPaso = 0; gRes = null;
  } else {
    gRes = r;
    gMsg(r.aviso || (r.total > 12 || r.sin_numero ? "¡Bien! Sigue así." : ""), r.conservado ? "mal" : "ok");
  }
  gMostrar();
}
async function gPedir(cmd, args, espera) {
  $("#gSeguir").disabled = $("#gBarraBtn").disabled = true;
  if (espera) gMsg(espera);
  try {
    const r = await invoke(cmd, args);
    if (cmd === "mem_guiada_atras") gPaso = Math.max(1, gPaso - (gRes?.conservado ? 0 : 1));
    else if (cmd !== "mem_guiada_filtrar") gPaso = 1;
    else if (!r.conservado) gPaso++;
    gPintar(r);
  } catch (e) { gMsg(String(e), "mal"); }
  $("#gSeguir").disabled = $("#gBarraBtn").disabled = false; $("#gBarra").style.width = "0";
}
function gBuscar(filtro) {
  const v = $("#gNum").value;
  if (!filtro && v === "") return gMsg("Escribe el número que ves en el juego", "mal");
  if (gPaso === 0) return gPedir("mem_guiada_buscar", { numero: +v, motor: gMotorNombre || null }, "Buscando… (unos segundos)");
  return gPedir("mem_guiada_filtrar", { filtro: filtro || "exacto", numero: filtro ? null : +v });
}
function gReiniciar() { gPaso = 0; gRes = null; gBarra = false; gMsg(""); gMostrar(); }
async function gPonerNum(congelar) {
  const v = $("#gNuevo").value; if (v === "") return gMsg("Escribe el número nuevo", "mal");
  try {
    const t = await invoke("mem_guiada_poner", { dir: "", numero: +v, congelar });
    gMsg(t, /devolvió/.test(t) ? "mal" : "ok"); $("#gVolver").hidden = false;
  } catch (e) { gMsg(String(e), "mal"); }
}
$("#gQue").querySelectorAll("[data-q]").forEach(b => b.onclick = () => {
  $("#gQue").querySelectorAll(".chip").forEach(c => c.classList.toggle("activo", c === b));
  gQue = b.dataset.q; gReiniciar();
});
$("#gSeguir").onclick = () => gBuscar(null);
$("#gNum").addEventListener("keydown", e => { if (e.key === "Enter") gBuscar(null); });
$("#secFacil").querySelectorAll("[data-g]").forEach(b => b.onclick = () => gBuscar(b.dataset.g));
$("#gPoner").onclick = () => gPonerNum(false);
$("#gFijar").onclick = () => gPonerNum(true);
$("#gNuevo").addEventListener("keydown", e => { if (e.key === "Enter") gPonerNum(false); });
$("#gOtra").onclick = gReiniciar;
$("#gBarraBtn").onclick = () => { gBarra = true; gMostrar(); gPedir("mem_guiada_sin_numero", { motor: gMotorNombre || null }, "Guardando cómo está la memoria ahora… (unos segundos)"); };
$("#gAtras").onclick = () => gPedir("mem_guiada_atras");
$("#gVolver").onclick = async () => {
  try { gMsg(await invoke("mem_guiada_volver"), "ok"); $("#gVolver").hidden = true; } catch (e) { gMsg(String(e), "mal"); }
};
$("#gGuardar").onclick = async () => {
  const v = $("#gNuevo").value;
  guardados.push({ nombre: gQue === "Otro" ? "Mi número" : gQue, tipo: "auto", valor: v === "" ? 0 : +v, congelar: false });
  try { await invoke("mem_trucos_guardar", { juego, trucos: guardados }); pintarGuardados(); gMsg("Guardado. La próxima vez toca «Buscar» en él y REX te guía.", "ok"); } catch (e) { gMsg(String(e), "mal"); }
};
/* ---------- Cheats por motor: REX reconoce el motor y muestra su paquete ---------- */
let gMotorNombre = "";
async function gMotor() {
  gMotorNombre = ""; $("#secMotor").hidden = false; $("#secUnity").hidden = true; $("#secFacil").hidden = false; $("#mTitulo").textContent = "Reconociendo el motor…";
  $("#mResumen").textContent = "Mirando los archivos del juego. Mientras tanto puedes usar el asistente de abajo."; $("#mTrucos").innerHTML = "";
  try {
    const m = await invoke("mem_motor"); gMotorNombre = m.motor;
    const seguro = m.certeza ? ` (${esc(m.certeza)})` : "";
    $("#gMotor").innerHTML = `Motor: <b>${esc(m.motor)}</b>${seguro}. ${esc(limpio(m.consejo))}`;
    const esUnity = m.paquete.familia === "unity";
    $("#secUnity").hidden = !esUnity; $("#secFacil").hidden = esUnity;
    // Unity: buscar los datos solo, sin que haya que pulsar nada (una vez por juego).
    if (m.paquete.familia === "unity" && uAuto !== juego) { uAuto = juego; $("#uNombres").value = ""; $("#uBuscar").click(); }
    $("#mTitulo").textContent = m.motor; $("#mTrucos").hidden = esUnity;
    $("#mResumen").textContent = limpio(m.paquete.resumen) + (m.otros.length ? ` También encaja: ${m.otros.join(", ")}.` : "");
    if (m.aviso) $("#mResumen").insertAdjacentHTML("afterbegin", `<b class="mal" style="display:block;margin-bottom:4px">${esc(limpio(m.aviso))}</b>`);
    $("#mTrucos").innerHTML = m.paquete.trucos.map((t, i) => `<button class="b chip" data-i="${i}" title="${esc(t.tipo === "menu" ? "Tecla " + t.dato : t.nombre)}">${esc(limpio(t.nombre))}</button>`).join("");
    $("#mTrucos").querySelectorAll("[data-i]").forEach(b => b.onclick = () => mUsar(m.paquete.trucos[+b.dataset.i]));
  } catch (e) { $("#mTitulo").textContent = "Motor sin reconocer"; $("#mResumen").textContent = "Usa el asistente: REX prueba todas las formas."; }
}
function mUsar(t) {
  if (t.tipo === "unity") { $("#uNombres").value = t.dato; $("#secUnity").scrollIntoView({ behavior: "smooth" }); $("#uBuscar").click(); return; }
  if (t.tipo === "menu") { gMsg(`En el juego pulsa ${t.dato} (o F7) para abrir el menú de REX. Si no aparece, instálalo en REX desde la ficha del juego («Menú de trucos en vivo»).`, "ok"); return; }
  const chip = $("#gQue").querySelector(`[data-q="${t.dato}"]`); if (chip) { chip.click(); $("#secFacil").scrollIntoView({ behavior: "smooth" }); }
}
T.event.listen("mem-avance", e => { $("#gBarra").style.width = (e.payload.hechos / Math.max(1, e.payload.total) * 100) + "%"; });
gMostrar();
procesos(); estado();
/* ---------- con cuál menú trabajar: se pregunta al abrir la ventana ---------- */
const elegir = si => { document.querySelector(".caja").classList.toggle("eligiendo", si); };
// Con una búsqueda o cambios a medias no se pregunta: se vuelve a donde estabas.
const aMedias = () => gPaso > 0 || rexPartida.aMedias();
$("#eVivo").onclick = () => { rexPartida.modo(false); elegir(false); };
$("#ePartida").onclick = () => { rexPartida.modo(true); elegir(false); };
$("#eOtro").onclick = () => elegir(true);
addEventListener("keydown", e => {
  if (!document.querySelector(".caja").classList.contains("eligiendo")) return;
  if (e.key === "1") $("#eVivo").click(); else if (e.key === "2") $("#ePartida").click();
});
let pedido = "";
/** Con qué juego abrir: el que está delante (tecla) o el que lo pidió desde su menú. */
async function verPedido(tecla) {
  const p = await invoke("trucos_pedido");
  if (!p) { if (tecla && !aMedias()) elegir(true); return; }
  if (p.pid && !juego) {
    await procesos();
    const s = $("#procesos");
    if (![...s.options].some(o => +o.value === p.pid)) s.insertAdjacentHTML("afterbegin", `<option value="${+p.pid}" data-n="${esc(p.nombre)}">${esc(p.nombre)}</option>`);
    s.value = p.pid;
    $("#cMsg").textContent = `Tu juego ya está elegido: ${p.nombre}. Pulsa Conectar.`; $("#cMsg").className = "msg ok";
  }
  const otro = p.carpeta !== pedido; pedido = p.carpeta;
  if (!p.elegir) { elegir(false); if (otro) await rexPartida.abrirDe(p.carpeta, true); else rexPartida.modo(true); return; }
  if (!otro) { if (!aMedias()) elegir(true); return; }
  elegir(true); $("#eAviso").textContent = "";
  if (!await rexPartida.abrirDe(p.carpeta)) $("#eAviso").textContent = "REX aún no ve partidas que pueda cambiar en este juego. Guarda una vez dentro del juego, o usa «Cambiar ahora».";
}
T.event.listen("trucos-pedido", e => verPedido(e.payload));
elegir(true); verPedido();
