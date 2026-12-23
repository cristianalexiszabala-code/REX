// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// La Sala (v0.40): cosas para hacer con tus juegos. Aquí vive la página y cinco actividades: ruleta, plan de
// pendientes, elegir (a solas o entre dos), lista de mejores y el diario «¿Cómo te fue?».
// Otro módulo suma la suya con RexSala.sumar({ id, grupo, nombre, texto, icono, vivo(), montar(el), salir() }).
// Todo se guarda por perfil en localStorage («rex.sala.<perfil>»). Los premios son del módulo de la casita (RexPremios).
/* global JUEGOS, jugando */
(function (root) {
  "use strict";
  const T = root.__TAURI__, $ = (s, e = document) => e.querySelector(s), $$ = (s, e = document) => [...e.querySelectorAll(s)];
  const inv = (c, a) => T ? (root.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración: abre REX en el PC.");
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const tr = s => root.RexIdioma?.t ? root.RexIdioma.t(s) : s;
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []);
  const juego = id => juegos().find(j => j.id === id);
  const lengua = () => document.documentElement.lang || "es";
  const sinAnim = () => document.documentElement.dataset.rxMov === "no";
  const mezclar = l => { l = l.slice(); for (let i = l.length - 1; i > 0; i--) { const k = Math.floor(Math.random() * (i + 1)); [l[i], l[k]] = [l[k], l[i]]; } return l; };
  const horas = m => m < 60 ? `${Math.round(m)} min` : `${Math.floor(m / 60)} h${Math.round(m % 60) ? ` ${Math.round(m % 60)} min` : ""}`;
  const dia = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

  /* ---------- lo guardado, por perfil ---------- */
  const clave = () => "rex.sala." + (root.REX_APP?.perfil?.id || "sin");
  function leer(campo, defecto) { try { const d = JSON.parse(localStorage.getItem(clave()) || "{}"); return d[campo] ?? defecto; } catch (e) { return defecto; } }
  function poner(campo, valor) {
    let d; try { d = JSON.parse(localStorage.getItem(clave()) || "{}"); } catch (e) { d = {}; }
    d[campo] = valor;
    try { localStorage.setItem(clave(), JSON.stringify(d)); } catch (e) { root.aviso?.("No se pudo guardar: el espacio de REX está lleno.", "var(--bad)"); }
  }
  // Premio como mucho una vez al día por actividad. Sin la casita instalada no pasa nada.
  function premio(cual, huellas, motivo) {
    root.RexPremios?.evento?.(cual, 1); evento("actividad", { cual });
    const p = leer("premios", {}), hoy = dia();
    if (p[cual] === hoy) return;
    p[cual] = hoy; poner("premios", p);
    root.RexPremios?.dar?.({ huellas, motivo });
  }

  /* ---------- piezas ---------- */
  const iniciales = n => String(n || "?").trim().split(/\s+/).slice(0, 2).map(w => w[0]).join("").toUpperCase();
  const cara = (j, extra = "") => `<i class="rs-tapa ${extra}" style="${esc(root.tapa(j))}">${j.portada ? "" : esc(iniciales(j.nombre))}</i>`;
  const vacio = (texto, boton) => `<div class="tarjeta rs-vacio"><p>${texto}</p>${boton ? `<button class="boton" data-ir-a="biblioteca">${boton}</button>` : ""}</div>`;
  function pocos(el, n) {
    if (juegos().length >= n) return false;
    el.innerHTML = vacio(n === 1 ? "Agrega un juego y vuelve: esto se hace con los tuyos." : `Para esto hacen falta al menos ${n} juegos en tu biblioteca. Tienes ${juegos().length}.`, "Ir a Juegos");
    $("[data-ir-a]", el).onclick = () => root.ir("biblioteca"); return true;
  }
  const chips = (l, on, dato) => l.map(([k, n]) => `<button class="chip ${k === on ? "on" : ""}" aria-pressed="${k === on}" data-${dato}="${k}">${n}</button>`).join("");
  // Ventana para escoger un juego de la biblioteca.
  function escoger(titulo, lista = juegos()) {
    return new Promise(ok => {
      const c = document.createElement("div"); c.className = "rs-capa"; c.setAttribute("role", "dialog"); c.setAttribute("aria-modal", "true"); c.setAttribute("aria-label", titulo);
      c.innerHTML = `<div class="rs-caja"><h2>${esc(titulo)}</h2><input class="entrada" type="search" placeholder="Buscar un juego…"><div class="rs-lista"></div><div class="botones"><button class="boton sec" data-no>Cancelar</button></div></div>`;
      const antes = document.activeElement, fin = v => { c.remove(); document.removeEventListener("keydown", tecla, true); antes?.focus?.(); ok(v); };
      const tecla = e => { if (e.key === "Escape") { e.stopPropagation(); fin(null); } };
      const pinta = () => { const q = $("input", c).value.trim().toLowerCase();
        $(".rs-lista", c).innerHTML = lista.filter(j => j.nombre.toLowerCase().includes(q)).map(j => `<button data-id="${esc(j.id)}">${cara(j)}<span data-no-traducir>${esc(j.nombre)}</span></button>`).join("") || "<p>No hay ninguno con ese nombre.</p>"; };
      $("input", c).oninput = pinta; document.addEventListener("keydown", tecla, true);
      c.onclick = e => { const b = e.target.closest("[data-id]"); if (b) fin(juego(b.dataset.id)); else if (e.target === c || e.target.closest("[data-no]")) fin(null); };
      document.body.append(c); pinta(); $("input", c).focus();
    });
  }
  // Dibuja la portada de un juego en un lienzo, recortada para llenar el hueco.
  const imagen = url => new Promise(ok => { const i = new Image(); if (!/^data:/.test(url)) i.crossOrigin = "anonymous"; i.onload = () => ok(i); i.onerror = () => ok(null); i.src = url; });
  async function dibujarPortada(g, j, x, y, w, h, r = 12) {
    g.save(); g.beginPath(); g.roundRect(x, y, w, h, r); g.clip();
    const i = j.portada ? await imagen(j.portada) : null;
    if (i) { const e = Math.max(w / i.width, h / i.height); g.drawImage(i, x + (w - i.width * e) / 2, y + (h - i.height * e) / 2, i.width * e, i.height * e); }
    else {
      const c = (root.tapa(j).match(/#[0-9a-f]{3,8}|rgba?\([^)]*\)|hsla?\([^)]*\)/gi) || ["#6b4bff", "#2a1a55"]), d = g.createLinearGradient(x, y, x + w, y + h);
      d.addColorStop(0, c[0]); d.addColorStop(1, c[c.length - 1]); g.fillStyle = d; g.fillRect(x, y, w, h);
      g.fillStyle = "#fff"; g.font = `800 ${w * .34}px "Segoe UI",system-ui,sans-serif`; g.textAlign = "center"; g.textBaseline = "middle"; g.fillText(iniciales(j.nombre), x + w / 2, y + h / 2);
    }
    g.restore();
  }
  async function guardarImagen(lienzo, nombre) {
    const datos = lienzo.toDataURL("image/png"), limpio = nombre.replace(/[\\/:*?"<>|]+/g, " ").trim() + ".png";
    try {
      if (T) { const ruta = await T.dialog.save({ defaultPath: limpio, filters: [{ name: "Imagen", extensions: ["png"] }] }); if (!ruta) return false; await inv("imagen_guardar", { ruta, datos }); }
      else { const a = document.createElement("a"); a.href = datos; a.download = limpio; a.click(); }
      root.aviso("Imagen guardada.", "var(--ok)"); return true;
    } catch (e) { root.aviso(String(e), "var(--bad)"); return false; }
  }
  const estado = j => j.progreso || "";
  async function terminar(j) { // marca el juego como terminado, igual que el botón de su ficha
    if (estado(j) === "terminado") return;
    try { Object.assign(j, await inv("biblioteca_editar", { id: j.id, progreso: "terminado" })); root.pintarBiblioteca?.(); root.RexVivos?.confeti(); evento("juego-terminado", { juego: j }); }
    catch (e) { root.aviso(String(e), "var(--bad)"); }
  }

  /* ---------- la página ---------- */
  const ACT = [], GRUPOS = [["elegir", "¿A qué juego?"], ["jugar", "Un rato de juego"], ["tuyo", "Lo tuyo"]];
  let dentro = null, pedida = null;
  function sumar(a) { ACT.push(a); }
  function pintar() { if (pedida) { const p = pedida; pedida = null; return abrir(...p); } const a = dentro; dentro = null; a?.salir?.(); portada(); }
  function portada() {
    const c = $("#salaCuerpo"); if (!c) return;
    c.innerHTML = GRUPOS.map(([g, n]) => { const l = ACT.filter(a => a.grupo === g && a.montar); return l.length ? `<h2 class="rs-grupo">${n}</h2><div class="rs-rejilla">${l.map(a => {
      const v = a.vivo?.() || ""; return `<button class="tarjeta flota rs-act" data-act="${a.id}"><span class="rs-ic"><svg viewBox="0 0 24 24"><path d="${a.icono}"/></svg></span><b>${a.nombre}</b><small>${a.texto}</small>${v ? `<em>${v}</em>` : ""}</button>`; }).join("")}</div>` : ""; }).join("");
    $$("[data-act]", c).forEach(b => (b.onclick = () => abrir(b.dataset.act)));
  }
  function abrir(id, dato) {
    const a = ACT.find(x => x.id === id), c = $("#salaCuerpo"); if (!a || !c) return;
    // El cambio de pantalla termina un momento después y llama a pintar(): la actividad se abre ahí.
    if (!$("#pag-sala").classList.contains("visible")) { pedida = [id, dato]; return root.ir("sala"); }
    dentro?.salir?.(); dentro = a;
    c.innerHTML = `<div class="rs-cab"><button class="boton sec" data-volver>← Sala</button><div><h2>${a.nombre}</h2><p class="ayuda">${a.texto}</p></div></div><div class="rs-act-cuerpo"></div>`;
    $("[data-volver]", c).onclick = () => { pintar(); $(`[data-act="${id}"]`)?.focus(); };
    $(".contenido").scrollTop = 0; a.montar($(".rs-act-cuerpo", c), dato);
  }

  // Al irse a otra página se apaga la actividad (relojes, teclas); al volver sale la portada.
  if ($("#pag-sala")) new MutationObserver(() => { if (dentro && !$("#pag-sala").classList.contains("visible")) { const a = dentro; dentro = null; a.salir?.(); } }).observe($("#pag-sala"), { attributes: true, attributeFilter: ["class"] });
  const repintar = id => { if (dentro?.id === id) abrir(id); }; // si se está viendo, se vuelve a montar

  /* ---------- 1. ruleta ---------- */
  const viejo = j => !j.ultima_vez || Date.now() / 1000 - j.ultima_vez > 30 * 86400;
  const FILTROS = [["todos", "Cualquiera", () => true], ["nuevos", "Sin estrenar", j => !j.ultima_vez && !j.minutos_jugados], ["pausa", "En pausa", j => estado(j) === "pausa"],
    ["olvidados", "Olvidados hace un mes", j => j.ultima_vez && viejo(j)], ["cortos", "Cortos", j => leer("cortos", []).includes(j.id)], ["plan", "De mi plan", j => plan().some(p => p.id === j.id)]];
  sumar({
    id: "ruleta", grupo: "elegir", nombre: "Ruleta de juegos", texto: "No sabes qué jugar: que lo decida la ruleta.",
    icono: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6L5.6 18.4",
    vivo: () => { const u = juego(leer("ruleta", [])[0]); return u ? `Lo último que salió: <span data-no-traducir>${esc(u.nombre)}</span>` : ""; },
    montar(el) {
      if (pocos(el, 2)) return;
      let filtro = "todos", conTerminados = false, girando = false;
      const bombo = () => juegos().filter(j => FILTROS.find(f => f[0] === filtro)[2](j) && (conTerminados || estado(j) !== "terminado"));
      el.innerHTML = `<div class="chips rs-chips" id="rsF"></div>
        <label class="rs-check"><input type="checkbox" id="rsT"> Incluir los que ya terminé</label>
        <div class="tarjeta rs-ruleta"><div class="rs-ventana"><div class="rs-cinta"></div><span class="rs-aguja"></span></div><div id="rsSale" aria-live="polite"></div>
        <div class="botones rs-centro"><button class="boton grande" id="rsGirar">Girar</button><button class="boton sec" id="rsCortos">Marcar mis juegos cortos</button></div></div>`;
      const cinta = $(".rs-cinta", el), sale = $("#rsSale", el), girarB = $("#rsGirar", el);
      const reposo = () => {
        const l = bombo(); $("#rsF", el).innerHTML = chips(FILTROS.map(f => [f[0], `${f[1]} <small>${juegos().filter(j => f[2](j) && (conTerminados || estado(j) !== "terminado")).length}</small>`]), filtro, "f");
        cinta.style.transition = "none"; cinta.style.transform = "translateX(0)";
        cinta.innerHTML = l.length ? Array.from({ length: Math.max(12, l.length) }, (_, i) => cara(l[i % l.length])).join("") : "";
        sale.innerHTML = l.length ? "" : `<p>${filtro === "cortos" ? "Aún no has marcado juegos cortos. Márcalos tú con el botón de abajo." : "No hay juegos en este grupo. Prueba con otro."}</p>`;
        girarB.disabled = !l.length;
      };
      const girar = () => {
        const l = bombo(); if (girando || !l.length) return; girando = true; girarB.disabled = true; sale.innerHTML = "";
        const g = l[Math.floor(Math.random() * l.length)], n = 44, donde = n - 6;
        const tira = []; while (tira.length < n) tira.push(...mezclar(l)); tira.length = n; tira[donde] = g;
        cinta.style.transition = "none"; cinta.style.transform = "translateX(0)"; cinta.innerHTML = tira.map(j => cara(j)).join("");
        const ficha = cinta.children[donde], medio = $(".rs-ventana", el).clientWidth / 2, al = ficha.offsetLeft + ficha.offsetWidth * (.25 + Math.random() * .5) - medio;
        const fin = () => {
          if (!girando || !ficha.isConnected) return; girando = false; girarB.disabled = false; girarB.textContent = "Girar otra vez"; ficha.classList.add("gana");
          poner("ruleta", [g.id, ...leer("ruleta", []).filter(x => x !== g.id)].slice(0, 5));
          const enPlan = plan().some(p => p.id === g.id);
          sale.innerHTML = `<h3>Te tocó <span data-no-traducir>${esc(g.nombre)}</span></h3><p>${g.ultima_vez ? `Llevas ${horas(g.minutos_jugados || 0)}.` : "Todavía no lo has estrenado."}</p><div class="botones rs-centro"><button class="boton" data-j>▶ Jugar</button><button class="boton sec" data-p ${enPlan ? "disabled" : ""}>${enPlan ? "Ya está en tu plan" : "Ponerlo en mi plan"}</button></div>`;
          $("[data-j]", sale).onclick = () => root.jugar(g.id); $("[data-p]", sale).onclick = e => { if (alPlan(g)) { e.target.disabled = true; e.target.textContent = "Ya está en tu plan"; } };
          root.RexVivos?.confeti(); premio("ruleta", 5, "Giraste la ruleta de juegos");
        };
        if (sinAnim()) { cinta.style.transform = `translateX(${-al}px)`; return fin(); }
        requestAnimationFrame(() => requestAnimationFrame(() => { cinta.style.transition = "transform 4.6s cubic-bezier(.08,.72,.12,1)"; cinta.style.transform = `translateX(${-al}px)`; setTimeout(fin, 4700); }));
      };
      el.onclick = e => { const b = e.target.closest("[data-f]"); if (b && !girando) { filtro = b.dataset.f; reposo(); } };
      $("#rsT", el).onchange = e => { if (girando) return void (e.target.checked = conTerminados); conTerminados = e.target.checked; reposo(); };
      girarB.onclick = girar;
      $("#rsCortos", el).onclick = async () => {
        if (girando) return;
        const con = leer("cortos", []), j = await escoger("Pulsa un juego para marcarlo o quitarlo", juegos().map(x => con.includes(x.id) ? { ...x, nombre: x.nombre + " ✓" } : x));
        if (j) { poner("cortos", con.includes(j.id) ? con.filter(x => x !== j.id) : [...con, j.id]); reposo(); $("#rsCortos", el).click(); }
      };
      reposo();
    },
  });

  /* ---------- 2. plan de pendientes ---------- */
  const TOPE = 5;
  const plan = () => leer("plan", []).filter(p => juego(p.id));
  function alPlan(j) {
    const l = plan(); if (l.some(p => p.id === j.id)) { root.aviso("Ese juego ya está en tu plan."); return false; }
    if (l.length >= TOPE) { root.aviso(`Tu plan ya tiene ${TOPE} juegos. Quita uno o termina el primero.`, "var(--warn)"); return false; }
    poner("plan", [...l, { id: j.id, desde: Date.now(), min0: j.minutos_jugados || 0 }]); root.aviso("Agregado a tu plan.", "var(--ok)"); return true;
  }
  const siguiente = () => juego(plan()[0]?.id);
  sumar({
    id: "plan", grupo: "elegir", nombre: "Plan de pendientes", texto: `Pon hasta ${TOPE} juegos en fila. Al terminar uno, REX te ofrece el siguiente.`,
    icono: "M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2",
    vivo: () => { const s = siguiente(); return s ? `Sigue: <span data-no-traducir>${esc(s.nombre)}</span>` : ""; },
    montar(el) {
      if (pocos(el, 1)) return;
      const pinta = () => {
        const l = plan(), hechos = leer("planHechos", 0);
        el.innerHTML = `${hechos ? `<p class="ayuda">${hechos === 1 ? "Has terminado 1 juego con tu plan." : `Has terminado ${hechos} juegos con tu plan.`}</p>` : ""}
          <div class="tarjeta rs-plan">${l.map((p, i) => { const j = juego(p.id), m = Math.max(0, (j.minutos_jugados || 0) - (p.min0 || 0)), dias = Math.floor((Date.now() - p.desde) / 864e5), quedan = p.meta ? Math.ceil((new Date(p.meta + "T23:59:59") - Date.now()) / 864e5) : null;
            return `<div class="rs-paso ${i ? "" : "primero"}" data-i="${i}"><strong>${i + 1}</strong>${cara(j)}<div><b data-no-traducir>${esc(j.nombre)}</b><small>${m ? `${horas(m)} desde que lo planeaste` : dias ? `En tu plan hace ${dias} ${dias === 1 ? "día" : "días"}` : "En tu plan desde hoy"}${quedan == null ? "" : quedan < 0 ? " · La fecha ya pasó" : ` · ${quedan <= 1 ? "Queda hasta hoy" : `Quedan ${quedan} días`}`}</small>
              <label class="rs-meta">Terminarlo antes del <input type="date" class="entrada" data-meta value="${esc(p.meta || "")}" min="${dia()}"></label></div>
              <div class="botones">${i ? "" : `<button class="boton" data-a="jugar">▶ Jugar</button>`}<button class="boton sec" data-a="listo">Lo terminé</button><button class="boton sec" data-a="sube" aria-label="Subir" ${i ? "" : "disabled"}>↑</button><button class="boton sec" data-a="baja" aria-label="Bajar" ${i < l.length - 1 ? "" : "disabled"}>↓</button><button class="boton sec" data-a="quita" aria-label="Quitar del plan">✕</button></div></div>`; }).join("") || "<p>Tu plan está vacío. Agrega el juego que quieres terminar primero.</p>"}</div>
          <div class="botones rs-arriba"><button class="boton" data-mas ${l.length >= TOPE ? "disabled" : ""}>+ Agregar un juego</button><button class="boton sec" data-auto ${l.length >= TOPE ? "disabled" : ""}>Llenarlo con mis pendientes</button></div>`;
      };
      el.onchange = e => { const m = e.target.closest("[data-meta]"); if (!m || !m.checkValidity()) return; /* a medio escribir (año 0002) */ const l = plan(); l[+m.closest("[data-i]").dataset.i].meta = m.value; poner("plan", l); pinta(); };
      el.onclick = async e => {
        if (e.target.closest("[data-mas]")) { const ya = new Set(plan().map(p => p.id)), j = await escoger("¿Qué juego quieres terminar?", juegos().filter(x => !ya.has(x.id) && estado(x) !== "terminado")); if (j && alPlan(j)) pinta(); return; }
        if (e.target.closest("[data-auto]")) { // primero lo empezado, luego lo que lleva más tiempo esperando
          const l = plan(), peso = j => ({ jugando: 0, pausa: 1, porjugar: 2 })[estado(j)] ?? 3;
          const m = juegos().filter(j => estado(j) !== "terminado" && !l.some(p => p.id === j.id)).sort((a, b) => peso(a) - peso(b) || (a.agregado || 0) - (b.agregado || 0)).slice(0, TOPE - l.length);
          poner("plan", [...l, ...m.map(j => ({ id: j.id, desde: Date.now(), min0: j.minutos_jugados || 0 }))]); return pinta();
        }
        const b = e.target.closest("[data-a]"); if (!b) return;
        const i = +b.closest("[data-i]").dataset.i, l = plan(), a = b.dataset.a;
        if (a === "jugar") return root.jugar(l[i].id);
        if (a === "listo") { const j = juego(l[i].id); if (estado(j) === "terminado") evento("juego-terminado", { juego: j }); else await terminar(j); return pinta(); }
        if (a === "quita") l.splice(i, 1); else { const k = i + (a === "sube" ? -1 : 1); [l[i], l[k]] = [l[k], l[i]]; }
        poner("plan", l); pinta();
      };
      pinta();
    },
  });
  function planTerminado(j) {
    const l = plan(); if (!l.some(p => p.id === j.id)) return;
    poner("plan", l.filter(p => p.id !== j.id)); poner("planHechos", leer("planHechos", 0) + 1);
    premio("plan", 30, "Terminaste un juego de tu plan");
    const s = siguiente();
    flotante(s ? `<h3>¡Uno menos en tu plan!</h3><p>El siguiente es <b data-no-traducir>${esc(s.nombre)}</b>.</p><div class="botones"><button class="boton" data-ok>▶ Empezarlo</button><button class="boton sec" data-x>Después</button></div>` : `<h3>¡Terminaste tu plan!</h3><p>No queda ningún juego en la fila.</p><div class="botones"><button class="boton" data-ok>Armar otro</button><button class="boton sec" data-x>Cerrar</button></div>`,
      () => s ? root.jugar(s.id) : abrir("plan"));
  }

  /* ---------- 3. elegir: a solas (torneo) o entre dos (coincidencias) ---------- */
  sumar({
    id: "elegir", grupo: "elegir", nombre: "¿Este o este?", texto: "Un torneo de portadas para ti solo, o entre dos personas a ver en qué coinciden.",
    icono: "M8 4H4v16h4M16 4h4v16h-4M12 4v4M12 11v2M12 16v4",
    montar(el) {
      if (pocos(el, 2)) return;
      let tecla = null; this.salir = () => { document.removeEventListener("keydown", tecla); };
      const teclas = f => { document.removeEventListener("keydown", tecla); tecla = e => { if (e.target.matches("input,textarea,select") || !el.isConnected) return; if (e.key === "ArrowLeft") f(0); if (e.key === "ArrowRight") f(1); }; document.addEventListener("keydown", tecla); };
      const vivos = () => mezclar(juegos().filter(j => estado(j) !== "terminado")).concat(mezclar(juegos().filter(j => estado(j) === "terminado")));
      const inicio = () => {
        this.salir(); const n = leer("pareja", ["Jugador 1", "Jugador 2"]);
        el.innerHTML = `<div class="rejilla r-2"><div class="tarjeta"><h2>Yo solo</h2><p class="ayuda">Salen dos portadas y te quedas con una, hasta que gane un juego.</p><div class="botones"><button class="boton" data-solo>Empezar torneo</button></div></div>
          <div class="tarjeta"><h2>Entre dos</h2><p class="ayuda">Cada persona dice sí o no a las mismas portadas, por turnos. Al final ven en cuáles coinciden.</p><div class="rs-dos"><input class="entrada" maxlength="20" aria-label="Primera persona" value="${esc(n[0])}"><input class="entrada" maxlength="20" aria-label="Segunda persona" value="${esc(n[1])}"></div><div class="botones"><button class="boton" data-dos>Empezar</button></div></div></div>`;
        $("[data-solo]", el).onclick = torneo;
        $("[data-dos]", el).onclick = () => { const v = $$("input", el).map((x, i) => x.value.trim() || `Jugador ${i + 1}`); poner("pareja", v); entreDos(v); };
      };
      const gana = (j, titulo) => {
        this.salir();
        el.innerHTML = `<div class="tarjeta rs-final"><h2>${titulo}</h2>${cara(j, "grande")}<h3 data-no-traducir>${esc(j.nombre)}</h3><div class="botones rs-centro"><button class="boton" data-j>▶ Jugar</button><button class="boton sec" data-p>Ponerlo en mi plan</button><button class="boton sec" data-o>Otra vez</button></div></div>`;
        $("[data-j]", el).onclick = () => root.jugar(j.id); $("[data-p]", el).onclick = () => alPlan(j); $("[data-o]", el).onclick = inicio;
        root.RexVivos?.confeti(); premio("elegir", 5, "Escogiste a qué jugar");
      };
      function torneo() {
        const n = juegos().length >= 16 ? 16 : juegos().length >= 8 ? 8 : juegos().length >= 4 ? 4 : 2;
        let ronda = vivos().slice(0, n), pasan = [], i = 0;
        const NOM = { 1: "La final", 2: "Semifinal", 4: "Cuartos de final", 8: "Primera ronda" };
        const pinta = () => {
          el.innerHTML = `<p class="rs-marca">${NOM[ronda.length / 2] || ""} · ${i / 2 + 1} de ${ronda.length / 2}</p><div class="rs-par">${[0, 1].map(k => `<button class="rs-op" data-k="${k}">${cara(ronda[i + k], "grande")}<b data-no-traducir>${esc(ronda[i + k].nombre)}</b></button>`).join("<span>o</span>")}</div><p class="ayuda rs-marca">También puedes usar las flechas ← →</p>`;
          $$("[data-k]", el).forEach(b => (b.onclick = () => elige(+b.dataset.k)));
        };
        const elige = k => { pasan.push(ronda[i + k]); i += 2; if (i >= ronda.length) { if (pasan.length === 1) return gana(pasan[0], "Hoy gana"); ronda = pasan; pasan = []; i = 0; } pinta(); };
        teclas(elige); pinta();
      }
      function entreDos(n) {
        const mazo = vivos().slice(0, 12), si = [new Set(), new Set()]; let quien = 0, i = 0, espera = true;
        const turno = () => { espera = true; el.innerHTML = `<div class="tarjeta rs-final"><h2>Turno de <span data-no-traducir>${esc(n[quien])}</span></h2><p>${quien ? "Pasa el PC. No mires lo que respondió la otra persona." : "Que la otra persona no mire."} Son ${mazo.length} portadas.</p><div class="botones rs-centro"><button class="boton grande" data-ya>Estoy listo</button></div></div>`; $("[data-ya]", el).onclick = () => { espera = false; pinta(); }; };
        const pinta = () => {
          const j = mazo[i];
          el.innerHTML = `<p class="rs-marca"><span data-no-traducir>${esc(n[quien])}</span> · ${i + 1} de ${mazo.length}</p><div class="rs-carta">${cara(j, "grande")}<b data-no-traducir>${esc(j.nombre)}</b></div><div class="botones rs-centro"><button class="boton sec grande" data-k="0">✕ No</button><button class="boton grande" data-k="1">♥ Sí</button></div><p class="ayuda rs-marca">Flecha ← es no, flecha → es sí</p>`;
          $$("[data-k]", el).forEach(b => (b.onclick = () => dice(+b.dataset.k)));
        };
        const dice = k => { if (espera) return; if (k) si[quien].add(mazo[i].id); if (++i < mazo.length) return pinta(); if (!quien) { quien = 1; i = 0; return turno(); } fin(); };
        const fin = () => {
          document.removeEventListener("keydown", tecla);
          const c = mazo.filter(j => si[0].has(j.id) && si[1].has(j.id));
          if (c.length === 1) return gana(c[0], "¡Los dos quieren este!");
          el.innerHTML = `<div class="tarjeta rs-final"><h2>${c.length ? `Coinciden en ${c.length} juegos` : "No coincidieron en ninguno"}</h2><div class="rs-tapas">${c.map(j => `<button class="rs-op" data-id="${esc(j.id)}">${cara(j)}<b data-no-traducir>${esc(j.nombre)}</b></button>`).join("")}</div>${c.length ? "<p>Pulsa uno para jugarlo, o que decida la suerte.</p>" : "<p>Prueben otra vez: saldrán otras portadas si hay más juegos.</p>"}<div class="botones rs-centro">${c.length ? "<button class=\"boton\" data-s>Que decida la suerte</button>" : ""}<button class="boton sec" data-o>Otra vez</button></div></div>`;
          $$("[data-id]", el).forEach(b => (b.onclick = () => root.jugar(b.dataset.id))); $("[data-o]", el).onclick = inicio;
          if (c.length) $("[data-s]", el).onclick = () => gana(c[Math.floor(Math.random() * c.length)], "La suerte dice");
        };
        teclas(dice); turno();
      }
      inicio();
    },
  });

  /* ---------- 4. lista de los mejores ---------- */
  const FILAS = [["S", "#ff6b7a"], ["A", "#ffb35c"], ["B", "#ffe071"], ["C", "#8ee07f"], ["D", "#7fb8ff"]];
  sumar({
    id: "lista", grupo: "tuyo", nombre: "Lista de los mejores", texto: "Arrastra tus juegos a S, A, B, C o D y guarda la lista como imagen.",
    icono: "M4 5h4v14H4zM10 9h4v10h-4zM16 13h4v6h-4z",
    vivo: () => { const n = Object.values(leer("lista", {}).filas || {}).flat().filter(juego).length; return n ? `${n} de ${juegos().length} juegos puestos` : ""; },
    montar(el) {
      if (pocos(el, 2)) return;
      let elegido = null;
      const L = () => { const d = leer("lista", {}), f = d.filas || {}; return { titulo: d.titulo || "", filas: Object.fromEntries(FILAS.map(([k]) => [k, (f[k] || []).filter(juego)])) }; };
      const mover = (id, fila, antes) => { if (id === antes) return; const d = L(); for (const k in d.filas) d.filas[k] = d.filas[k].filter(x => x !== id); if (fila !== "-") { const f = d.filas[fila], i = antes ? f.indexOf(antes) : -1; i < 0 ? f.push(id) : f.splice(i, 0, id); } poner("lista", d); elegido = null; pinta(); };
      const ficha = id => { const j = juego(id); return `<button class="rs-ficha ${elegido === id ? "on" : ""}" draggable="true" data-id="${esc(id)}" title="${esc(j.nombre)}" aria-label="${esc(j.nombre)}" aria-pressed="${elegido === id}">${cara(j)}</button>`; };
      const pinta = () => {
        const d = L(), puestos = new Set(Object.values(d.filas).flat());
        el.innerHTML = `<input class="entrada rs-titulo" maxlength="60" placeholder="Ponle título: Mis mejores juegos" value="${esc(d.titulo)}" aria-label="Título de la lista">
          <div class="rs-filas">${FILAS.map(([k, c]) => `<div class="rs-tier" data-fila="${k}"><button style="background:${c}" data-pon="${k}" aria-label="Poner el juego elegido en ${k}" data-no-traducir>${k}</button><div>${d.filas[k].map(ficha).join("")}</div></div>`).join("")}</div>
          <p class="ayuda">${elegido ? "Ahora pulsa una letra para ponerlo ahí." : "Arrastra una portada, o púlsala y después pulsa la letra."}</p>
          <div class="tarjeta rs-tier resto" data-fila="-"><div>${juegos().filter(j => !puestos.has(j.id)).map(j => ficha(j.id)).join("") || "<p>Ya pusiste todos tus juegos.</p>"}</div></div>
          <div class="botones rs-arriba"><button class="boton" data-img ${puestos.size ? "" : "disabled"}>Guardar como imagen</button><button class="boton sec" data-vac ${puestos.size ? "" : "disabled"}>Vaciar</button></div>`;
        $(".rs-titulo", el).onchange = e => { const x = L(); x.titulo = e.target.value.trim(); poner("lista", x); };
      };
      el.ondragstart = e => { const f = e.target.closest?.("[data-id]"); if (f) { e.dataTransfer.setData("text/plain", f.dataset.id); e.dataTransfer.effectAllowed = "move"; elegido = f.dataset.id; f.classList.add("lleva"); } };
      el.ondragend = () => { elegido = null; $$(".lleva,.sobre", el).forEach(x => x.classList.remove("lleva", "sobre")); };
      el.ondragover = e => { const f = e.target.closest?.("[data-fila]"); if (!f || !elegido) return; e.preventDefault(); if (!f.classList.contains("sobre")) { $$(".sobre", el).forEach(x => x.classList.remove("sobre")); f.classList.add("sobre"); } };
      el.ondrop = e => { const f = e.target.closest?.("[data-fila]"); if (!f || !elegido) return; e.preventDefault(); e.stopPropagation(); mover(elegido, f.dataset.fila, e.target.closest("[data-id]")?.dataset.id); };
      el.onclick = async e => {
        const p = e.target.closest("[data-pon]"), f = e.target.closest("[data-id]");
        if (p) { if (elegido) mover(elegido, p.dataset.pon); return; }
        if (f) { elegido = elegido === f.dataset.id ? null : f.dataset.id; pinta(); $(`[data-id="${CSS.escape(f.dataset.id)}"]`, el)?.focus(); return; }
        if (e.target.closest("[data-vac]") && await root.RexDialogo.preguntar({ titulo: "¿Vaciar la lista?", texto: "Tus juegos no se tocan: solo se quitan de la lista.", si: "Vaciar", no: "Cancelar", peligro: true })) { poner("lista", { titulo: L().titulo, filas: {} }); pinta(); }
        if (e.target.closest("[data-img]")) { if (await guardarImagen(await foto(L()), L().titulo || "Mis mejores juegos")) premio("lista", 10, "Hiciste tu lista de los mejores"); }
      };
      pinta();
    },
  });
  async function foto(d) {
    const POR = 9, W = 1200, TW = 104, TH = 148, G = 10, LET = 120, altos = FILAS.map(([k]) => Math.max(1, Math.ceil(d.filas[k].length / POR)) * (TH + G) + G), c = document.createElement("canvas");
    c.width = W; c.height = 110 + altos.reduce((a, b) => a + b + 8, 0) + 44; const g = c.getContext("2d");
    g.fillStyle = "#140d21"; g.fillRect(0, 0, W, c.height); g.fillStyle = "#fff"; g.textBaseline = "middle"; g.font = '800 44px "Segoe UI",system-ui,sans-serif'; g.fillText(d.titulo || tr("Mis mejores juegos"), 28, 58, W - 56);
    let y = 110;
    for (const [n, [k, color]] of FILAS.entries()) {
      g.fillStyle = "#211733"; g.fillRect(20, y, W - 40, altos[n]); g.fillStyle = color; g.fillRect(20, y, LET, altos[n]);
      g.fillStyle = "#1a1026"; g.textAlign = "center"; g.font = '900 58px "Segoe UI",system-ui,sans-serif'; g.fillText(k, 20 + LET / 2, y + altos[n] / 2); g.textAlign = "left";
      for (const [i, id] of d.filas[k].entries()) await dibujarPortada(g, juego(id), 20 + LET + G + (i % POR) * (TW + G), y + G + Math.floor(i / POR) * (TH + G), TW, TH, 10);
      y += altos[n] + 8;
    }
    g.fillStyle = "rgba(255,255,255,.55)"; g.textAlign = "right"; g.font = '600 20px "Segoe UI",system-ui,sans-serif'; g.fillText("REX", W - 26, c.height - 24);
    return c;
  }

  /* ---------- 5. diario «¿Cómo te fue?» ---------- */
  const CARAS = [["5", "😍", "Me encantó"], ["4", "🙂", "Bien"], ["3", "😐", "Normal"], ["2", "😩", "Me costó"], ["1", "😡", "Me enojé"]];
  const laCara = k => CARAS.find(c => c[0] === String(k)) || CARAS[2];
  const caritas = on => `<div class="rs-caras" role="group" aria-label="¿Cómo te fue?">${CARAS.map(([k, s, n]) => `<button data-cara="${k}" title="${n}" aria-label="${n}" aria-pressed="${String(on) === k}">${s}</button>`).join("")}</div>`;
  function anotar(x) { const l = leer("diario", []); l.unshift({ t: Date.now(), ...x }); poner("diario", l.slice(0, 1500)); premio("diario", 5, "Escribiste en tu diario de juego"); }
  sumar({
    id: "diario", grupo: "tuyo", nombre: "¿Cómo te fue?", texto: "Al cerrar un juego, una carita y una línea. Aquí queda tu diario.",
    icono: "M5 3h12a2 2 0 0 1 2 2v16H7a2 2 0 0 1-2-2zM9 8h6M9 12h6M9 16h3",
    vivo: () => { const n = leer("diario", []).length; return n ? (n === 1 ? "1 nota" : `${n} notas`) : ""; },
    montar(el) {
      let mes = new Date(); mes.setDate(1); let filtro = "";
      const pinta = () => {
        const todo = leer("diario", []), l = todo.filter(x => { const d = new Date(x.t); return d.getFullYear() === mes.getFullYear() && d.getMonth() === mes.getMonth() && (!filtro || x.id === filtro); });
        const por = {}; l.forEach(x => (por[dia(new Date(x.t))] ??= []).push(x));
        const hueco = (mes.getDay() + 6) % 7, n = new Date(mes.getFullYear(), mes.getMonth() + 1, 0).getDate(), hoy = dia(), ya = new Date();
        const conNota = [...new Map(todo.map(x => [x.id, x.nombre]))], media = l.length ? l.reduce((a, x) => a + +x.cara, 0) / l.length : 0;
        el.innerHTML = `<div class="rs-diario"><div class="tarjeta"><div class="rs-mes"><button class="boton sec mini2" data-m="-1" aria-label="Mes anterior">←</button><b data-no-traducir>${esc(mes.toLocaleDateString(lengua(), { month: "long", year: "numeric" }))}</b><button class="boton sec mini2" data-m="1" aria-label="Mes siguiente" ${mes.getFullYear() === ya.getFullYear() && mes.getMonth() === ya.getMonth() ? "disabled" : ""}>→</button></div>
            <div class="rs-cal" data-no-traducir>${Array.from({ length: 7 }, (_, i) => `<small>${esc(new Date(2024, 0, 1 + i).toLocaleDateString(lengua(), { weekday: "narrow" }))}</small>`).join("")}${"<i></i>".repeat(hueco)}${Array.from({ length: n }, (_, i) => { const d = `${dia(mes).slice(0, 8)}${String(i + 1).padStart(2, "0")}`, x = por[d]; return `<span class="${d === hoy ? "hoy" : ""}">${x ? laCara(Math.round(x.reduce((a, y) => a + +y.cara, 0) / x.length))[1] : i + 1}</span>`; }).join("")}</div>
            ${l.length ? `<p>Este mes: ${laCara(Math.round(media))[1]} <span>${laCara(Math.round(media))[2]}</span>, ${horas(l.reduce((a, x) => a + (x.min || 0), 0))} con nota.</p>` : ""}
            <label class="rs-check"><input type="checkbox" data-pregunta ${leer("sinPregunta", false) ? "" : "checked"}> Preguntarme al cerrar un juego</label></div>
          <div class="tarjeta"><div class="rs-mes"><select class="entrada" aria-label="Ver un juego"><option value="">Todos los juegos</option>${conNota.map(([id, nom]) => `<option value="${esc(id)}" ${id === filtro ? "selected" : ""} data-no-traducir>${esc(nom)}</option>`).join("")}</select><button class="boton" data-nueva>+ Escribir</button></div>
            ${Object.entries(por).map(([d, xs]) => `<h3 data-no-traducir>${esc(new Date(d + "T12:00").toLocaleDateString(lengua(), { weekday: "long", day: "numeric", month: "long" }))}</h3>${xs.map(x => `<div class="rs-nota"><span title="${laCara(x.cara)[2]}">${laCara(x.cara)[1]}</span><div><b data-no-traducir>${esc(x.nombre)}</b>${x.min ? ` <small>${horas(x.min)}</small>` : ""}<p data-no-traducir>${esc(x.texto || "")}</p></div><button class="boton sec mini2" data-borrar="${x.t}" aria-label="Borrar esta nota">✕</button></div>`).join("")}`).join("") || "<p>No hay notas este mes. Juega un rato y cuéntale a REX cómo te fue.</p>"}</div></div>`;
        $("select", el).onchange = e => { filtro = e.target.value; pinta(); };
        $("[data-pregunta]", el).onchange = e => poner("sinPregunta", !e.target.checked);
      };
      el.onclick = async e => {
        const m = e.target.closest("[data-m]"), b = e.target.closest("[data-borrar]");
        if (m) { mes = new Date(mes.getFullYear(), mes.getMonth() + +m.dataset.m, 1); pinta(); }
        if (b && await root.RexDialogo.preguntar({ titulo: "¿Borrar esta nota?", texto: "Se quita de tu diario.", si: "Borrar", no: "Cancelar", peligro: true })) { poner("diario", leer("diario", []).filter(x => String(x.t) !== b.dataset.borrar)); pinta(); }
        if (e.target.closest("[data-nueva]")) { if (!juegos().length) return root.aviso("Agrega un juego primero."); const j = await escoger("¿Sobre qué juego?"); if (j) preguntarDiario(j, 0, pinta); }
      };
      pinta();
    },
  });
  function preguntarDiario(j, min, alGuardar) {
    let k = null; const enPlan = plan()[0]?.id === j.id && estado(j) !== "terminado";
    const f = flotante(`<h3>¿Cómo te fue en <span data-no-traducir>${esc(j.nombre)}</span>?</h3>${caritas()}<input class="entrada" maxlength="200" placeholder="Una línea, si quieres…" aria-label="Una línea sobre la partida">
      ${enPlan ? `<label class="rs-check"><input type="checkbox" data-fin> Ya lo terminé</label>` : ""}<div class="botones"><button class="boton" data-g disabled>Guardar</button><button class="boton sec" data-x>Ahora no</button></div>`);
    f.addEventListener("click", e => {
      const c = e.target.closest("[data-cara]");
      if (c) { k = c.dataset.cara; $$("[data-cara]", f).forEach(b => b.setAttribute("aria-pressed", String(b === c))); $("[data-g]", f).disabled = false; }
      if (e.target.closest("[data-g]")) guardar();
    });
    const guardar = () => { if (!k) return; anotar({ id: j.id, nombre: j.nombre, cara: k, min, texto: $("input.entrada", f).value.trim() }); const fin = $("[data-fin]", f)?.checked; f.remove(); alGuardar?.(); if (fin) terminar(j); };
    $("input.entrada", f).onkeydown = e => { if (e.key === "Enter") guardar(); };
  }

  /* ---------- tarjeta que flota arriba a la derecha ---------- */
  function flotante(html, si) {
    $("#rsFlota")?.remove();
    const f = document.createElement("div"); f.id = "rsFlota"; f.className = "tarjeta rs-flota"; f.setAttribute("role", "status"); f.innerHTML = html;
    f.onclick = e => { if (e.target.closest("[data-x]")) f.remove(); if (e.target.closest("[data-ok]")) { f.remove(); si?.(); } };
    document.body.append(f); return f;
  }
  function evento(que, d) {
    ACT.forEach(a => a.evento?.(que, d));
    if (que === "juego-terminado") planTerminado(d.juego);
    if (que === "juego-abierto") $("#rsFlota")?.remove();
    if (que === "juego-cerrado" && d.juego && d.minutos >= 3 && !leer("sinPregunta", false)) preguntarDiario(d.juego, d.minutos);
  }

  root.RexSala = { sumar, pintar, abrir, repintar, evento, leer, poner, premio, alPlan, siguiente, u: { $, $$, esc, tr, inv, juegos, juego, cara, pocos, escoger, chips, horas, dia, mezclar, imagen, dibujarPortada, guardarImagen, flotante, sinAnim, lengua } };
})(window);
