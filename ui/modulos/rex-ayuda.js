// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Botón «Algo no funciona»: arma un informe para pedir ayuda. No envía nada solo.
// REX quita (en Rust, ayuda.rs) tu nombre, rutas, correos, IP y claves; tú lo ves y lo editas antes.
// Se abre desde Ajustes › Acerca de, con Ctrl+K y desde cualquier aviso de error.
// También abre la página de la web «Cuéntanos qué tal» (fallos, ideas y opiniones).
"use strict";
(() => {
  const T = window.__TAURI__;
  const llamar = (c, a) => T ? (window.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración");
  const errores = []; // los últimos 15, solo en memoria
  const hora = () => new Date().toLocaleTimeString("es", { hour12: false });
  // Cada error también va a rex.log (registro.rs), sin repetir el mismo en menos de 1 minuto.
  const vistos = new Map();
  function aRegistro(texto, nivel = "ERROR") {
    const t = String(texto).slice(0, 1500), ahora = Date.now();
    if (ahora - (vistos.get(t) || 0) < 60000) return;
    vistos.set(t, ahora); if (vistos.size > 200) vistos.clear();
    T?.core.invoke("registro_anotar", { nivel, texto: t }).catch(() => {});
  }
  function anotar(texto) {
    errores.push(`[${hora()}] ${String(texto).slice(0, 400)}`);
    if (errores.length > 15) errores.shift();
    aRegistro(texto);
  }
  // Comandos de Rust que fallan: quedan en el registro con su nombre.
  window.rexEnvolver?.(async (cmd, args, opts, sig) => {
    try { return await sig(cmd, args, opts); }
    catch (e) { if (!String(cmd).startsWith("registro_")) aRegistro(`${cmd}: ${e?.message || e}`); throw e; }
  });
  window.addEventListener("error", e => anotar("JS: " + (e.message || e.error)));
  window.addEventListener("unhandledrejection", e => anotar("Promesa: " + (e.reason?.message || e.reason)));

  /* Cada aviso de error guarda el texto y trae su botón «¿Algo no funciona?». */
  const avisoViejo = window.aviso;
  if (typeof avisoViejo === "function") {
    window.aviso = (texto, color) => {
      avisoViejo(texto, color);
      if (color !== "var(--bad)" && !String(texto).startsWith("✗")) return;
      anotar(texto);
      const a = document.querySelector("#avisos")?.lastElementChild; if (!a) return;
      const b = document.createElement("button");
      b.className = "boton sec mini"; b.textContent = "¿Algo no funciona?"; b.style.marginLeft = "auto";
      b.onclick = () => abrir(); a.append(b);
    };
  }

  function extra(conConsola) {
    const pag = document.querySelector(".nav-item.activo")?.dataset.pag || "?";
    let t = `- Página: ${pag}\n- Ventana: ${innerWidth}×${innerHeight} · idioma ${navigator.language}\n`;
    t += `\n### Lo que pasó (escríbelo tú)\n\n\n### Últimos errores\n${errores.length ? errores.join("\n") : "(ninguno)"}\n`;
    if (conConsola) {
      const l = [...document.querySelectorAll("#trConsola .c-linea")].slice(-15).map(d => d.textContent.trim());
      if (l.length) t += `\n### Consola de traducción (últimas líneas)\n${l.join("\n")}\n`;
    }
    return t;
  }

  let caja = null;
  async function abrir() {
    if (caja) return;
    caja = document.createElement("div");
    caja.style.cssText = "position:fixed;inset:0;z-index:9000;display:grid;place-items:center;background:rgba(0,0,0,.5)";
    caja.innerHTML = `<div style="width:min(680px,94vw);max-height:90vh;display:flex;flex-direction:column;gap:10px;padding:18px;background:var(--panel-solid);border:1px solid var(--line);border-radius:var(--radius);box-shadow:0 30px 80px rgba(0,0,0,.5)">
      <b style="font-size:17px">🛟 Algo no funciona</b>
      <small style="color:var(--muted)">REX armó este informe y quitó tu nombre, rutas, correos y claves. Revísalo y escribe qué pasó. Si lo cuentas en la página de REX, ahí <b>todo es público</b>: revísalo antes. <b>Nada se publica</b> hasta que tú lo escribas allá.</small>
      <label style="display:flex;gap:6px;align-items:center;color:var(--muted);font-size:13px"><input type="checkbox" id="ayConsola" checked> Incluir las últimas líneas de la consola de traducción</label>
      <label style="display:flex;gap:6px;align-items:center;color:var(--muted);font-size:13px"><input type="checkbox" id="ayRegistro" checked> Incluir el registro de errores de REX (últimas 60 líneas, ya limpio)</label>
      <textarea id="ayTexto" spellcheck="false" style="flex:1;min-height:300px;resize:vertical;padding:10px;font:12px/1.45 ui-monospace,Consolas,monospace;background:var(--bg);color:var(--text);border:1px solid var(--line);border-radius:var(--radius-sm)">Armando informe…</textarea>
      <div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:flex-end">
        <button class="boton sec" data-ay="cerrar">Cerrar</button>
        <button class="boton sec" data-ay="guardar">💾 Guardar .txt</button>
        <button class="boton sec" data-ay="github" title="Abre GitHub con el informe escrito; tú lo envías si quieres">🐙 Abrir en GitHub</button>
        <button class="boton sec" data-ay="copiar">📋 Copiar</button>
        <button class="boton" data-ay="mandar" title="Abre la página de REX con el informe a la vista y lo copia">📨 Contarlo en la página de REX</button>
      </div></div>`;
    document.body.append(caja);
    const txt = caja.querySelector("#ayTexto");
    const armar = async () => {
      try { txt.value = await llamar("ayuda_informe", { extra: extra(caja.querySelector("#ayConsola").checked), registro: caja.querySelector("#ayRegistro").checked }); }
      catch (e) { txt.value = "No pude leer los datos del sistema (" + e + ").\n\n" + extra(false); }
      // El cursor queda donde hay que escribir lo que pasó.
      const i = txt.value.indexOf("(escríbelo tú)\n\n"); if (i >= 0) { txt.focus(); txt.setSelectionRange(i + 16, i + 16); }
    };
    caja.querySelector("#ayConsola").onchange = caja.querySelector("#ayRegistro").onchange = armar;
    caja.onclick = async e => {
      if (e.target === caja) return cerrar();
      const a = e.target.closest("[data-ay]")?.dataset.ay; if (!a) return;
      if (a === "cerrar") return cerrar();
      if (a === "copiar") { try { await navigator.clipboard.writeText(txt.value); avisoViejo?.("✓ Informe copiado"); } catch { txt.select(); document.execCommand("copy"); } }
      if (a === "guardar") { const l = document.createElement("a"); l.href = URL.createObjectURL(new Blob([txt.value], { type: "text/plain" })); l.download = "REX_informe.txt"; l.click(); setTimeout(() => URL.revokeObjectURL(l.href), 2000); }
      if (a === "mandar") return opinar("falla", txt.value);
      if (a === "github") { try { if (await llamar("ayuda_abrir_github", { texto: txt.value })) { await navigator.clipboard.writeText(txt.value).catch(() => {}); avisoViejo?.("El informe era largo: copié el completo, pégalo en GitHub."); } } catch (x) { avisoViejo?.(String(x), "var(--bad)"); } }
    };
    caja.addEventListener("keydown", e => { if (e.key === "Escape") cerrar(); });
    armar();
  }
  function cerrar() { caja?.remove(); caja = null; }

  async function opinar(tipo = "opinion", texto = null) {
    // Se copia antes de abrir: con el navegador delante, Windows puede no dejar copiar.
    const copiado = texto ? await navigator.clipboard.writeText(texto).then(() => true, () => false) : false;
    try {
      await llamar("ayuda_abrir_opinar", { tipo, texto });
      if (copiado) avisoViejo?.("✓ Informe copiado: pégalo en la página. Recuerda que ahí es público.");
    } catch (x) { avisoViejo?.(String(x), "var(--bad)"); }
  }

  // Si la vez anterior REX se cerró de golpe o por un error, se avisa una vez al abrir.
  if (T) setTimeout(() => T.core.invoke("registro_cierre_anterior").then(m => {
    if (!m) return;
    window.aviso?.("✗ " + m + " Si vuelve a pasar, toca «¿Algo no funciona?» y envía el informe.", "var(--bad)");
  }).catch(() => {}), 2500);

  window.RexAyuda = { abrir, anotar, opinar };
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Algo no funciona (informe para pedir ayuda)", abrir], ["Cuéntanos qué tal REX", () => opinar()]);
})();
