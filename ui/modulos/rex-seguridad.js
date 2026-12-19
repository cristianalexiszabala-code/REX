/*! REX Seguridad v1.0 · escáner de «cosas raras» y aviso de anti-trampas.
 *  Regla de oro: REX AVISA y explica; nunca borra ni bloquea. El jugador decide.
 *  - Pastilla 🟢🟡🔴 en la ficha del juego; al tocarla, la lista en lenguaje sencillo.
 *  - Botones: «Jugar igual», «Ignorar este aviso en este juego», «Analizar con Defender», «Abrir carpeta».
 *  - REX recuerda la decisión, pero si los archivos del juego cambian (otra huella) vuelve a avisar.
 *  - Con 🔴, al darle a Jugar sale una última confirmación (no un bloqueo).
 *  - Antes de usar trucos (mod menu, menú por memoria, OptiScaler) avisa si hay anti-trampas.
 *  Se carga ANTES de app.js (envuelve TAURI.core.invoke) y engancha la ficha cuando app.js ya existe.
 */
(function (root) {
  "use strict";
  const T = root.__TAURI__; if (!T?.core) return;
  const inv0 = T.core.invoke.bind(T.core);
  // __TAURI__ es de solo lectura: app.js e integracion.js llaman a window.rexInvoke si existe.
  const envolturas = [];
  const llamar = (cmd, args, opts) => envolturas.reduceRight((sig, f) => (c, a, o) => f(c, a, o, sig), inv0)(cmd, args, opts);
  root.rexInvoke = llamar;
  root.rexEnvolver = f => envolturas.push(f); // otros módulos (rex-ayuda: registro de errores)
  const LS = "rex-seguridad";
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const tr = s => root.RexIdioma?.t ? root.RexIdioma.t(s) : s;
  const leer = () => { try { return JSON.parse(localStorage.getItem(LS)) || {}; } catch (e) { return {}; } };
  const guardar = d => localStorage.setItem(LS, JSON.stringify(d));
  const ICONO = { verde: "🟢", amarillo: "🟡", rojo: "🔴" };
  const juegos = () => { try { return JUEGOS; } catch (e) { return []; } };

  /* ---------- ventana de confirmación (promesa: true = seguir) ---------- */
  function preguntar(titulo, html, si, no) {
    return new Promise(ok => {
      const c = document.createElement("div"); c.className = "rxs-capa";
      c.innerHTML = `<div class="rxs-caja" role="dialog" aria-modal="true"><h3>${esc(titulo)}</h3><div class="rxs-cuerpo">${html}</div>
        <div class="rxs-bts"><button class="boton" data-r="1">${esc(si)}</button><button class="boton sec" data-r="0">${esc(no)}</button></div></div>`;
      document.body.append(c);
      const fin = r => { c.remove(); ok(r); };
      c.querySelector('[data-r="1"]').onclick = () => fin(true);
      c.querySelector('[data-r="0"]').onclick = () => fin(false);
      c.onclick = e => { if (e.target === c) fin(false); };
      c.querySelector('[data-r="0"]').focus();
    });
  }

  root.RexPreguntar = preguntar; // también lo usan Emuladores y Limpieza
  /* ---------- anti-trampas antes de usar trucos ---------- */
  const CON_TRUCOS = { modmenu_instalar: a => a?.carpeta, optiscaler_instalar: a => a?.exe?.replace(/[\\/][^\\/]*$/, ""), menu_flotante: a => (a?.mostrar === false ? undefined : null) };
  const aceptados = new Set();
  envolturas.push(async function (cmd, args, opts, sig) {
    if (cmd in CON_TRUCOS) {
      const carpeta = CON_TRUCOS[cmd](args);
      if (carpeta !== undefined) {
        let ac = [];
        try { ac = await inv0("seguridad_antitrampas", { carpeta: carpeta || null }); } catch (e) {}
        const clave = ac.join(",") + "|" + (carpeta || "");
        if (ac.length && !aceptados.has(clave)) {
          const seguir = await preguntar(tr("Este juego tiene anti-trampas"),
            `<p>${tr("Encontré")}: <b>${ac.map(esc).join(", ")}</b>.</p><p>${tr("Usar trucos, mods o inyectar algo en un juego con anti-trampas puede hacer que te baneen la cuenta. En juegos de un jugador sin conexión no suele pasar nada.")}</p>`,
            tr("Entiendo, seguir"), tr("Cancelar"));
          if (!seguir) throw tr("Cancelado: el juego tiene anti-trampas");
          aceptados.add(clave);
        }
      }
    }
    return sig(cmd, args, opts);
  });

  /* ---------- escáner ---------- */
  const corriendo = new Map();
  async function analizar(j, forzar) {
    const d = leer(), r0 = d[j.id];
    if (!forzar && r0 && Date.now() - r0.fecha < 10 * 60e3) return r0;
    if (corriendo.has(j.id)) return corriendo.get(j.id);
    const p = inv0("seguridad_analizar", { carpeta: j.carpeta }).then(inf => {
      const d2 = leer(), viejo = d2[j.id] || {};
      const r = { nivel: inf.nivel, hallazgos: inf.hallazgos, huella: inf.huella, incompleto: inf.incompleto, fecha: Date.now(),
        ignorado: viejo.ignorado && viejo.huellaIgnorada === inf.huella, huellaIgnorada: viejo.huellaIgnorada, defender: viejo.huella === inf.huella ? viejo.defender : undefined };
      d2[j.id] = r; guardar(d2); return r;
    }).finally(() => corriendo.delete(j.id));
    corriendo.set(j.id, p); return p;
  }

  function texto(r) {
    if (!r) return tr("Revisando archivos…");
    if (r.ignorado && r.nivel !== "verde") return tr("Aviso ignorado");
    const n = r.hallazgos.length;
    return r.nivel === "verde" ? tr("Sin cosas raras") : r.nivel === "rojo" ? tr("Peligro conocido") : `${n} ${tr(n === 1 ? "cosa rara" : "cosas raras")}`;
  }

  function pastilla(j, r) {
    const ch = document.getElementById("detChips"); if (!ch) return;
    let s = ch.querySelector(".rxs-pastilla");
    if (!s) { s = document.createElement("span"); s.className = "chip rxs-pastilla"; s.style.cursor = "pointer"; ch.append(s); }
    s.dataset.nivel = r ? r.nivel : "";
    s.textContent = (r ? (r.ignorado && r.nivel !== "verde" ? "⚪" : ICONO[r.nivel]) : "⏳") + " " + texto(r);
    s.title = tr("Seguridad del juego: toca para ver el detalle");
    s.onclick = () => panel(j);
  }

  async function panel(j) {
    const r = leer()[j.id] || await analizar(j);
    const c = document.createElement("div"); c.className = "rxs-capa";
    const lista = r.hallazgos.length
      ? r.hallazgos.map((h, i) => `<li data-nivel="${esc(h.nivel)}"><b>${ICONO[h.nivel]} ${esc(tr(h.que))}</b><span>${esc(tr(h.porque))}</span>
          <code>${esc(h.ruta)}</code><button class="boton sec mini" data-abrir="${i}">${tr("Abrir carpeta")}</button></li>`).join("")
      : `<li data-nivel="verde"><b>🟢 ${tr("No encontré nada raro")}</b><span>${tr("Revisé los archivos del juego con las reglas de REX.")}</span></li>`;
    const def = r.defender ? `<p class="rxs-def">${r.defender.estado === "limpio" ? "🛡️ " + tr("Defender no encontró amenazas.") : r.defender.estado === "amenaza" ? "🛡️🔴 " + tr("Defender encontró amenazas") + ": " + r.defender.amenazas.map(esc).join("; ") : "🛡️ " + esc(tr(r.defender.texto || r.defender.estado))}</p>` : "";
    c.innerHTML = `<div class="rxs-caja ancha" role="dialog" aria-modal="true">
      <h3>${ICONO[r.nivel]} ${esc(j.nombre)} · ${texto(r)}</h3>
      <p class="rxs-nota">${tr("REX solo avisa: no borra ni bloquea nada. Tú decides si juegas.")}${r.incompleto ? " " + tr("La carpeta es enorme y solo revisé una parte.") : ""}</p>
      ${def}<ul class="rxs-lista">${lista}</ul><p class="rxs-estado"></p>
      <div class="rxs-bts"><button class="boton" data-a="jugar">▶ ${tr("Jugar igual")}</button>
        ${r.nivel !== "verde" ? `<button class="boton sec" data-a="ignorar">${tr(r.ignorado ? "Volver a avisarme" : "Ignorar este aviso en este juego")}</button>` : ""}
        <button class="boton sec" data-a="defender">🛡️ ${tr("Analizar con Defender")}</button>
        <button class="boton sec" data-a="otra">${tr("Revisar de nuevo")}</button><button class="boton sec" data-a="cerrar">${tr("Cerrar")}</button></div></div>`;
    document.body.append(c);
    const est = c.querySelector(".rxs-estado"), cerrar = () => c.remove();
    c.onclick = e => { if (e.target === c) cerrar(); };
    c.querySelectorAll("[data-abrir]").forEach(b => b.onclick = () => inv0("seguridad_mostrar", { carpeta: j.carpeta, ruta: r.hallazgos[+b.dataset.abrir].ruta }).catch(e => est.textContent = String(e)));
    c.querySelector('[data-a="cerrar"]').onclick = cerrar;
    c.querySelector('[data-a="jugar"]').onclick = () => { cerrar(); jugarYa.add(j.id); root.jugar(j.id); };
    c.querySelector('[data-a="otra"]').onclick = async () => { est.textContent = tr("Revisando archivos…"); await analizar(j, true); cerrar(); refrescar(j); panel(j); };
    const ig = c.querySelector('[data-a="ignorar"]');
    if (ig) ig.onclick = () => { const d = leer(); const x = d[j.id]; x.ignorado = !x.ignorado; x.huellaIgnorada = x.ignorado ? x.huella : null; guardar(d); cerrar(); refrescar(j); };
    c.querySelector('[data-a="defender"]').onclick = async e => {
      e.target.disabled = true; est.textContent = tr("Defender está revisando la carpeta (puede tardar unos minutos)…");
      try {
        const res = await inv0("seguridad_defender", { carpeta: j.carpeta });
        if (res.estado === "sin-defender") res.texto = "Defender no está instalado o no es tu antivirus; usa el tuyo.";
        if (res.estado === "defender-apagado") res.texto = "Defender está apagado porque usas otro antivirus; analiza la carpeta con ese.";
        if (res.estado === "error") res.texto = "Defender no pudo terminar el análisis.";
        const d = leer(); if (d[j.id]) { d[j.id].defender = res; guardar(d); }
        cerrar(); panel(j);
      } catch (err) { est.textContent = String(err); e.target.disabled = false; }
    };
  }

  function refrescar(j) { if (document.getElementById("detNombre")?.textContent === j.nombre) pastilla(j, leer()[j.id]); }

  /* ---------- enganches con app.js ---------- */
  const jugarYa = new Set();
  function enganchar() {
    const abrir = root.abrirDetalle, jugar = root.jugar;
    if (typeof abrir !== "function" || typeof jugar !== "function") return setTimeout(enganchar, 200);
    root.abrirDetalle = function (id) {
      abrir.apply(this, arguments);
      const j = juegos().find(x => x.id === id); if (!j) return;
      const r = leer()[id]; pastilla(j, r);
      if (!r || Date.now() - r.fecha > 10 * 60e3) analizar(j).then(() => refrescar(j)).catch(() => {});
    };
    root.jugar = async function (id) {
      const j = juegos().find(x => x.id === id);
      if (j && !jugarYa.delete(id)) {
        let r = null; try { r = await analizar(j); } catch (e) {}
        if (r && r.nivel === "rojo" && !r.ignorado) {
          const ok = await preguntar(`🔴 ${tr("Este juego tiene archivos peligrosos")}`,
            `<p>${tr("REX encontró cosas que se usan para esconder malware")}:</p><ul class="rxs-lista">${r.hallazgos.filter(h => h.nivel === "rojo").slice(0, 5).map(h => `<li><b>${esc(tr(h.que))}</b><code>${esc(h.ruta)}</code></li>`).join("")}</ul><p>${tr("Puedes jugar igual; la decisión es tuya.")}</p>`,
            tr("Jugar igual"), tr("No jugar"));
          if (!ok) return;
        }
      }
      return jugar.apply(this, arguments);
    };
  }
  enganchar();

  // Al agregar un juego nuevo se revisa enseguida (en segundo plano).
  envolturas.push(async function (cmd, args, opts, sig) {
    const r = await sig(cmd, args, opts);
    if (cmd === "biblioteca_agregar" && r?.id) analizar(r, true).then(x => { if (x.nivel !== "verde") root.aviso?.(`${ICONO[x.nivel]} «${r.nombre}»: ${texto(x)}. ${tr("Ábrelo en la Biblioteca para ver el detalle.")}`); }).catch(() => {});
    return r;
  });

  const css = document.createElement("style");
  css.textContent = `.rxs-capa{position:fixed;inset:0;z-index:80;display:grid;place-items:center;background:rgba(6,4,12,.6);backdrop-filter:blur(8px)}
  .rxs-caja{width:min(460px,92vw);max-height:86vh;overflow:auto;padding:22px;border-radius:18px;background:var(--panel,#1b1428);color:var(--text,#f5f1ff);border:1px solid var(--line,rgba(255,255,255,.14));box-shadow:0 30px 80px rgba(0,0,0,.5);display:grid;gap:12px}
  .rxs-caja.ancha{width:min(640px,94vw)}.rxs-caja h3{margin:0;font-size:18px}.rxs-caja p{margin:0;line-height:1.45}
  .rxs-nota,.rxs-estado{opacity:.75;font-size:13px}.rxs-bts{display:flex;flex-wrap:wrap;gap:8px}
  .rxs-lista{list-style:none;margin:0;padding:0;display:grid;gap:8px}.rxs-lista li{display:grid;gap:4px;padding:10px 12px;border-radius:12px;background:rgba(255,255,255,.05);border-left:3px solid #ffcf4a}
  .rxs-lista li[data-nivel=rojo]{border-color:#ff5a6e}.rxs-lista li[data-nivel=verde]{border-color:#4ade80}.rxs-lista span{opacity:.8;font-size:13px}
  .rxs-lista code{font-size:12px;opacity:.65;word-break:break-all;user-select:text}.rxs-lista .mini{justify-self:start;padding:4px 10px;font-size:12px}
  .rxs-pastilla[data-nivel=rojo]{background:rgba(255,90,110,.18);border-color:#ff5a6e}.rxs-pastilla[data-nivel=amarillo]{background:rgba(255,207,74,.14);border-color:#ffcf4a}`;
  document.head.append(css);

  root.RexSeguridad = { analizar, panel, preguntar };
})(window);
