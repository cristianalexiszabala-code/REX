// REX móvil · juegos Android (solo en la app de Android): el jugador elige entre los que tiene
// instalados, o instala un .apk descargado, y los abre desde REX. También los manda al PC.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R?.TAURI || !/Android/.test(navigator.userAgent)) return;
  const { $, esc, aviso, hoja } = R;
  const inv = (c, a) => R.TAURI.core.invoke(c, a);
  const CLAVE = "rex.apps";
  const leer = () => { try { return JSON.parse(localStorage.getItem(CLAVE)) || []; } catch { return []; } };
  const guardar = l => { try { localStorage.setItem(CLAVE, JSON.stringify(l)); } catch { aviso("No queda espacio para guardar la lista", true); } pintar(); };
  const mb = b => (b > 1e9 ? (b / 1e9).toFixed(1) + " GB" : Math.max(1, Math.round(b / 1e6)) + " MB");
  const ico = a => `<span class="ico">${a.icono ? `<img src="${esc(a.icono)}" alt="" loading="lazy">` : esc(a.nombre.slice(0, 2).toUpperCase())}</span>`;

  $("#locales").insertAdjacentHTML("afterend", `
    <div class="tarjeta" id="tarjetaApps">
      <small>Juegos de Android</small>
      <p class="ayuda" id="appsAyuda">Elige los juegos que ya tienes instalados, o instala un .apk que hayas descargado.</p>
      <div class="fila"><button class="b primario" id="btnApps">＋ Elegir juegos</button><button class="b" id="btnApk">Instalar un .apk</button></div>
      <p class="msg" id="appsMsg" role="status"></p>
    </div>
    <div id="apps" class="lista"></div>`);

  function pintar() {
    const l = leer();
    $("#appsAyuda").hidden = l.length > 0;
    $("#apps").innerHTML = l.map(a => `
      <div class="local" data-app="${esc(a.paquete)}" role="button" tabindex="0">
        ${ico(a)}<span><b>${esc(a.nombre)}</b><small>Android · ${mb(a.bytes)}</small></span>
        <button class="jugar" data-abrir="${esc(a.paquete)}" aria-label="Jugar">▶</button>
      </div>`).join("");
  }
  async function abrir(paquete) {
    try { if (!(await inv("apk_abrir", { paquete }))) aviso("Ese juego ya no está instalado", true); }
    catch (e) { aviso(String(e), true); }
  }
  $("#apps").onclick = e => {
    const j = e.target.closest("[data-abrir]");
    if (j) return abrir(j.dataset.abrir);
    const t = e.target.closest("[data-app]"), a = t && leer().find(x => x.paquete === t.dataset.app);
    if (a) hoja(`<h2>${esc(a.nombre)}</h2><p class="ayuda">Juego de Android · ${mb(a.bytes)}</p>
      <button class="b primario ancho" data-a="jugar">▶ Jugar</button>
      <button class="b ancho" data-a="pc">💻 Mandar al PC</button>
      <button class="b ancho" data-a="quitar">Quitar de REX (no lo desinstala)</button>`, x => {
      if (x === "jugar") abrir(a.paquete);
      if (x === "quitar") guardar(leer().filter(y => y.paquete !== a.paquete));
      if (x === "pc") alPC(a);
    });
  };

  /* ---------------- elegir entre los instalados ---------------- */
  $("#btnApps").onclick = async () => {
    const b = $("#btnApps"); b.disabled = true; b.textContent = "Buscando…";
    let todas;
    try { todas = await inv("apk_lista"); } catch (e) { return aviso(String(e), true); }
    finally { b.disabled = false; b.textContent = "＋ Elegir juegos"; }
    todas.sort((x, y) => x.nombre.localeCompare(y.nombre));
    const puestos = new Set(leer().map(a => a.paquete));
    hoja(`<h2>¿Qué juegos quieres en REX?</h2>
      <input id="appsBuscar" type="search" placeholder="Buscar" autocomplete="off">
      <label class="appsTodas"><input type="checkbox" id="appsTodas"> Mostrar todas las apps (si falta un juego)</label>
      <div class="lista" id="appsElegir"></div>
      <button class="b primario ancho" data-a="listo">Listo</button>`, x => {
      if (x === "listo") guardar(todas.filter(a => puestos.has(a.paquete)));
    });
    const ver = () => {
      const q = $("#appsBuscar").value.toLowerCase(), t = $("#appsTodas").checked;
      const l = todas.filter(a => (t || a.juego || puestos.has(a.paquete)) && a.nombre.toLowerCase().includes(q));
      $("#appsElegir").innerHTML = l.map(a => `<label class="local">${ico(a)}<span><b>${esc(a.nombre)}</b><small>${mb(a.bytes)}</small></span>
        <input type="checkbox" value="${esc(a.paquete)}"${puestos.has(a.paquete) ? " checked" : ""}></label>`).join("") || '<p class="ayuda">No veo juegos. Marca «Mostrar todas las apps».</p>';
    };
    $("#appsBuscar").oninput = $("#appsTodas").onchange = ver;
    $("#appsElegir").onchange = e => { puestos[e.target.checked ? "add" : "delete"](e.target.value); };
    ver();
  };

  /* ---------------- instalar un .apk descargado (Android pide confirmar) ---------------- */
  const msg = (t, c = "") => { const m = $("#appsMsg"); m.className = "msg " + c; m.textContent = t; };
  const pausa = ms => new Promise(r => setTimeout(r, ms));
  async function instalar(ruta) {
    const b = $("#btnApk"); b.disabled = true;
    msg("Leyendo el juego…");
    try {
      await inv("apk_instalar", { ruta });
      msg("Confirma en la ventana de Android. Si te pide permiso para «instalar apps desconocidas», dáselo a REX.");
      for (let i = 0; i < 600; i++) {
        const e = await inv("apk_estado");
        if (e.startsWith("error:")) throw e.slice(6);
        if (e.startsWith("listo:")) {
          const a = (await inv("apk_lista")).find(x => x.paquete === e.slice(6));
          if (a) guardar([...leer().filter(x => x.paquete !== a.paquete), a]);
          return msg(a ? `✓ «${a.nombre}» instalado` : "✓ Instalado", "ok");
        }
        await pausa(1000);
      }
      msg("");
    } catch (e) { msg(String(e), "mal"); }
    finally { b.disabled = false; }
  }
  $("#btnApk").onclick = async () => {
    let r;
    try { r = await inv("plugin:dialog|open", { options: { multiple: false, directory: false, filters: [] } }); }
    catch (e) { return aviso(String(e), true); }
    if (r) instalar(typeof r === "string" ? r : r.path);
  };

  /* ---------------- mandar al PC ---------------- */
  async function alPC(a) {
    if (!R.hayPC()) return R.mostrarConectar();
    const { base, llave } = JSON.parse(localStorage.getItem("rex.pc") || "{}");
    msg(`Preparando «${a.nombre}»…`);
    const fuera = await R.TAURI.event.listen("traer-avance", e => {
      const p = e.payload;
      msg(p.espera ? "Acepta el juego en la ventana de REX del PC" : `Mandando «${a.nombre}»… ${Math.round(100 * p.hechos / (p.total || 1))} %`);
    });
    try {
      await inv("apk_enviar", { pc: { base, llave }, paquete: a.paquete });
      msg(`✓ «${a.nombre}» está en el PC: REX › Emuladores › Juegos de Android`, "ok");
    } catch (e) { msg(String(e), "mal"); }
    finally { fuera(); }
  }
  pintar();
})();
