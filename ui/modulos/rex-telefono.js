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
  .rext .fila{display:flex;gap:10px;flex-wrap:wrap;align-items:center} .rext .fila>*{flex:0 1 auto} .rext #rextSol>*+*{margin-top:10px}
  .rext input:not([type=checkbox]):not([type=radio]),.rextPinG,.rextPc input{background:var(--bg2,#1b1029);color:var(--text,#f3eefe);border:1px solid var(--line,#ffffff22);border-radius:var(--radius-sm,10px);padding:8px 10px;font:inherit}
  .rext .qr{display:grid;grid-template-columns:auto 1fr;gap:18px;align-items:center;padding:14px;border-radius:var(--radius,16px);background:var(--panel,#231735);border:1px solid var(--line,#ffffff22);animation:rextIn .3s ease}
  .rext .qr svg{width:180px;height:180px;border-radius:12px;display:block}
  .rext .pin{font:700 32px/1 ui-monospace,Consolas,monospace;letter-spacing:.25em;color:var(--accent,#9b6dff)}
  .rext small,.rext .ayuda{color:var(--muted,#a99cc4)}
  .rext .disp{display:flex;justify-content:space-between;align-items:center;padding:8px 12px;border-radius:10px;background:var(--bg2,#1b1029)}
  .rext .pasos{margin:6px 0 10px;padding-left:22px;display:grid;grid-template-columns:minmax(0,1fr);gap:4px}
  .rext .pasos li.ok{color:var(--muted,#a99cc4);text-decoration:line-through}
  .rext input.pinml{font:700 26px/1 ui-monospace,Consolas,monospace;letter-spacing:.4em;width:7.5em;text-align:center;padding:8px 10px;border-radius:12px}
  .rext .espera{padding:8px 12px;border-radius:10px;background:var(--bg2,#1b1029);border:1px solid var(--accent,#9b6dff);animation:rextLuz 1.6s ease-in-out infinite alternate}
  .rext .espera label{display:flex;gap:8px;align-items:center;cursor:pointer}
  @keyframes rextLuz{to{box-shadow:0 0 14px var(--accent,#9b6dff)}}
  @keyframes rextIn{from{opacity:0;transform:translateY(6px)}}`;

  // Se pone ya: también lo usan las ventanas de este módulo (PIN de Moonlight, dejar listo el PC).
  { const s = document.createElement("style"); s.id = "rext-css"; s.textContent = CSS; document.head.appendChild(s); }

  function montar(raiz) {
    raiz.classList.add("rext");
    let ipPC = "", puertoPC = 47800, diag = null;
    // Firewall y red «Pública» de Windows: se revisa una vez al abrir (y tras arreglarlo).
    const revisarRed = () => inv("puente_diagnostico").then(d => { diag = d; const c = raiz.querySelector("#rextDiag"); if (c) c.innerHTML = htmlDiag(); }).catch(() => {});
    const htmlDiag = () => !diag ? "" : `
      ${!diag.firewall ? `<p>⚠️ El <b>Firewall de Windows</b> puede no dejar entrar al teléfono (Sunshine trae su permiso; REX no).</p>
        <div class="fila"><button class="boton" data-d="firewall">Permitir en el Firewall</button><small>Windows te pedirá permiso. Solo abre el puerto ${puertoPC} de REX.</small></div>` : ""}
      ${diag.red_publica ? `<p>⚠️ Windows tiene tu Wi-Fi como red <b>Pública</b> y bloquea a los demás aparatos de la casa. Cámbiala a <b>Privada</b>: Configuración › Red e Internet › Wi-Fi (o Ethernet) › tu red › Tipo de perfil de red › Privada.</p>` : ""}`;
    revisarRed();
    const pintar = i => {
      ipPC = i.ips?.[0] || ipPC; puertoPC = i.puerto || puertoPC;
      // Se repinta al cambiar el PIN o al usarse un teléfono: lo de Sunshine se conserva tal cual,
      // con lo que se esté escribiendo, y el desplegable sigue abierto si lo estaba.
      const sol = raiz.querySelector("#rextSol"), foco = sol?.contains(document.activeElement) ? document.activeElement : null;
      const abierto = raiz.querySelector("details")?.open;
      raiz.innerHTML = `
        <div class="fila"><b style="flex:1">Usar REX desde el teléfono o la tele</b>
          <button class="boton sec" data-a="tutorial" title="Paso a paso para cada PC y celular">🧭 Tutorial</button>
          <button class="boton ${i.encendido ? "sec" : ""}" data-a="${i.encendido ? "apagar" : "encender"}">${i.encendido ? "Apagar" : "Encender"}</button></div>
        <p class="ayuda">Solo funciona en el Wi-Fi de tu casa. Cada teléfono necesita el PIN una vez. REX nunca abre nada a internet. Si el teléfono no encuentra el PC: en Windows la red debe ser <b>Privada</b> (Configuración › Red e Internet › Wi-Fi).</p>
        <p class="ayuda">⚠️ Úsalo solo en tu Wi-Fi de casa, no en Wi-Fi públicos o compartidos. El PIN cambia cada 5 minutos y un teléfono que no se usa en 30 días se olvida solo.</p>
        <details class="qr" style="display:block"><summary><b>📋 Qué tienes que descargar</b> <small>(todo gratis)</small></summary>
          <p class="ayuda" style="margin-top:6px"><b>En el teléfono o la tele:</b><br>
          • <b>App REX</b> (archivo REX-android.apk de la página de REX en GitHub, sección Releases). O sin instalar nada: abre en el navegador del teléfono la dirección de abajo.<br>
          • <b>Moonlight</b> (Google Play, también en Android TV) para ver y jugar en vivo los juegos del PC.<br>
          <b>En este PC:</b><br>
          • <b>Sunshine</b>: REX lo instala con el botón «Dejar este PC listo». Windows pedirá permiso.<br>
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
        <div id="rextDiag">${htmlDiag()}</div>
        <div><small>Teléfonos emparejados</small></div>
        ${i.dispositivos.length ? i.dispositivos.map(d => `<div class="disp"><span>📱 ${esc(d.nombre)} <small>· desde ${fecha(d.desde)} · usado ${fecha(d.ultima_vez)}</small></span>
          <button class="boton sec" data-olvidar="${d.desde}">Olvidar</button></div>`).join("") : '<p class="ayuda">Ninguno todavía.</p>'}
        ${i.dispositivos.length > 1 ? '<div class="fila"><button class="boton sec" data-a="todos">Olvidar todos (si perdiste un teléfono)</button></div>' : ""}`;
      if (sol) { raiz.querySelector("#rextSol").replaceWith(sol); foco?.focus(); }
      if (abierto) raiz.querySelector("details").open = true;
    };
    // Paso a paso de Moonlight: el PIN que sale en el celular se escribe AQUÍ, en el PC.
    // (Al cambiar de app en el celular, Moonlight reinicia el PIN: escribirlo en el PC lo evita.)
    const pasosML = e => `
      <div id="rextML" style="margin-top:10px"><b>Emparejar Moonlight (una vez por celular o tele)</b>
        <ol class="pasos">
          <li class="${e.instalado ? "ok" : ""}">Sunshine instalado en este PC.</li>
          <li class="${e.cuenta ? "ok" : ""}">REX conectado con Sunshine.</li>
          <li>En el celular abre <b>Moonlight</b>. Si no ves este PC, toca <b>+</b> y escribe <b>${esc(ipPC || "la IP de este PC")}</b>.</li>
          <li>Toca este PC en Moonlight: te mostrará <b>4 números</b>. No cierres Moonlight.</li>
          <li>Escribe esos 4 números aquí:</li>
        </ol>
        <div id="rextPend"></div>
        <div class="fila"><input id="rextPinML" class="pinml" inputmode="numeric" maxlength="4" autocomplete="off" placeholder="0000" aria-label="PIN de Moonlight">
          <button class="boton" data-s="pinML">Emparejar</button></div>
        <p class="ayuda" id="rextMLres" aria-live="polite"></p></div>`;
    const pintarPend = async () => {
      const caja = raiz.querySelector("#rextPend"); if (!caja) return;
      let l; try { l = await inv("streaming_pendientes"); } catch (x) { caja.innerHTML = ""; return; }
      if (l === null) { caja.innerHTML = ""; return; } // Sunshine viejo: no sabe listarlos, igual funciona.
      const elegido = caja.querySelector("input:checked")?.value;
      const k = JSON.stringify(l) + elegido; if (caja.dataset.k === k) return; caja.dataset.k = k;
      caja.innerHTML = l.length ? l.map((p, n) => `<div class="espera"><label><input type="radio" name="rextPed" value="${esc(p.id)}" ${(elegido ? elegido === p.id : n === 0) ? "checked" : ""} ${l.length === 1 ? "hidden" : ""}>
          📱 Moonlight en <b>${esc(p.nombre || "un celular")}</b> <small>${esc(p.ip)}</small> está esperando el PIN
          <button class="boton sec" data-cancelar="${esc(p.id)}" style="margin-left:auto">Cancelar</button></label></div>`).join("")
        : '<p class="ayuda">Esperando a que Moonlight pida emparejar…</p>';
      if (l.length) { const pm = raiz.querySelector("#rextPinML"); if (pm && document.activeElement !== pm && !pm.value) pm.focus(); }
    };
    const pintarSol = async () => {
      const caja = raiz.querySelector("#rextSol"); if (!caja) return;
      let e; try { e = await inv("streaming_estado"); } catch (x) { caja.textContent = String(x); return; }
      caja.innerHTML = `<p>${e.cuenta ? "✅" : "⚠️"} ${esc(e.mensaje)}</p>
        <div id="rextClientes"></div>
        <div class="fila">
          <button class="boton ${e.cuenta ? "sec" : ""}" data-s="preparar">${e.cuenta ? "Comprobar este PC" : "Dejar este PC listo (un solo botón)"}</button>
          ${e.cuenta ? '<button class="boton sec" data-s="juegos">Poner mis juegos en Moonlight</button>' : ""}
        </div>
        ${e.instalado && !e.mandos ? '<p class="ayuda">🎮 Para que un mando conectado al celular funcione en el PC falta ViGEmBus (el mando virtual de Sunshine).</p><div class="fila"><button class="boton sec" data-s="mandos">Preparar mandos</button></div>' : ""}
        <label style="display:flex;gap:14px;align-items:center;width:100%;box-sizing:border-box;margin:12px 0;padding:14px 16px;border:1px solid var(--line);border-radius:var(--radius-sm);cursor:pointer;font-size:15px;line-height:1.4"><input type="checkbox" id="rextMandoCel" style="flex:none;width:22px;height:22px;accent-color:var(--accent)" ${await inv("mando_permitido").catch(() => false) ? "checked" : ""}>
          <span style="flex:1"><b>🎮 Dejar que el celular mande botones</b><br><small style="color:var(--muted)">El mando de REX encima de Moonlight. Solo desde teléfonos emparejados y en el Wi-Fi de tu casa.</small></span></label>
        ${e.cuenta && e.corriendo ? pasosML(e) : ""}
        <div class="fila" id="rextMia" hidden><input id="rextU" placeholder="Usuario de Sunshine"><input id="rextC" type="password" placeholder="Contraseña"><button class="boton sec" data-s="guardarMia">Guardar</button></div>`;
      pintarClientes();
    };
    // Emparejados en Sunshine: quitar los rotos/repetidos arregla «The client is not authorized».
    const pintarClientes = async () => {
      const c = raiz.querySelector("#rextClientes"); if (!c) return;
      let l; try { l = await inv("streaming_clientes"); } catch { c.innerHTML = ""; return; }
      if (!l.length) { c.innerHTML = ""; return; }
      const veces = n => l.filter(x => x.nombre.toLowerCase() === n.toLowerCase()).length;
      c.innerHTML = `<p class="ayuda">Emparejados con Moonlight:</p>${l.map(x => `<div class="disp"><span>🎮 ${esc(x.nombre || "Moonlight")}
          ${!x.activo ? ' <small style="color:var(--bad)">desactivado en Sunshine</small>' : veces(x.nombre) > 1 ? " <small>(repetido)</small>" : ""}</span>
          <button class="boton sec" data-quitar="${esc(x.uuid)}">Quitar</button></div>`).join("")}
        <p class="ayuda">¿Moonlight dice «The client is not authorized», sale tu PC repetido o con candado? Quita aquí ese celular y en Moonlight toca el PC con candado: REX te pedirá el PIN otra vez. En Moonlight puedes borrar las copias que giran (mantén presionado › Eliminar PC).</p>`;
    };
    let trabajando = false; // un clic doble (o Enter tras el 4.º número) no hace lo mismo dos veces
    const sol = async a => { if (trabajando) return; trabajando = true; try { await solHacer(a); } finally { trabajando = false; } };
    const solHacer = async (accion) => {
      const caja = raiz.querySelector("#rextSol");
      if (accion === "preparar") return preparar();
      if (accion === "pinML") {
        const pm = raiz.querySelector("#rextPinML"), res = raiz.querySelector("#rextMLres");
        const pin = (pm.value || "").replace(/\D/g, "");
        if (pin.length !== 4) { res.textContent = "Escribe los 4 números que muestra Moonlight."; pm.focus(); return; }
        res.textContent = "Emparejando…";
        try { const ok = await inv("streaming_pin_pc", { pin, pedido: raiz.querySelector("#rextPend input:checked")?.value || null }); await pintarSol(); const r2 = raiz.querySelector("#rextMLres"); if (r2) r2.textContent = "✅ " + ok; }
        catch (x) { res.textContent = "⚠️ " + String(x); pm.select(); }
        return;
      }
      try {
        if (accion === "mia") return (raiz.querySelector("#rextMia").hidden = false);
        caja.insertAdjacentHTML("afterbegin", "<p class='ayuda'>Trabajando…</p>");
        const r = await inv({ instalar: "streaming_instalar", mandos: "streaming_instalar_mandos", cuenta: "streaming_crear_cuenta", juegos: "streaming_sincronizar", guardarMia: "streaming_usar_cuenta" }[accion],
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
    const hacer = async (c, a) => { try { const i = await inv(c, a); const k = JSON.stringify(i); raiz.querySelector(".rextErr")?.remove(); if (k !== ultimo) { ultimo = k; pintar(i); } }
      catch (e) { raiz.querySelector(".rextErr")?.remove(); raiz.insertAdjacentHTML("beforeend", `<p class="rextErr" style="color:var(--bad)">${esc(e)}</p>`); } };
    raiz.onclick = async e => {
      const b = e.target.closest("button"); if (!b) return;
      if (b.dataset.s) return sol(b.dataset.s);
      if (b.dataset.quitar) { if (await confirm("¿Quitar este celular de Moonlight?\n\nTendrá que emparejarse otra vez con el PIN.")) { try { await inv("streaming_quitar_cliente", { uuid: b.dataset.quitar }); } catch (x) { alert(String(x)); } pintarClientes(); } return; }
      if (b.dataset.d === "firewall") { b.disabled = true; try { alert(await inv("puente_permitir_firewall")); } catch (x) { alert(String(x)); } return revisarRed(); }
      if (b.dataset.cancelar) { e.preventDefault(); try { await inv("streaming_cancelar_pin", { pedido: b.dataset.cancelar }); } catch (x) { alert(String(x)); } return pintarPend(); }
      if (b.dataset.a === "tutorial") return window.RexTutorial?.abrir({ desde: "pc", ip: ipPC, puerto: puertoPC });
      if (b.dataset.olvidar) return hacer("puente_olvidar", { desde: +b.dataset.olvidar });
      if (b.dataset.a === "todos" && !await confirm("¿Olvidar todos los teléfonos? Tendrán que emparejarse otra vez con el PIN.")) return;
      // REX recuerda si el puente quedó encendido y lo vuelve a encender al abrirse.
      if (b.dataset.a === "encender") localStorage.setItem("rex.puente", "1");
      if (b.dataset.a === "apagar") localStorage.removeItem("rex.puente");
      hacer({ encender: "puente_encender", apagar: "puente_apagar", pin: "puente_nuevo_pin", todos: "puente_olvidar_todos" }[b.dataset.a]);
    };
    pintarAjustes = () => raiz.isConnected && (pintarSol(), revisarRed());
    hacer("puente_estado").then(pintarSol);
    // Cuando un teléfono se empareja, el PIN cambia: refrescar cada tanto mientras se ve.
    const t = setInterval(() => raiz.isConnected ? (!document.hidden && hacer("puente_estado")) : clearInterval(t), 4000);
    // Pedidos de Moonlight: se miran cada 2,5 s solo mientras el paso a paso está a la vista.
    const t2 = setInterval(() => raiz.isConnected ? (!document.hidden && raiz.querySelector("#rextPend") && pintarPend()) : clearInterval(t2), 2500);
    // Enter o el 4.º número envían solos; solo se aceptan números.
    raiz.addEventListener("change", e => {
      if (e.target.id !== "rextMandoCel") return;
      const si = e.target.checked;
      inv("mando_permitir", { si }).catch(x => { e.target.checked = !si; window.RexAyuda?.anotar("Mando del celular: " + x); window.aviso?.(String(x), "var(--bad)"); });
    });
    raiz.addEventListener("input", e => { if (e.target.id === "rextPinML") { e.target.value = e.target.value.replace(/\D/g, "").slice(0, 4); if (e.target.value.length === 4) sol("pinML"); } });
    raiz.addEventListener("keydown", e => { if (e.target.id === "rextPinML" && e.key === "Enter") sol("pinML"); });
  }
  // Un teléfono pide emparejar Moonlight: eso da pantalla, teclado y ratón del PC entero,
  // así que SIEMPRE se pregunta aquí (revisión v6, P2). Funciona con cualquier pantalla abierta.
  window.__TAURI__?.event?.listen("puente-pide-moonlight", async e => {
    const n = e.payload?.nombre || "un teléfono";
    const si = (await confirm(`«${n}» quiere jugar en Moonlight.\n\nEsto deja a ese teléfono VER y CONTROLAR tu PC (pantalla, teclado y ratón) mientras está conectado.\n\n¿Lo permites?`)) === true;
    try { alert(await inv("streaming_aprobar_pin", { si })); } catch (x) { if (si) alert(String(x)); }
  });

  // Un celular quiere mandar un juego: SIEMPRE se pregunta. Si nadie contesta en 90 s, la ventana se va sola.
  const peso = b => b > 1e9 ? (b / 1e9).toFixed(1) + " GB" : Math.max(1, Math.round(b / 1e6)) + " MB";
  let cerrarPide = null;
  window.__TAURI__?.event?.listen("puente-pide-juego", ({ payload: p }) => {
    cerrarPide?.();
    const f = document.createElement("div");
    f.className = "rxd-fondo"; f.setAttribute("data-no-traducir", "");
    f.innerHTML = `<div class="rxd-caja" role="dialog" aria-modal="true" aria-labelledby="rextJt">
      <h3 id="rextJt">📱 Tu celular quiere enviarte «${esc(p.nombre)}»</h3>
      <p>${peso(p.bytes)}. Se guardará en:\n${esc(p.carpeta)}</p>
      <div class="rxd-bot"><button class="no">No</button><button class="si">Recibir</button></div></div>`;
    const cerrar = cerrarPide = () => { cerrarPide = null; document.removeEventListener("keydown", tecla, true); f.remove(); };
    const di = si => { inv("puente_juego_responder", { turno: p.turno, si }).catch(() => {}); cerrar(); };
    const tecla = e => { if (e.key === "Escape") { e.preventDefault(); di(false); } };
    f.querySelector(".no").onclick = () => di(false); f.querySelector(".si").onclick = () => di(true);
    document.addEventListener("keydown", tecla, true);
    document.body.appendChild(f); f.querySelector(".si").focus();
  });
  window.__TAURI__?.event?.listen("puente-pide-juego-fin", () => cerrarPide?.());
  window.__TAURI__?.event?.listen("puente-llego-juego", ({ payload: p }) => {
    window.cargarBiblioteca?.();
    window.aviso?.(`📱 «${p.nombre}» llegó del celular y ya está en tu biblioteca`);
    if (p.aviso) alert(p.aviso);
  });
  // Botón «Enviar al celular» de la ficha del juego.
  async function enviar(id) {
    const j = typeof JUEGOS !== "undefined" && JUEGOS.find(x => x.id === id), tr = s => window.RexIdioma?.t?.(s) ?? s;
    const pesan = j ? await inv("texturas_para_celular", { carpeta: j.carpeta }).catch(() => null) : null;
    let texturas = false;
    if (pesan != null) {
      const o = { titulo: tr("Enviar al celular"), texto: j.nombre, casilla: `${tr("Llevar también las texturas mejoradas")} (+${peso(pesan)})`, si: tr("Enviar"), no: tr("Cancelar") };
      if (!await window.RexDialogo.preguntar(o)) return;
      texturas = !!o.marcada;
    }
    try { alert("📲 " + await inv("puente_ofrecer_juego", { id, texturas })); } catch (e) { alert(String(e)); }
  }
  document.addEventListener("click", e => { if (e.target.closest("#detCelular") && typeof abierto !== "undefined" && abierto) enviar(abierto); });

  /* ---------- Dejar listo el PC para jugar en el celular: un solo botón ---------- */
  // Hace solo lo que falta, en orden. Windows pide sus permisos; REX dice antes qué va a cambiar.
  let preparando = false;
  async function preparar() {
    if (preparando) return; preparando = true;
    const f = document.createElement("div");
    f.className = "rxd-fondo"; f.setAttribute("data-no-traducir", "");
    f.innerHTML = `<div class="rxd-caja" role="dialog" aria-modal="true" aria-labelledby="rextPt">
      <h3 id="rextPt">📺 Jugar los juegos de este PC en el celular</h3>
      <p class="rextPi">Revisando qué falta…</p><ul class="rextPl" style="list-style:none;padding:0;margin:8px 0;display:grid;gap:8px" aria-live="polite"></ul>
      <div class="rextPc" hidden style="display:grid;gap:8px"><p>Ya tenías Sunshine con tu propia cuenta. Escríbela una vez (REX la guarda en Windows, no la cambia):</p>
        <input class="u" placeholder="Usuario de Sunshine"><input class="c" type="password" placeholder="Contraseña"></div>
      <div class="rxd-bot"><button class="no">Cerrar</button><button class="si" hidden>Dejar todo listo</button></div></div>`;
    document.body.appendChild(f);
    const $ = s => f.querySelector(s), si = $(".si"), no = $(".no"), info = $(".rextPi"), lista = $(".rextPl"), cta = $(".rextPc");
    cta.style.display = "none";
    let trabajando = false, casa = true;
    const cerrar = () => { if (trabajando) return; preparando = false; document.removeEventListener("keydown", tecla, true); f.remove(); };
    const tecla = e => { if (e.key === "Escape") { e.preventDefault(); cerrar(); } };
    document.addEventListener("keydown", tecla, true); no.onclick = cerrar;
    const revisar = async () => {
      const [e, d] = await Promise.all([inv("streaming_estado"), inv("puente_diagnostico").catch(() => ({ firewall: true }))]);
      return [
        { t: "Dejar entrar al celular en el Firewall de Windows", ok: d.firewall, hacer: () => inv("puente_permitir_firewall") },
        ...(d.red_publica ? [{ t: "Poner tu Wi-Fi como red «Privada»", ok: false, casa: 1, hacer: () => inv("puente_red_privada") }] : []),
        { t: "Instalar Sunshine (gratis, envía la imagen al celular)", ok: e.instalado, hacer: () => inv("streaming_instalar") },
        { t: "Encender Sunshine", ok: e.corriendo, hacer: () => inv("streaming_arrancar") },
        { t: "Conectar REX con Sunshine", ok: e.cuenta, cuenta: 1, hacer: () => inv("streaming_crear_cuenta") },
        { t: "Poner tus juegos en la lista del celular", ok: null, opcional: 1, hacer: () => inv("streaming_sincronizar") },
        ...(e.instalado && e.mandos ? [] : [{ t: "Mandos: que el control del celular sirva en el PC", ok: null, opcional: 1, hacer: () => inv("streaming_instalar_mandos") }]),
      ];
    };
    let pasos = [];
    const pinta = () => {
      lista.innerHTML = pasos.map(p => `<li>${p.en ? "⏳" : p.ok ? "✅" : p.error ? (p.opcional ? "⚠️" : "❌") : "▫️"} ${esc(p.t)}${p.casa && !p.ok ? `<br><label><input type="checkbox" class="casa" ${casa ? "checked" : ""}> Sí, estoy en el Wi-Fi de mi casa</label>` : ""}${p.error ? `<br><small>${esc(p.error)}</small>` : ""}</li>`).join("");
      const c = lista.querySelector(".casa"); if (c) c.onchange = () => (casa = c.checked);
    };
    const faltan = () => pasos.some(p => !p.ok && !p.opcional && !(p.casa && !casa));
    const listo = () => {
      info.textContent = "✅ El PC está listo. Sigue en tu celular: REX › «Jugar aquí» te lleva paso a paso. Cuando Moonlight muestre 4 números, REX te los pide en esta pantalla.";
      si.hidden = true; pausaML = 0; pintarAjustes?.();
    };
    try { pasos = await revisar(); } catch (e) { info.textContent = String(e); return; }
    pinta();
    if (!faltan()) { listo(); si.hidden = false; si.textContent = "Actualizar mis juegos"; }
    else { info.textContent = "REX hace lo que falta. Windows puede pedirte permiso varias veces: di que sí."; si.hidden = false; }
    si.focus();
    si.onclick = async () => {
      trabajando = true; si.disabled = no.disabled = true;
      for (const p of pasos) {
        if (p.ok || (p.casa && !casa)) continue;
        p.en = true; p.error = ""; pinta();
        try {
          if (p.cuenta && $(".u").value) await inv("streaming_usar_cuenta", { usuario: $(".u").value, clave: $(".c").value });
          else await p.hacer();
          p.ok = true;
        } catch (e) {
          p.error = String(e);
          if (p.cuenta && /ya tiene una cuenta/.test(p.error)) { cta.hidden = false; cta.style.display = "grid"; p.error = "Escribe tu cuenta abajo y toca «Seguir»."; }
        }
        p.en = false; pinta();
        if (p.error && !p.opcional) break; // lo siguiente depende de este paso
      }
      $(".c").value = ""; trabajando = false; si.disabled = no.disabled = false;
      if (faltan()) { info.textContent = "Falta un paso. Corrígelo y toca «Seguir»."; si.textContent = "Seguir"; } else { cta.style.display = "none"; listo(); no.textContent = "Listo"; }
    };
  }
  let pintarAjustes = null;
  window.__TAURI__?.event?.listen("puente-pide-preparar", preparar);
  // El celular está en el paso del PIN: se mira más seguido durante 5 minutos, aunque REX esté minimizado.
  window.__TAURI__?.event?.listen("puente-espera-pin", () => { pausaML = 0; esperaPin = Date.now() + 300000; });
  let esperaPin = 0;

  // Moonlight esperando el PIN: REX lo pide solo, en cualquier pantalla. Antes solo se veía en
  // Ajustes › Teléfono, y desde la app del celular había que salir de Moonlight: Moonlight dejaba
  // de esperar, Sunshine «aceptaba» y luego fallaba, y al reintentar el PIN ya no entraba.
  const vistos = new Set();
  let abiertoML = false, pausaML = 0;
  function pedirPinML(p) {
    return new Promise(listo => {
      const f = document.createElement("div");
      f.className = "rxd-fondo"; f.setAttribute("data-no-traducir", "");
      f.innerHTML = `<div class="rxd-caja" role="dialog" aria-modal="true" aria-labelledby="rextMLt">
        <h3 id="rextMLt">📱 Moonlight en «${esc(p.nombre || "un celular")}» quiere jugar</h3>
        <p>Escribe aquí los 4 números que muestra Moonlight${p.ip ? ` (${esc(p.ip)})` : ""}. No salgas de Moonlight en el celular.\nEsto deja a ese celular ver y controlar este PC mientras juega.</p>
        <input class="rextPinG" inputmode="numeric" maxlength="4" autocomplete="off" placeholder="0000" aria-label="PIN de Moonlight"
          style="font:700 26px/1 ui-monospace,Consolas,monospace;letter-spacing:.4em;width:7.5em;text-align:center;padding:8px 10px;border-radius:12px">
        <p class="rextMsgG" aria-live="polite"></p>
        <div class="rxd-bot"><button class="no">No dejar</button><button class="si">Emparejar</button></div></div>`;
      const i = f.querySelector("input"), msg = f.querySelector(".rextMsgG"), si = f.querySelector(".si"), no = f.querySelector(".no");
      let fin = false;
      const cerrar = () => { fin = true; document.removeEventListener("keydown", tecla, true); f.remove(); listo(); };
      const enviar = async () => {
        const pin = i.value.replace(/\D/g, "");
        if (pin.length !== 4) { msg.textContent = "Son 4 números."; return i.focus(); }
        si.disabled = i.disabled = true; msg.textContent = "Emparejando…";
        try { msg.textContent = "✅ " + await inv("streaming_pin_pc", { pin, pedido: p.id }); setTimeout(cerrar, 1800); }
        catch (x) { msg.textContent = "⚠️ " + String(x); si.hidden = true; no.textContent = "Cerrar"; }
      };
      const tecla = e => { if (e.key === "Escape") { e.preventDefault(); no.click(); } };
      i.addEventListener("input", () => { i.value = i.value.replace(/\D/g, "").slice(0, 4); if (i.value.length === 4) enviar(); });
      i.addEventListener("keydown", e => { if (e.key === "Enter") enviar(); });
      si.onclick = enviar;
      // «No dejar» avisa a Moonlight al momento (si no, se queda esperando 5 minutos).
      no.onclick = () => { if (!si.hidden && !si.disabled) inv("streaming_cancelar_pin", { pedido: p.id }).catch(() => {}); cerrar(); };
      document.addEventListener("keydown", tecla, true);
      document.body.appendChild(f); i.focus();
      // Si Moonlight se cancela o caduca, la ventana se va sola.
      const t = setInterval(async () => {
        if (fin) return clearInterval(t);
        if (si.disabled || si.hidden) return;
        try { const l = await inv("streaming_pendientes"); if (l && !l.some(x => x.id === p.id)) { clearInterval(t); cerrar(); } } catch {}
      }, 3000);
    });
  }
  if (window.__TAURI__) setInterval(async () => {
    if (abiertoML || (document.hidden && Date.now() > esperaPin) || Date.now() < pausaML) return;
    const enPantalla = document.querySelector("#rextPend");
    if (enPantalla && enPantalla.offsetParent) return; // Ajustes › Teléfono ya lo muestra
    let l;
    try { l = await inv("streaming_pendientes"); } catch { pausaML = Date.now() + (Date.now() < esperaPin ? 3000 : 60000); return; } // sin Sunshine o sin cuenta
    if (!l) { pausaML = Date.now() + 600000; return; } // Sunshine viejo: no sabe listarlos
    const p = [...l].reverse().find(x => !vistos.has(x.id));
    if (!p) return;
    vistos.add(p.id); abiertoML = true;
    try { await pedirPinML(p); } finally { abiertoML = false; }
  }, 3000);

  // El teléfono no pierde la conexión al reiniciar REX: si el puente estaba encendido, se enciende solo.
  if (window.__TAURI__ && localStorage.getItem("rex.puente") === "1")
    setTimeout(() => inv("puente_encender").catch(e => window.RexAyuda?.anotar("Puente del teléfono: " + e)), 3000);

  // Antes la casilla se guardaba aquí; ahora la guarda REX (mando.rs). Pasa la vieja una vez.
  if (window.__TAURI__ && localStorage.getItem("rex.mandoCel") === "1") inv("mando_permitir", { si: true }).then(() => localStorage.removeItem("rex.mandoCel")).catch(() => {});

  window.RexTelefono = { montar, enviar, preparar };
})();
