// REX móvil · jugar aquí lo que corre en el PC (Sunshine envía la imagen, Moonlight la muestra).
// Un asistente que mira qué falta y solo muestra ese paso, y «Comprobar y arreglar» para cuando algo falla.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX, { $, esc, aviso, hoja, invoke, TAURI, EN_IOS } = R;
  const inv = (c, a) => TAURI ? TAURI.core.invoke(c, a) : Promise.reject("solo en la app");
  const ANDROID = !!TAURI && !EN_IOS;
  // Lo que REX recuerda de cada PC: quién es en Moonlight, cómo despertarlo y si este teléfono ya está emparejado.
  const clave = () => "rex.ver." + (R.pc()?.nombre || "");
  const datos = () => { try { return JSON.parse(localStorage.getItem(clave())) || {}; } catch { return {}; } };
  const anotar = d => localStorage.setItem(clave(), JSON.stringify({ ...datos(), ...d }));

  async function revisar() {
    let s;
    try { s = await invoke("streaming_revisar", {}, { tiempo: 15000 }); }
    catch (e) { if (!/desconocido|no se puede pedir/i.test(String(e))) throw e; s = await invoke("streaming_estado", {}, { tiempo: 8000 }); } // REX del PC más viejo
    const d = {};
    for (const [k, v] of [["uuid", s.uuid], ["mac", s.mac], ["escritorio", s.escritorio]]) if (v) d[k] = v;
    anotar(d);
    return s;
  }
  const hayMoonlight = async () => ANDROID ? inv("app_instalada", { paquete: "com.limelight" }).catch(() => true) : localStorage.getItem("rex.tengo.moonlight") === "1";

  /* ---------------- abrir la imagen ---------------- */
  async function abrirImagen() {
    const d = datos();
    if (!ANDROID || !d.uuid) return R.abrirMoonlight();
    // La primera vez Moonlight aún no tiene la lista de este PC: se abre la lista y se elige «Desktop» a mano.
    const directo = d.visto && d.escritorio;
    try {
      if (await inv("moonlight_directo", { uuid: d.uuid, app: directo ? d.escritorio : null })) { if (!d.visto) anotar({ visto: true }); return; }
    } catch (e) { console.warn(e); }
    R.abrirMoonlight();
  }
  async function empezar(j, conBotones) {
    if (j) {
      aviso(`Abriendo «${j.nombre}» en el PC…`);
      try { await invoke("juego_lanzar", { id: j.id }, { tiempo: 60000 }); } catch (e) { return aviso(String(e), true); }
    }
    if (conBotones) R.jugarConMando(abrirImagen); else abrirImagen();
  }
  function listo(j) {
    const d = datos();
    hoja(`<h2>${j ? esc(j.nombre) : "📺 Jugar aquí"}</h2>
      <p class="ayuda">${d.visto ? "" : "La primera vez Moonlight muestra una lista: toca <b>Desktop</b>. Después REX entra directo. "}Mejor con Wi-Fi de 5 GHz y el PC por cable.</p>
      <button class="b primario ancho" data-a="ver">▶ Jugar (mando o tocar la pantalla)</button>
      ${ANDROID ? '<button class="b ancho" data-a="botones">🎮 Jugar con botones en la pantalla</button>' : ""}
      <button class="b ancho" data-a="comprobar">🩺 ¿No se ve? Comprobar y arreglar</button>
      <button class="b ancho" data-a="wifi">📶 Medir mi Wi-Fi</button>`, a => a === "wifi" ? medirWifi() : a === "comprobar" ? comprobar() : empezar(j, a === "botones"));
  }

  /* ---------------- asistente: solo el paso que falta ---------------- */
  // Ventana propia que se repinta sola (hoja() se cierra con cada toque).
  function ventana(alTocar) {
    const d = document.createElement("dialog"); d.className = "hoja";
    d.innerHTML = '<div class="tarjeta"><div class="cuerpo" aria-live="polite"></div><button class="b ancho" data-a="cerrar">Cerrar</button></div>';
    document.body.appendChild(d); d.showModal();
    const cuerpo = d.querySelector(".cuerpo"); let antes = "";
    d.onclick = e => { const b = e.target.closest("[data-a]"); if (e.target === d || b?.dataset.a === "cerrar") return d.close(); if (b) alTocar(b.dataset.a, b); };
    d.onclose = () => d.remove();
    return { d, pinta: h => { if (h !== antes) { antes = h; cuerpo.innerHTML = h; } }, abierta: () => d.isConnected };
  }
  const PASOS = ["El PC", "Moonlight", "El PIN"];
  const cabeza = n => `<h2>📺 Jugar aquí</h2><div class="pasosver">${PASOS.map((t, i) => `<span class="${i < n ? "ok" : i === n ? "ya" : ""}">${i < n ? "✓" : i + 1} ${t}</span>`).join("")}</div>`;
  async function jugar(j) {
    if (!R.hayPC()) return R.mostrarConectar();
    let s, telefonos = null, pedido = "", fallos = 0;
    const v = ventana(async (a, b) => {
      b.disabled = true;
      try {
        if (a === "preparar") { await invoke("streaming_pedir_preparar"); pedido = "preparar"; aviso("Mira la pantalla de tu PC"); }
        if (a === "instalar") R.abrirMoonlight();
        if (a === "tengo") localStorage.setItem("rex.tengo.moonlight", "1");
        if (a === "moonlight") { await invoke("streaming_espera_pin").catch(() => {}); pedido = "pin"; ANDROID && datos().uuid ? abrirImagenLista() : R.abrirMoonlight(); }
        if (a === "ya") anotar({ emparejado: true });
        if (a === "comprobar") { v.d.close(); return comprobar(); }
      } catch (e) { aviso(String(e), true); }
      b.disabled = false; mirar();
    });
    // Sin emparejar, el enlace directo de Moonlight daría error: se abre su pantalla normal.
    const abrirImagenLista = () => R.abrirMoonlight();
    v.pinta(cabeza(0) + '<p class="ayuda">Mirando tu PC…</p>');
    let mirando = false;
    const mirar = async () => {
      if (mirando || !v.abierta() || document.hidden) return;
      mirando = true;
      try {
        s = await revisar(); fallos = 0;
        if (!v.abierta()) return;
        if (!s.cuenta) return v.pinta(cabeza(0) + `<p>${esc(s.mensaje || "Falta preparar tu PC.")}</p>
          ${pedido === "preparar" ? "<p>👀 <b>Mira la pantalla del PC</b> y toca «Dejar todo listo». Esta pantalla sigue sola cuando termine.</p>" : '<p class="ayuda">REX lo hace casi todo: instala Sunshine (gratis) y lo conecta. Windows te pedirá permiso en el PC.</p>'}
          <button class="b ${pedido === "preparar" ? "" : "primario"} ancho" data-a="preparar">🛠 ${pedido === "preparar" ? "Mostrarlo otra vez en el PC" : "Preparar mi PC"}</button>`);
        if (!await hayMoonlight()) return v.pinta(cabeza(1) + `<p class="ayuda"><b>Moonlight</b> es la app que muestra la imagen del PC. Es gratis. Instálala y vuelve a REX.</p>
          <button class="b primario ancho" data-a="instalar">⬇ Instalar Moonlight</button>${ANDROID ? "" : '<button class="b ancho" data-a="tengo">Ya la tengo</button>'}`);
        const n = (s.telefonos || []).length;
        if (telefonos === null) telefonos = n;
        if (pedido === "pin" && n > telefonos) { anotar({ emparejado: true }); aviso("✓ Emparejado"); }
        if (n && datos().emparejado) { v.d.close(); return listo(j); }
        const ip = esc(new URL(R.pc().base).hostname);
        v.pinta(cabeza(2) + `<p>Se hace <b>una sola vez</b>:</p><ol class="pasospin">
          <li>Toca el botón y, en Moonlight, toca tu PC (<b>${esc(R.pc().nombre)}</b>).</li>
          <li>Salen <b>4 números</b>. No salgas de Moonlight: si sales, cambian.</li>
          <li>Escríbelos <b>en el PC</b>: REX te los pide solo en la pantalla.</li></ol>
          <button class="b primario ancho" data-a="moonlight">Abrir Moonlight</button>
          ${n ? '<button class="b ancho" data-a="ya">Este teléfono ya está emparejado</button>' : ""}
          <p class="ayuda">¿No sale tu PC en Moonlight? Toca <b>＋</b> y escribe <b class="ip">${ip}</b>. ¿El PC no pide los números? Toca tu PC en Moonlight otra vez.</p>`);
      } catch (e) {
        if (++fallos >= 2 && v.abierta()) v.pinta(cabeza(0) + `<p>${esc(e)}</p><button class="b primario ancho" data-a="comprobar">🩺 Comprobar y arreglar</button>`);
      } finally { mirando = false; }
    };
    mirar();
    const t = setInterval(() => v.abierta() ? mirar() : clearInterval(t), 3000);
    const vuelve = () => v.abierta() ? mirar() : document.removeEventListener("visibilitychange", vuelve);
    document.addEventListener("visibilitychange", vuelve);
  }

  /* ---------------- comprobar y arreglar ---------------- */
  const espera = ms => new Promise(r => setTimeout(r, ms));
  async function comprobar() {
    if (!R.hayPC()) return R.mostrarConectar();
    let filas = [], fin = false;
    const v = ventana(async (a, b) => {
      if (a === "otra") return revisarTodo();
      if (a === "jugar") { v.d.close(); return jugar(); }
      if (a === "wifi") { v.d.close(); return medirWifi(); }
      if (a === "emparejar") { v.d.close(); return R.mostrarConectar(); }
      if (a === "moonlight") return R.abrirMoonlight();
      if (a === "fuera") { v.d.close(); return R.desconectarPC(); }
      if (a === "olvidar") { anotar({ emparejado: false, visto: false }); v.d.close(); return jugar(); }
      b.disabled = true;
      try {
        if (a === "pc") { await invoke("streaming_pedir_preparar"); aviso("Mira la pantalla de tu PC y toca «Dejar todo listo»"); }
        if (a === "despertar") {
          await inv("despertar_pc", { mac: datos().mac }); b.textContent = "Despertando…";
          for (let i = 0; i < 12 && v.abierta(); i++) { await espera(3000); if (await vivo()) return revisarTodo(); }
          aviso("El PC no despertó. Enciéndelo con su botón.", true);
        }
      } catch (e) { aviso(String(e), true); }
      b.disabled = false;
    });
    const boton = (a, t) => `<button class="b" data-a="${a}">${t}</button>`;
    const pinta = () => v.pinta(`<h2>🩺 Comprobar y arreglar</h2><p class="ayuda">${esc(R.pc()?.nombre || "PC")} · ${esc((R.pc()?.base || "").replace("http://", ""))}</p>
      ${filas.map(f => `<div class="revisa"><span>${f.ok === true ? "✅" : f.ok === false ? "❌" : "⚠️"}</span><div><b>${f.t}</b>${f.d ? `<p class="ayuda">${f.d}</p>` : ""}${f.b || ""}</div></div>`).join("")}
      ${fin ? `<div class="dos">${boton("otra", "↻ Probar otra vez")}${filas.some(f => f.ok === false) ? "" : boton("jugar", "📺 Jugar aquí")}</div>${boton("wifi", "📶 Medir mi Wi-Fi")}${R.EN_APK ? boton("fuera", "🔌 Desconectar del PC") : ""}` : '<p class="ayuda">Comprobando…</p>'}`);
    const fila = (ok, t, d, b) => { filas.push({ ok, t, d: ok === true ? "" : d, b: ok === true ? "" : b }); pinta(); return ok; };
    const vivo = () => R.pedir("/api/hola", undefined, { tiempo: 3000 }).catch(() => null);
    const camino = () => TAURI ? inv("camino_al_pc", { host: new URL(R.pc().base).hostname }).catch(() => null) : Promise.resolve(null);
    async function revisarTodo() {
      filas = []; fin = false; pinta();
      await pasos().catch(e => fila(false, "Algo falló al comprobar", esc(e)));
      fin = true; if (v.abierta()) pinta();
    }
    async function pasos() {
      let c = await camino(), hola = await vivo();
      // Si el PC contesta, hay red aunque no se vea la IP (VPN, zona Wi-Fi del propio teléfono).
      if (!fila(!!hola || c?.rex === "cerrado" || (c ? !!c.mi_ip : navigator.onLine), "El teléfono está en un Wi-Fi", "Activa el Wi-Fi y conéctate al de tu casa. Con datos móviles no funciona.")) return;
      // El router pudo darle otra dirección al PC: se busca antes de culpar a nadie.
      if (!hola && TAURI && await R.reencontrarPC()) { hola = await vivo(); c = await camino(); }
      if (!hola) {
        if (c?.rex === "cerrado") return fila(false, "El PC está encendido, pero REX no contesta", "En el PC abre REX y enciende el teléfono en Celular.");
        if (c && !c.misma_red) return fila(false, "El teléfono y el PC están en redes distintas", `El teléfono está en ${esc(c.mi_ip)} y el PC en ${esc(new URL(R.pc().base).hostname)}. Conéctalos al mismo Wi-Fi (no el de invitados). Si el PC cambió de red, empareja otra vez.`, boton("emparejar", "Buscar mi PC"));
        return fila(false, "El PC no contesta", "Puede estar apagado o dormido, o Windows lo está bloqueando. Enciéndelo y abre REX. Si ya está encendido: en el PC, REX › Celular › «Dejar este PC listo» arregla el Firewall y la red.", datos().mac && TAURI ? boton("despertar", "⏰ Despertar el PC") : "");
      }
      fila(true, `REX del PC contesta (versión ${esc(hola.version || "?")})`);
      const ms = [];
      for (let i = 0; i < 5; i++) { const t = performance.now(); if (await vivo()) ms.push(performance.now() - t); }
      const medio = ms.sort((a, b) => a - b)[ms.length >> 1] || 999;
      fila(ms.length < 5 ? null : medio < 60 ? true : null, medio < 60 && ms.length === 5 ? `Wi-Fi rápido (${Math.round(medio)} ms)` : `Wi-Fi lento o con cortes (${Math.round(medio)} ms)`, "La imagen puede ir a tirones. Acércate al router, usa el Wi-Fi de 5 GHz y conecta el PC por cable si puedes.");
      try { await R.pedir("/api/boleto", {}, { tiempo: 5000 }); fila(true, "El PC reconoce este teléfono"); }
      catch (e) { if (e === "sin permiso") return v.d.close(); return fila(false, "El PC no reconoce este teléfono", "Hay que emparejar otra vez con el PIN de 6 números (cambia cada 5 minutos; en el PC puedes tocar «Otro PIN»).", boton("emparejar", "Emparejar")); }
      const s = await revisar(), arreglar = boton("pc", "🛠 Arreglar en el PC");
      if (s.red_publica) fila(null, "Windows tiene tu Wi-Fi como red «Pública»", "Puede bloquear al teléfono. Si es tu casa, cámbiala a Privada.", arreglar);
      if (!fila(!!s.cuenta, s.cuenta ? "Sunshine está listo en el PC" : esc(s.mensaje || "Falta Sunshine en el PC"), "Es el programa que envía la imagen. REX lo instala, lo enciende y lo conecta.", arreglar)) return;
      if (c && !fila(c.sunshine === "abierto", "La imagen del PC llega al teléfono", "Sunshine está encendido, pero el teléfono no lo alcanza: algo lo bloquea en el PC (Firewall, antivirus o VPN). Permite «Sunshine» en redes privadas o apaga la VPN para probar.")) return;
      if (!fila(await hayMoonlight() ? true : null, "Moonlight está en el teléfono", "Es la app que muestra la imagen.", boton("moonlight", "Instalar"))) return;
      const par = !!(s.telefonos || []).length && datos().emparejado;
      fila(par ? true : null, par ? "Moonlight está emparejado con el PC" : "Falta emparejar Moonlight con el PC", "Son 4 números, una sola vez.", boton("jugar", "Emparejar"));
      if (par) fila(null, "¿Moonlight muestra un candado o un error?", "Empareja otra vez: REX te lleva paso a paso.", boton("olvidar", "Emparejar otra vez"));
    }
    revisarTodo();
  }
  /* ---------------- ¿qué calidad aguanta el Wi-Fi? ---------------- */
  // Lo que pide Moonlight según la calidad. Se cuenta con la mitad de lo medido: el Wi-Fi sube y baja.
  const NIVELES = [["720p a 30 FPS", 5], ["720p a 60 FPS", 10], ["1080p a 60 FPS", 20], ["1440p a 60 FPS", 40]];
  function consejo({ mbps, temblor, perdidos }) {
    let n = NIVELES.length - 1; while (n >= 0 && mbps / 2 < NIVELES[n][1]) n--;
    const salta = temblor > 15 || perdidos > 1;
    return { n: salta ? n - 1 : n, salta };
  }
  async function medirWifi() {
    if (!R.hayPC()) return R.mostrarConectar();
    const corte = new AbortController(), v = ventana(a => { v.d.close(); a === "otra" ? medirWifi() : jugar(); });
    v.d.addEventListener("close", () => corte.abort());
    const pinta = (p, t) => v.pinta(`<h2>📶 Medir mi Wi-Fi</h2><p>${t}</p><progress max="100" value="${p}" style="width:100%"></progress><p class="ayuda">Ponte donde sueles jugar. Son unos 8 segundos.</p>`);
    try {
      const ms = []; let perdidos = 0;
      for (let i = 0; i < 20 && v.abierta(); i++) { pinta(i * 2, "Midiendo cuánto tarda en contestar…"); const t = performance.now(); try { await R.pedir("/api/hola", undefined, { tiempo: 1500 }); ms.push(performance.now() - t); } catch { if (++perdidos > 4) throw "El PC no contesta bien. Usa «Comprobar y arreglar»."; } }
      if (!v.abierta()) return;
      const orden = [...ms].sort((a, b) => a - b), medio = orden[orden.length >> 1], temblor = ms.slice(1).reduce((a, x, i) => a + Math.abs(x - ms[i]), 0) / Math.max(1, ms.length - 1);
      const r = await fetch(R.pc().base + "/api/medir", { headers: { Authorization: "Bearer " + R.pc().llave }, signal: corte.signal, cache: "no-store" });
      if (r.status === 404) throw "El REX de tu PC es más viejo y no sabe medir. Actualízalo.";
      if (!r.ok || !r.body) throw "El PC no dejó hacer la prueba. Empareja otra vez.";
      const lee = r.body.getReader(), t0 = performance.now(); let total = 0, desde = 0, ya = 0;
      for (;;) {
        const { done, value } = await lee.read(); const t = performance.now() - t0; if (done) break;
        if (t < 800) desde = t; else ya += value.length; // el primer tramo no cuenta: la conexión todavía está acelerando
        total += value.length; pinta(40 + Math.min(58, t / 5000 * 58), "Midiendo la velocidad…"); if (t > 5000) break;
      }
      const dura = performance.now() - t0; lee.cancel().catch(() => {});
      const mbps = ya > 0 && dura - desde > 300 ? ya * 8 / (dura - desde) / 1000 : total * 8 / dura / 1000, d = { mbps, ms: medio, temblor, perdidos }, c = consejo(d);
      invoke("wifi_medido", d).catch(() => {});
      v.pinta(`<h2>📶 Tu Wi-Fi</h2><div class="revisa"><span>${c.n >= 2 ? "✅" : c.n >= 0 ? "⚠️" : "❌"}</span><div><b>${Math.round(mbps)} Mbps, ${Math.round(medio)} ms</b><p class="ayuda">${c.n < 0 ? "Está muy justo para jugar lo del PC." : `En Moonlight pon <b>${NIVELES[c.n][0]}</b> y <b>${NIVELES[c.n][1]} Mbps</b>.`}${c.salta ? " La señal va a saltos, por eso te digo un escalón más bajo." : ""}</p></div></div>
        <p class="ayuda">${c.n >= 3 ? "Va sobrado." : "Para mejorar: acércate al router, usa el Wi-Fi de 5 GHz y conecta el PC por cable."} En Moonlight se cambia en la rueda de Ajustes, arriba.</p><div class="dos"><button class="b" data-a="otra">↻ Medir otra vez</button><button class="b primario" data-a="jugar">📺 Jugar aquí</button></div>`);
    } catch (e) { if (v.abierta()) { v.d.close(); aviso(String(e?.message || e), true); } }
  }
  window.REX_VER = { medirWifi, consejo, jugar, comprobar, revisar };
})();
