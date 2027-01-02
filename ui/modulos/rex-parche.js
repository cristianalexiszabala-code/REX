// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Parches de traducción para compartir (v0.41): crea un .exe (se abre sin REX) o un .rexparche con lo que
// la traducción cambió en el juego, y pone o quita los parches de otras personas.
// Usa de app.js: trCarpeta, JUEGOS, idiomas(), aviso(), elegirCarpeta(). API: RexParche.crear(), RexParche.abrir(ruta?)
(function (root) {
  "use strict";
  const T = root.__TAURI__;
  const invoke = (c, a) => T ? (root.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración");
  const h = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const css = document.createElement("style");
  css.textContent = `
.rpa-panel{margin-top:16px;padding-top:14px;border-top:1px solid var(--line)}
.rpa-panel h2{margin:0 0 4px}.rpa-panel .botones{margin-top:10px}
.rxd-caja.rpa{width:min(620px,calc(100vw - 40px))}
.rpa .rejilla2{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:0 14px}
.rpa textarea.entrada{min-height:64px;resize:vertical;font:inherit}
.rpa .modos{grid-template-columns:repeat(auto-fit,minmax(220px,1fr))}
.rpa .modos button{color:inherit;font:inherit;align-content:start}
.rpa details{margin:0 0 14px}.rpa summary{cursor:pointer;color:var(--muted);margin-bottom:10px}
.rpa .msg{margin:12px 0 0;padding:10px 12px;border-radius:var(--radius-sm,10px);background:color-mix(in srgb,var(--accent) 14%,transparent);color:var(--text)}
.rpa .msg.ok{box-shadow:inset 0 0 0 1px var(--ok)}.rpa .msg.ojo{box-shadow:inset 0 0 0 1px var(--warn)}.rpa .msg.mal{box-shadow:inset 0 0 0 1px var(--bad)}
.rpa dl{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px 16px;margin:12px 0}
.rpa dt{font-size:12.5px;color:var(--muted)}.rpa dd{margin:0;font-weight:600;overflow-wrap:anywhere}
.rpa .dos{display:flex;gap:10px;align-items:center;margin-bottom:12px}.rpa .dos .entrada{flex:1;min-width:0;overflow-wrap:anywhere}
.rxd-bot button:disabled{opacity:.45;cursor:default}`;
  document.head.appendChild(css);

  const nombreIdioma = c => { try { const n = new Intl.DisplayNames(["es"], { type: "language" }).of(c); return n[0].toUpperCase() + n.slice(1); } catch { return c; } };
  const carpetaActual = () => typeof trCarpeta === "string" ? trCarpeta : "";
  const nombreJuego = c => (typeof JUEGOS !== "undefined" && JUEGOS.find(j => j.carpeta === c)?.nombre) || c.split(/[\\/]/).filter(Boolean).pop() || "";
  const tam = b => b < 1e6 ? Math.max(1, Math.round(b / 1024)) + " KB" : (b / 1048576).toFixed(1).replace(".", ",") + " MB";

  let enCurso = 0; // para no cerrar REX a mitad de un parche
  function ventana(html, titulo) {
    const antes = document.activeElement, f = document.createElement("div");
    f.className = "rxd-fondo";
    f.innerHTML = `<div class="rxd-caja rpa" role="dialog" aria-modal="true" aria-label="${h(titulo)}"><h3>${h(titulo)}</h3>${html}</div>`;
    const v = { f, q: s => f.querySelector(s), ocupado: false, cerrar() { if (v.ocupado) return; document.removeEventListener("keydown", tecla, true); v.alCerrar?.(); f.remove(); antes?.focus?.(); } };
    const tecla = e => {
      if (document.querySelector(".rxd-fondo:last-of-type") !== f) return;
      if (e.key === "Escape") { e.stopPropagation(); v.cerrar(); }
      if (e.key === "Tab") {
        const l = [...f.querySelectorAll("button,input,textarea,select,summary")].filter(x => !x.disabled && x.offsetParent);
        const i = l.indexOf(document.activeElement);
        if (e.shiftKey ? i <= 0 : i === l.length - 1) { e.preventDefault(); l[e.shiftKey ? l.length - 1 : 0]?.focus(); }
      }
    };
    document.addEventListener("keydown", tecla, true);
    f.addEventListener("mousedown", e => { if (e.target === f) v.cerrar(); });
    f.querySelectorAll("[data-cerrar]").forEach(b => b.onclick = v.cerrar);
    document.body.append(f); f.querySelector("button")?.focus();
    v.decir = (t, tipo) => { const m = v.q(".msg"); m.hidden = !t; m.className = "msg " + (tipo || ""); m.textContent = t || ""; };
    // Mientras trabaja no se puede cerrar ni pulsar dos veces.
    v.haciendo = async (t, fn) => {
      if (v.ocupado) return;
      v.ocupado = true; enCurso++; v.decir(t);
      const bs = [...f.querySelectorAll("button")].filter(b => !b.disabled); bs.forEach(b => b.disabled = true);
      let un; try { un = await T?.event.listen("parche-avance", e => { const [n, x] = e.payload; if (x > 60) v.decir(`${t} ${Math.round(n * 100 / x)} %`); }); } catch { /* sin avance */ }
      try { return await fn(); } catch (e) { v.decir(String(e), "mal"); } finally { un?.(); bs.forEach(b => b.disabled = false); v.ocupado = false; enCurso--; }
    };
    return v;
  }
  const campo = (id, t, max, extra = "") => `<label class="campo"><span>${t}</span><input class="entrada" id="${id}" maxlength="${max}" autocomplete="off" spellcheck="false" ${extra}></label>`;

  /* ---------- crear ---------- */
  async function crear() {
    const c = carpetaActual();
    const v = ventana(`
      <p>El parche solo lleva lo que cambió la traducción, nunca el juego. Quien lo reciba elige la carpeta de su juego y lo aplica.</p>
      <div class="modos" id="rpaDe"><button data-v="rex"><b>Este juego</b><small>${c ? h(nombreJuego(c)) : "Elige antes un juego en Traducir"}</small></button><button data-v="otra"><b>Otra traducción</b><small>Hecha con cualquier programa: compara el juego original y el traducido</small></button></div>
      <div id="rpaDos" hidden><div class="dos"><button class="boton sec" id="rpaO">Juego original</button><span class="entrada" id="rpaOt">Sin elegir</span></div><div class="dos"><button class="boton sec" id="rpaT">Juego traducido</button><span class="entrada" id="rpaTt">Sin elegir</span></div></div>
      <div class="rejilla2">${campo("rpaJuego", "Juego", 120)}${campo("rpaVer", "Versión del juego", 60, 'placeholder="Ej. 1.2"')}${campo("rpaMotor", "Motor", 60)}${campo("rpaCon", "Traducido con", 120)}${campo("rpaAutor", "Hecho por", 60)}${campo("rpaVp", "Versión del parche", 30)}</div>
      <details><summary>Notas y contacto (opcional)</summary><label class="campo"><span>Notas para quien lo use</span><textarea class="entrada" id="rpaNotas" maxlength="1500"></textarea></label>${campo("rpaContacto", "Contacto o página", 200)}</details>
      <div class="modos" id="rpaTipo"><button data-v="exe"><b>Programa (.exe)</b><small>Se abre solo, sin tener REX. Windows puede avisar porque no está firmado.</small></button><button data-v="rexparche"><b>Archivo (.rexparche)</b><small>Más liviano. Se abre con REX o con cualquier parche .exe de REX.</small></button></div>
      <p class="msg" role="status" hidden></p>
      <div class="rxd-bot"><button data-cerrar>Cerrar</button><button class="si" id="rpaOk">Guardar parche</button></div>`, "Crear parche para compartir");
    let de = "rex", tipo = "exe", orig = "", trad = "", base = {}, hayExe = true;
    const marcar = (id, val) => v.q(id).querySelectorAll("button").forEach(b => b.setAttribute("aria-pressed", b.dataset.v === val));
    const pon = d => { base = d; for (const [i, k] of [["#rpaVer", "version_juego"], ["#rpaMotor", "motor"], ["#rpaCon", "herramienta"], ["#rpaVp", "version_parche"]]) v.q(i).value = d[k] || ""; };
    const poder = () => v.q("#rpaOk").disabled = de === "rex" ? !base.motor : !(orig && trad);
    const elegirTipo = t => { if (t === "exe" && !hayExe) return v.decir("Este REX solo puede guardar .rexparche: el programa .exe se crea desde REX para Windows.", "ojo"); tipo = t; marcar("#rpaTipo", t); };

    v.q("#rpaAutor").value = localStorage.getItem("rex-parche-autor") || "";
    if (!v.q("#rpaAutor").value) root.RexPerfiles?.ultimoPerfil?.().then(p => { if (p?.nombre && !v.q("#rpaAutor").value) v.q("#rpaAutor").value = p.nombre; }).catch(() => {});
    v.q("#rpaContacto").value = localStorage.getItem("rex-parche-contacto") || "";

    async function modo(m) {
      de = m; marcar("#rpaDe", m); v.q("#rpaDos").hidden = m === "rex"; v.decir("");
      if (m === "otra") { base = { version_parche: "1.0", ...idiomas() }; v.q("#rpaVp").value ||= "1.0"; return poder(); }
      base = {}; poder();
      if (!c) return v.decir("Primero elige un juego en Traducir, o usa «Otra traducción».", "ojo");
      v.q("#rpaJuego").value = nombreJuego(c);
      await v.haciendo("Revisando la traducción…", async () => {
        const p = await invoke("parche_preparar", { carpeta: c, ...idiomas() });
        hayExe = p.exe; if (!hayExe) elegirTipo("rexparche");
        pon(p.datos); v.decir(`${p.datos.textos.toLocaleString("es")} textos de ${nombreIdioma(p.datos.origen)} a ${nombreIdioma(p.datos.destino)}. Revisa los datos y guarda.`);
      });
      poder();
    }
    v.q("#rpaDe").onclick = e => { const b = e.target.closest("button"); if (b && !v.ocupado) modo(b.dataset.v); };
    v.q("#rpaTipo").onclick = e => { const b = e.target.closest("button"); if (b) elegirTipo(b.dataset.v); };
    v.q("#rpaO").onclick = async () => { const x = await elegirCarpeta("Carpeta del juego ORIGINAL, sin traducir"); if (x) { orig = x; v.q("#rpaOt").textContent = x; v.q("#rpaJuego").value ||= nombreJuego(x); version(x); poder(); } };
    v.q("#rpaT").onclick = async () => { const x = await elegirCarpeta("Carpeta del juego ya TRADUCIDO"); if (x) { trad = x; v.q("#rpaTt").textContent = x; poder(); } };
    const version = x => invoke("juego_version", { carpeta: x }).then(r => { if (r?.version) v.q("#rpaVer").value ||= r.version; }).catch(() => {});

    v.q("#rpaOk").onclick = async () => {
      const val = i => v.q(i).value.trim();
      if (!val("#rpaJuego")) { v.decir("Escribe el nombre del juego.", "ojo"); return v.q("#rpaJuego").focus(); }
      const datos = { ...base, juego: val("#rpaJuego"), version_juego: val("#rpaVer"), motor: val("#rpaMotor"), herramienta: val("#rpaCon"), autor: val("#rpaAutor"), version_parche: val("#rpaVp"), notas: val("#rpaNotas"), contacto: val("#rpaContacto") };
      localStorage.setItem("rex-parche-autor", datos.autor); localStorage.setItem("rex-parche-contacto", datos.contacto);
      const limpio = `Parche ${datos.juego} ${nombreIdioma(datos.destino)}`.replace(/[\\/:*?"<>|.]+/g, " ").replace(/\s+/g, " ").trim();
      const salida = await T.dialog.save({ title: "Guardar el parche", defaultPath: `${limpio}.${tipo}`, filters: [{ name: "Parche de REX", extensions: [tipo] }] });
      if (!salida) return;
      await v.haciendo("Creando el parche…", async () => {
        const r = await invoke("parche_crear", { carpeta: de === "rex" ? c : trad, original: de === "rex" ? null : orig, datos, salida });
        v.decir(`✓ Parche guardado (${tam(r.bytes)}, ${r.archivos} archivos): ${r.ruta}`, "ok");
        aviso("✓ Parche listo para compartir", "var(--ok)");
      });
    };
    marcar("#rpaTipo", tipo);
    modo(c ? "rex" : "otra");
    return v;
  }

  /* ---------- poner el de otra persona ---------- */
  async function abrir(ruta) {
    ruta ||= await T?.dialog.open({ title: "Elige el parche", filters: [{ name: "Parche de REX", extensions: ["rexparche", "exe"] }] });
    if (!ruta) return;
    let p; try { p = await invoke("parche_abrir", { ruta, carpeta: null }); } catch (e) { return aviso(String(e), "var(--bad)"); }
    const d = p.datos;
    const filas = [["Idioma", [d.origen, d.destino].filter(Boolean).map(nombreIdioma).join(" → ")], ["Versión del juego", d.version_juego || "Sin indicar"], ["Motor", d.motor], ["Traducido con", d.herramienta || "Sin indicar"], ["Hecho por", d.autor || "Sin indicar"], ["Versión del parche", d.version_parche],
      ["Textos traducidos", d.textos ? d.textos.toLocaleString("es") : ""], ["Fecha", d.fecha ? new Date(d.fecha * 1000).toLocaleDateString("es", { dateStyle: "medium" }) : ""], ["Contacto", d.contacto]];
    const v = ventana(`<dl data-no-traducir>${filas.filter(f => f[1]).map(f => `<div><dt>${f[0]}</dt><dd>${h(f[1])}</dd></div>`).join("")}</dl>${d.notas ? `<p data-no-traducir>${h(d.notas)}</p>` : ""}
      <div class="dos"><button class="boton sec" id="rpaC">Carpeta del juego</button><span class="entrada" id="rpaCt">Sin elegir</span></div>
      ${p.programas ? "<p>Este parche agrega programas al juego (.dll o .exe). Úsalo solo si confías en quien te lo pasó.</p>" : ""}
      <p class="msg" role="status" hidden></p>
      <div class="rxd-bot"><button data-cerrar>Cerrar</button><button id="rpaQ" hidden>Quitar traducción</button><button class="si" id="rpaA" disabled>Aplicar</button></div>`, d.juego || "Parche de traducción");
    let c = "", rev = null;
    const mirar = async (x, despues) => {
      rev = null; c = x; v.q("#rpaCt").textContent = x;
      await v.haciendo("Comprobando el juego…", async () => { rev = (await invoke("parche_abrir", { ruta, carpeta: x })).revision; c = rev.carpeta; v.q("#rpaCt").textContent = c; });
      const e = rev?.estado, todo = rev && rev.encajan === rev.total;
      v.q("#rpaA").disabled = !(todo && (e === "listo" || e === "puesto") || e === "parcial");
      v.q("#rpaA").textContent = e === "parcial" ? "Aplicar solo lo que encaja" : e === "puesto" ? "Volver a aplicar" : "Aplicar";
      v.q("#rpaQ").hidden = !rev?.puesto;
      if (!rev) return;
      const de = d.version_juego ? ` El parche es para la ${d.version_juego}.` : "";
      if (despues) return v.decir(...despues);
      v.decir(...({
        listo: rev.exe_distinto ? ["Es el juego, aunque parece de otra versión. Este parche suele funcionar igual y se puede quitar.", "ojo"] : ["Es el juego correcto. Todo listo para aplicar.", "ok"],
        puesto: ["Este juego ya tiene un parche puesto.", "ok"],
        parcial: [`Tu juego es de otra versión.${de} Encajan ${rev.encajan} de ${rev.total} archivos: el resto seguirá en su idioma original.`, "ojo"],
        otra_version: [`Tu juego es de otra versión y el parche no encaja.${de} No se cambió nada.`, "ojo"],
        traducido_rex: ["Este juego ya está traducido con REX. Pulsa «Deshacer» en Traducir y vuelve a intentarlo.", "ojo"],
        no_es: ["En esa carpeta no está este juego. Elige la carpeta donde está su .exe.", "mal"],
      })[e]);
    };
    v.q("#rpaC").onclick = async () => { const x = await elegirCarpeta("Carpeta del juego"); if (x) mirar(x); };
    v.q("#rpaA").onclick = async () => { const n = await v.haciendo("Aplicando…", () => invoke("parche_aplicar", { ruta, carpeta: c, parcial: rev.estado === "parcial" })); if (n !== undefined) mirar(c, ["✓ La traducción está puesta. Ya puedes abrir el juego.", "ok"]); };
    v.q("#rpaQ").onclick = async () => { const n = await v.haciendo("Quitando…", () => invoke("parche_quitar", { carpeta: c })); if (n !== undefined) mirar(c, [n ? `Traducción quitada. ${n} archivo(s) habían cambiado después y se dejaron como están.` : "El juego volvió a su idioma original.", n ? "ojo" : "ok"]); };
    const cc = carpetaActual(), j = typeof JUEGOS !== "undefined" && JUEGOS.find(j => j.nombre.toLowerCase() === (d.juego || "").toLowerCase());
    if (j) mirar(j.carpeta); else if (cc && nombreJuego(cc).toLowerCase() === (d.juego || "").toLowerCase()) mirar(cc);
    return v;
  }

  /* ---------- en Traducir ---------- */
  function poner() {
    if (document.getElementById("rpaPanel")) return;
    const caja = document.createElement("div");
    caja.className = "rpa-panel"; caja.id = "rpaPanel";
    caja.innerHTML = `<h2>Compartir la traducción</h2><p class="ayuda">Crea un parche con tu nombre para que otros traduzcan su juego sin tener REX, o pon el que te pasaron.</p>
      <div class="botones"><button class="boton sec" id="btnParche">Crear parche</button><button class="boton sec" id="btnParcheAbrir">Abrir un parche</button></div>`;
    const b = document.getElementById("trMsg");
    if (b) b.parentElement.append(caja); else document.getElementById("pag-traducir")?.append(caja);
    caja.querySelector("#btnParche").onclick = crear;
    caja.querySelector("#btnParcheAbrir").onclick = () => abrir();
  }
  poner();
  if (typeof COMANDOS !== "undefined" && Array.isArray(COMANDOS)) COMANDOS.push(["Crear parche de traducción para compartir", crear], ["Abrir un parche de traducción", () => abrir()]);
  root.RexParche = { crear, abrir, ventana, campo, ocupado: () => enCurso > 0, version: "1.0" };
})(window);
