const T = window.__TAURI__;
const invoke = (c, a) => T.core.invoke(c, a);
const $ = s => document.querySelector(s);
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
let juego = "", guardados = [];

function msg(t, tipo) { const m = $("#msg"); m.textContent = t; m.className = "msg " + (tipo || ""); }

async function procesos() {
  const l = await invoke("mem_procesos");
  $("#procesos").innerHTML = l.map(p => `<option value="${+p.pid}" data-n="${esc(p.nombre)}">${esc(p.nombre)} · ${+p.ram_mb} MB</option>`).join("");
}

async function estado() {
  const e = await invoke("mem_estado");
  $("#juego").textContent = e.conectado ? e.nombre : "sin juego";
  if (e.conectado && juego !== e.nombre) { juego = e.nombre; await cargarGuardados(); }
}

function pintar(r) {
  msg(r.total === 0 ? "No quedó nada. Haz una búsqueda nueva." : `${r.total.toLocaleString("es")} resultados${r.total > 60 ? " (muestro 60)" : ""}`, r.total ? "ok" : "mal");
  const tipo = $("#tipo").value;
  $("#resultados").innerHTML = r.total > 400 ? '<div class="ayuda">Todavía hay muchos: cambia el número en el juego y vuelve a filtrar.</div>' :
    r.muestra.map(([d, v]) => `<div class="res" data-d="${esc(d)}"><span><code>${esc(d)}</code> = <b>${esc(v)}</b></span><input type="number" value="${esc(v)}"><button class="b" data-a="poner">Poner</button><button class="b" data-a="congelar" title="Lo mantiene fijo">❄</button></div>`).join("");
  $("#resultados").querySelectorAll(".res").forEach(f => f.querySelectorAll("button").forEach(b => b.onclick = async () => {
    const v = +f.querySelector("input").value;
    try {
      msg(await invoke("mem_poner", { dir: f.dataset.d, valorNuevo: v, tipoValor: tipo, congelar: b.dataset.a === "congelar" }), "ok");
      const nombre = $("#nombreTruco").value.trim(); $("#nombreTruco").value = "";
      if (nombre) { guardados.push({ nombre, tipo, valor: v, congelar: b.dataset.a === "congelar" }); await invoke("mem_trucos_guardar", { juego, trucos: guardados }); pintarGuardados(); }
    } catch (e) { msg(String(e), "mal"); }
  }));
}

async function cargarGuardados() { guardados = await invoke("mem_trucos", { juego }); pintarGuardados(); }
function pintarGuardados() {
  $("#guardados").innerHTML = guardados.length ? guardados.map((t, i) => `<div class="res"><span>${esc(t.nombre)}</span><span>${esc(t.valor)}${t.congelar ? " ❄" : ""}</span><button class="b" data-i="${i}" data-a="usar" title="Pone el número para buscarlo otra vez">Buscar</button><button class="b" data-i="${i}" data-a="borrar">🗑</button></div>`).join("")
    : '<div class="ayuda">Aún no hay. Cuando pongas un valor, REX te ofrece guardarlo con un nombre.</div>';
  $("#guardados").querySelectorAll("button").forEach(b => b.onclick = async () => {
    const t = guardados[+b.dataset.i];
    if (b.dataset.a === "borrar") { guardados.splice(+b.dataset.i, 1); await invoke("mem_trucos_guardar", { juego, trucos: guardados }); pintarGuardados(); }
    else { $("#tipo").value = t.tipo; $("#valor").focus(); msg(`Busca el valor actual de «${t.nombre}» y luego ponle ${t.valor}.`); }
  });
}

$("#refrescar").onclick = procesos;
$("#conectar").onclick = async () => {
  const o = $("#procesos").selectedOptions[0]; if (!o) return;
  try { msg(await invoke("mem_abrir", { pid: +o.value, nombre: o.dataset.n }) + ". Pulsa Insert en el juego para mostrar u ocultar este menú.", "ok"); await estado(); } catch (e) { msg(String(e), "mal"); }
};
$("#buscar").onclick = async () => {
  const v = $("#valor").value; if (v === "") return msg("Escribe el número que ves en el juego", "mal");
  $("#buscar").disabled = true; msg("Buscando… (unos segundos)");
  try { pintar(await invoke("mem_buscar", { valorBuscado: +v, tipoValor: $("#tipo").value })); } catch (e) { msg(String(e), "mal"); }
  $("#buscar").disabled = false; $("#barra").style.width = "0";
};
document.querySelectorAll("[data-f]").forEach(b => b.onclick = async () => {
  const f = b.dataset.f, v = $("#valor").value;
  if (f === "exacto" && v === "") return msg("Escribe el valor nuevo arriba", "mal");
  try { pintar(await invoke("mem_siguiente", { filtro: f, valorBuscado: f === "exacto" ? +v : null })); } catch (e) { msg(String(e), "mal"); }
});
$("#ocultar").onclick = () => invoke("menu_flotante", { mostrar: false });
T.event.listen("mem-avance", e => { $("#barra").style.width = (e.payload.hechos / Math.max(1, e.payload.total) * 100) + "%"; });
T.event.listen("mem-cerrado", () => { msg("El juego se cerró.", "mal"); estado(); });
T.event.listen("mem-soltado", e => { msg(`Dejé de congelar ${(e.payload || []).length} valor(es): el juego movió ese dato en memoria. Búscalo otra vez.`, "mal"); estado(); });
T.event.listen("mem-tecla", e => msg(e.payload, "mal"));
$("#valor").addEventListener("keydown", e => { if (e.key === "Enter") $("#buscar").click(); });
procesos(); estado();
