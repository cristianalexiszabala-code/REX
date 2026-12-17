// REX · Ajustes › Teléfono y tele. Enciende el puente, muestra el QR y el PIN,
// y la lista de teléfonos emparejados (con botón para olvidarlos).
// Uso: RexTelefono.montar(document.querySelector("#ajustesTelefono"))
// Firmado: CAZU
(() => {
  "use strict";
  const inv = (c, a) => window.__TAURI__.core.invoke(c, a);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  const fecha = s => new Date(s * 1000).toLocaleDateString(undefined, { day: "numeric", month: "short" });

  const CSS = `
  .rext{display:grid;gap:14px} .rext [hidden]{display:none!important}
  .rext .fila{display:flex;gap:10px;flex-wrap:wrap;align-items:center}
  .rext .qr{display:grid;grid-template-columns:auto 1fr;gap:18px;align-items:center;padding:14px;border-radius:var(--radius,16px);background:var(--panel,#231735);border:1px solid var(--line,#ffffff22);animation:rextIn .3s ease}
  .rext .qr svg{width:180px;height:180px;border-radius:12px;display:block}
  .rext .pin{font:700 32px/1 ui-monospace,Consolas,monospace;letter-spacing:.25em;color:var(--accent,#9b6dff)}
  .rext small,.rext .ayuda{color:var(--muted,#a99cc4)}
  .rext .disp{display:flex;justify-content:space-between;align-items:center;padding:8px 12px;border-radius:10px;background:var(--bg2,#1b1029)}
  @keyframes rextIn{from{opacity:0;transform:translateY(6px)}}`;

  function montar(raiz) {
    if (!document.getElementById("rext-css")) {
      const s = document.createElement("style"); s.id = "rext-css"; s.textContent = CSS; document.head.appendChild(s);
    }
    raiz.classList.add("rext");
    const pintar = i => {
      const previo = raiz.querySelector("#rextSol")?.innerHTML;
      raiz.innerHTML = `
        <div class="fila"><b style="flex:1">Usar REX desde el teléfono o la tele</b>
          <button class="boton ${i.encendido ? "sec" : ""}" data-a="${i.encendido ? "apagar" : "encender"}">${i.encendido ? "Apagar" : "Encender"}</button></div>
        <p class="ayuda">Solo funciona en el Wi-Fi de tu casa. Cada teléfono necesita el PIN una vez. REX nunca abre nada a internet.</p>
        <p class="ayuda">⚠️ Úsalo solo en tu Wi-Fi de casa, no en Wi-Fi públicos o compartidos. El PIN cambia cada 5 minutos y un teléfono que no se usa en 30 días se olvida solo.</p>
        <details class="qr" style="display:block"><summary><b>📋 Qué tienes que descargar</b> <small>(todo gratis)</small></summary>
          <p class="ayuda" style="margin-top:6px"><b>En el teléfono o la tele:</b><br>
          • <b>App REX</b> (archivo REX-android.apk de la página de REX en GitHub, sección Releases). O sin instalar nada: abre en el navegador del teléfono la dirección de abajo.<br>
          • <b>Moonlight</b> (Google Play, también en Android TV) para ver y jugar en vivo los juegos del PC.<br>
          <b>En este PC:</b><br>
          • <b>Sunshine</b>: REX lo instala con el botón «Preparar el PC». Windows pedirá permiso.<br>
          • Opcional: <b>Ollama</b> (ollama.com) si quieres traducir en el teléfono gratis usando la IA del PC.<br>
          • Los juegos de RPG Maker 2000/2003 en el teléfono usan <b>EasyRPG</b>: la app lo baja sola la primera vez (unos MB).</p></details>
        ${i.encendido ? `
        <div class="qr">${i.qr_svg || ""}
          <div><small>Escanéalo con la cámara del teléfono o escribe en la app:</small>
            <div style="margin:6px 0"><b>${esc(i.ips[0] || "—")}</b> <small>puerto ${i.puerto}</small></div>
            <small>PIN</small><div class="pin">${esc(i.pin)}</div>
            <button class="boton sec" data-a="pin" style="margin-top:8px">Otro PIN</button></div></div>` : ""}
        <div class="qr" style="display:block" id="rextJugar"><b>Jugar cualquier juego del PC en el teléfono o la tele</b>
          <p class="ayuda">Con Sunshine (aquí) y Moonlight (en el teléfono), gratis y con muy poco retraso por el Wi-Fi.</p>
          <div id="rextSol"><small>Revisando…</small></div></div>
        <div><small>Teléfonos emparejados</small></div>
        ${i.dispositivos.length ? i.dispositivos.map(d => `<div class="disp"><span>📱 ${esc(d.nombre)} <small>· desde ${fecha(d.desde)} · usado ${fecha(d.ultima_vez)}</small></span>
          <button class="boton sec" data-olvidar="${d.desde}">Olvidar</button></div>`).join("") : '<p class="ayuda">Ninguno todavía.</p>'}
        ${i.dispositivos.length > 1 ? '<div class="fila"><button class="boton sec" data-a="todos">Olvidar todos (si perdiste un teléfono)</button></div>' : ""}`;
      if (previo) raiz.querySelector("#rextSol").innerHTML = previo;
    };
    const pintarSol = async () => {
      const caja = raiz.querySelector("#rextSol"); if (!caja) return;
      let e; try { e = await inv("streaming_estado"); } catch (x) { caja.textContent = String(x); return; }
      caja.innerHTML = `<p>${e.cuenta ? "✅" : "⚠️"} ${esc(e.mensaje)}</p>
        ${e.telefonos?.length ? `<p class="ayuda">Emparejados con Moonlight: ${esc(e.telefonos.join(", "))}</p>` : ""}
        <div class="fila">
          ${!e.instalado ? '<button class="boton" data-s="instalar">Preparar el PC (instalar Sunshine)</button>' : ""}
          ${e.instalado && !e.corriendo ? '<p class="ayuda">Abre Sunshine (menú Inicio) y vuelve aquí.</p>' : ""}
          ${e.instalado && e.corriendo && !e.cuenta ? '<button class="boton" data-s="cuenta">Conectar REX con Sunshine</button><button class="boton sec" data-s="mia">Ya tengo usuario de Sunshine</button>' : ""}
          ${e.cuenta ? '<button class="boton sec" data-s="juegos">Poner mis juegos en Moonlight</button>' : ""}
        </div>
        <div class="fila" id="rextMia" hidden><input id="rextU" placeholder="Usuario de Sunshine"><input id="rextC" type="password" placeholder="Contraseña"><button class="boton sec" data-s="guardarMia">Guardar</button></div>`;
    };
    const sol = async (accion) => {
      const caja = raiz.querySelector("#rextSol");
      try {
        if (accion === "mia") return (raiz.querySelector("#rextMia").hidden = false);
        caja.insertAdjacentHTML("afterbegin", "<p class='ayuda'>Trabajando…</p>");
        const r = await inv({ instalar: "streaming_instalar", cuenta: "streaming_crear_cuenta", juegos: "streaming_sincronizar", guardarMia: "streaming_usar_cuenta" }[accion],
          accion === "guardarMia" ? { usuario: raiz.querySelector("#rextU").value, clave: raiz.querySelector("#rextC").value } : undefined);
        alert(r);
      } catch (x) {
        alert(String(x));
        // Si Sunshine ya tenía cuenta, REX no la cambia: pide la del usuario.
        if (accion === "cuenta" && /ya tiene una cuenta/.test(String(x))) { await pintarSol(); raiz.querySelector("#rextMia").hidden = false; return; }
      }
      pintarSol();
    };
    let ultimo = "";
    const hacer = async (c, a) => { try { const i = await inv(c, a); const k = JSON.stringify(i); if (k !== ultimo) { ultimo = k; pintar(i); } } catch (e) { raiz.insertAdjacentHTML("beforeend", `<p style="color:var(--bad)">${esc(e)}</p>`); } };
    raiz.onclick = async e => {
      const b = e.target.closest("button"); if (!b) return;
      if (b.dataset.s) return sol(b.dataset.s);
      if (b.dataset.olvidar) return hacer("puente_olvidar", { desde: +b.dataset.olvidar });
      if (b.dataset.a === "todos" && !await confirm("¿Olvidar todos los teléfonos? Tendrán que emparejarse otra vez con el PIN.")) return;
      hacer({ encender: "puente_encender", apagar: "puente_apagar", pin: "puente_nuevo_pin", todos: "puente_olvidar_todos" }[b.dataset.a]);
    };
    hacer("puente_estado").then(pintarSol);
    // Cuando un teléfono se empareja, el PIN cambia: refrescar cada tanto mientras se ve.
    const t = setInterval(() => raiz.isConnected ? (!document.hidden && hacer("puente_estado")) : clearInterval(t), 4000);
  }
  // Un teléfono pide emparejar Moonlight: eso da pantalla, teclado y ratón del PC entero,
  // así que SIEMPRE se pregunta aquí (revisión v6, P2). Funciona con cualquier pantalla abierta.
  window.__TAURI__?.event?.listen("puente-pide-moonlight", async e => {
    const n = e.payload?.nombre || "un teléfono";
    const si = (await confirm(`«${n}» quiere jugar en Moonlight.\n\nEsto deja a ese teléfono VER y CONTROLAR tu PC (pantalla, teclado y ratón) mientras está conectado.\n\n¿Lo permites?`)) === true;
    try { alert(await inv("streaming_aprobar_pin", { si })); } catch (x) { if (si) alert(String(x)); }
  });

  window.RexTelefono = { montar };
})();
