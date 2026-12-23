// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Más cosas de la Sala (v0.40): adivina el juego, atrapa palabras con tu mascota, maratón con turnos, duelo de
// la semana entre perfiles y «¿Cuál suena mejor?» (dos traducciones a ciegas). Se apoya en rex-sala.js.
/* global jugando, trCorriendo, idiomas, PROV, CLAVES, cfgDe */
(function (root) {
  "use strict";
  const T = root.__TAURI__, S = root.RexSala, { $, $$, esc, tr, inv, juegos, juego, cara, pocos, horas, dia, mezclar, imagen, flotante, sinAnim, lengua } = S.u;
  const mal = e => root.aviso(String(e), "var(--bad)");
  const num = n => Number(n).toLocaleString(lengua());

  /* ================= adivina el juego ================= */
  S.sumar({
    id: "adivina", grupo: "jugar", nombre: "Adivina el juego", texto: "La portada empieza borrosa y se va aclarando. Cuanto antes aciertes, más puntos.",
    icono: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9.5 9.5a2.5 2.5 0 1 1 3.6 2.2c-.8.4-1.1.9-1.1 1.8M12 16.8v.1",
    vivo: () => { const r = S.leer("adivina", 0); return r ? `Tu récord: ${num(r)} puntos` : ""; },
    montar(el) {
      if (pocos(el, 4)) return;
      const RONDAS = Math.min(6, juegos().length), DURA = 15000; let raf = 0, vivo = true;
      this.salir = () => { vivo = false; cancelAnimationFrame(raf); document.removeEventListener("keydown", tecla); };
      let elegir = () => {};
      const tecla = e => { if (!e.target.matches("input,textarea,select") && /^[1-4]$/.test(e.key)) elegir(+e.key - 1); };
      document.addEventListener("keydown", tecla);
      const empezar = () => {
        // Primero los que tienen portada de verdad; los demás se adivinan con pistas.
        const cola = [...mezclar(juegos().filter(j => j.portada)), ...mezclar(juegos().filter(j => !j.portada))].slice(0, RONDAS); let n = 0, puntos = 0, aciertos = 0;
        const ronda = async () => {
          const j = cola[n], ops = mezclar([j, ...mezclar(juegos().filter(x => x.id !== j.id && x.nombre !== j.nombre)).slice(0, 3)]), im = j.portada ? await imagen(j.portada) : null; if (!vivo) return;
          el.innerHTML = `<p class="rs-marca">Portada ${n + 1} de ${cola.length} · <b>${num(puntos)}</b> puntos</p><div class="rs-adivina"><canvas width="330" height="440" aria-hidden="true"></canvas><div><div class="barra"><i></i></div><ul class="rs-pistas"></ul><div class="rs-ops">${ops.map((o, i) => `<button class="boton sec" data-k="${i}"><kbd>${i + 1}</kbd> <span data-no-traducir>${esc(o.nombre)}</span></button>`).join("")}</div><div data-fin aria-live="polite"></div></div></div>`;
          const g = $("canvas", el).getContext("2d"), t0 = performance.now(), chico = document.createElement("canvas"); let hecho = false, dadas = 0;
          const pistas = [`Motor: ${j.motor || "desconocido"}`, j.ultima_vez ? `Lo has jugado ${horas(j.minutos_jugados || 0)}` : "Todavía no lo has estrenado", `Su nombre tiene ${j.nombre.replace(/\s/g, "").length} letras`, `Empieza por «${j.nombre.trim()[0].toUpperCase()}»`];
          // Pixelado grande que se va afinando: igual de rápido en cualquier PC, sin filtros de desenfoque.
          const dibujar = q => {
            if (!im) { g.fillStyle = "#2a1c42"; g.fillRect(0, 0, 330, 440); g.fillStyle = "rgba(255,255,255,.8)"; g.font = "800 120px system-ui"; g.textAlign = "center"; g.textBaseline = "middle"; g.fillText(hecho ? "" : "?", 165, 220); return; }
            const w = Math.max(3, Math.round(4 + q * q * 90)), h = Math.round(w * 4 / 3), e = Math.max(w / im.width, h / im.height);
            chico.width = w; chico.height = h; chico.getContext("2d").drawImage(im, (w - im.width * e) / 2, (h - im.height * e) / 2, im.width * e, im.height * e);
            g.imageSmoothingEnabled = q >= 1; if (q >= 1) { const z = Math.max(330 / im.width, 440 / im.height); g.drawImage(im, (330 - im.width * z) / 2, (440 - im.height * z) / 2, im.width * z, im.height * z); } else g.drawImage(chico, 0, 0, 330, 440);
          };
          const paso = t => {
            if (!vivo || hecho) return; const q = Math.min(1, (t - t0) / DURA); dibujar(q * .92); $(".barra i", el).style.width = `${100 - q * 100}%`;
            while (dadas < 4 && q > [.2, .42, .62, .8][dadas]) { const li = document.createElement("li"); li.textContent = pistas[dadas++]; $(".rs-pistas", el).append(li); }
            if (q >= 1) return elegir(-1); raf = requestAnimationFrame(paso);
          };
          elegir = k => {
            if (hecho || k >= ops.length) return; hecho = true; cancelAnimationFrame(raf); const q = Math.min(1, (performance.now() - t0) / DURA), si = ops[k]?.id === j.id, gana = si ? 100 + Math.round((1 - q) * 9) * 100 : 0; puntos += gana; aciertos += si;
            dibujar(1); $$("[data-k]", el).forEach((b, i) => { b.disabled = true; if (ops[i].id === j.id) b.classList.add("bien"); else if (i === k) b.classList.add("mal"); });
            if (!im) { $("canvas", el).replaceWith(Object.assign(document.createElement("div"), { innerHTML: cara(j, "grande") })); }
            n++; $("[data-fin]", el).innerHTML = `<h3>${si ? `¡Sí! +${gana}` : k < 0 ? "Se acabó el tiempo" : "No era ese"}</h3><button class="boton">${n < cola.length ? "Siguiente" : "Ver resultado"}</button>`; const b = $("[data-fin] button", el); b.focus(); b.onclick = () => { b.disabled = true; n < cola.length ? ronda() : final(); };
          };
          $$("[data-k]", el).forEach(b => (b.onclick = () => elegir(+b.dataset.k))); raf = requestAnimationFrame(paso);
        };
        const final = () => {
          const r = S.leer("adivina", 0), nuevo = puntos > r; if (nuevo) { S.poner("adivina", puntos); root.RexVivos?.confeti(); }
          el.innerHTML = `<div class="tarjeta rs-final"><h2>${num(puntos)} puntos</h2><p>Acertaste ${aciertos} de ${cola.length}.${nuevo ? " ¡Es tu nuevo récord!" : r ? ` Tu récord es ${num(r)}.` : ""}</p><div class="botones rs-centro"><button class="boton">Jugar otra vez</button></div></div>`; $("button", el).onclick = empezar;
          if (aciertos) S.premio("adivina", 5 + aciertos, "Adivinaste portadas");
        };
        ronda();
      };
      el.innerHTML = `<div class="tarjeta rs-final"><h2>¿Conoces tus portadas?</h2><p>${RONDAS} portadas, 15 segundos cada una. Van saliendo pistas. Puedes responder con las teclas 1 a 4.</p><button class="boton grande">Empezar</button></div>`; $("button", el).onclick = empezar;
    },
  });

  /* ================= atrapa palabras ================= */
  const LETRAS = [..."あいんの愛夢星剣АЖЯΩΣ한글ABÑ"];
  S.sumar({
    id: "atrapa", grupo: "jugar", nombre: "Atrapa palabras", texto: "Tu mascota recoge letras para traducir. Ideal mientras esperas una traducción o una descarga.",
    icono: "M12 3v10M8 9l4 4 4-4M4 17h16M6 21h12",
    vivo: () => { const r = S.leer("atrapa", 0); return r ? `Tu récord: ${num(r)}` : ""; },
    montar(el) {
      let raf = 0, vivo = true; const pul = {}, W = 720, H = 420;
      const baja = e => { if (["ArrowLeft", "ArrowRight", "a", "d", "A", "D"].includes(e.key) && !e.target.matches("input,textarea,select")) { pul[e.key.toLowerCase()] = e.type === "keydown"; e.preventDefault(); } };
      const suelta = () => { for (const k in pul) pul[k] = false; };
      document.addEventListener("keydown", baja); document.addEventListener("keyup", baja); addEventListener("blur", suelta);
      document.body.classList.add("rs-jugando");
      this.salir = () => { document.body.classList.remove("rs-jugando"); vivo = false; cancelAnimationFrame(raf); root.RexMando?.callar?.(false); document.removeEventListener("keydown", baja); document.removeEventListener("keyup", baja); removeEventListener("blur", suelta); };
      el.innerHTML = `<div class="tarjeta rs-atrapa"><div class="rs-mes"><b data-p>0</b><span data-tr></span><b data-v>♥♥♥</b></div><canvas width="${W}" height="${H}"></canvas><p class="ayuda">Muévete con el ratón, las flechas o el mando. Letras: 10 puntos. Estrellas: 50. Los bichos quitan una vida.</p><div class="botones rs-centro"><button class="boton grande" data-ya>Jugar</button></div></div>`;
      const c = $("canvas", el), g = c.getContext("2d"), color = getComputedStyle(document.body).getPropertyValue("--accent").trim() || "#a27bff"; let x = W / 2, meta = null, cosas, puntos, vidas, t0, previo, sale, cae = 0, golpe = -9, gusto = -9, dir = 1;
      c.onpointermove = e => { const r = c.getBoundingClientRect(); meta = (e.clientX - r.left) / r.width * W; };
      const mascota = t => {
        const m = root.REX_MASCOTA?.(), V = root.REX_MASCOTAS_HD, mueve = Math.abs(cae) > .5, pose = t - golpe < .7 ? "mareado" : t - gusto < .35 ? "feliz" : mueve ? "caminar" : "sentado"; if (mueve) dir = Math.sign(cae);
        g.save(); g.translate(x, H - 18); g.scale(dir * 2, 2);
        const F = m?.S?.hd ? m.S : null;
        if (V && F) { g.translate(-24, -50); try { V.dibujar(g, F, pose, t * 1.6 % 1, m.pal); } catch (e) { /* una pose que esta mascota no tiene */ } }
        else { g.scale(dir, 1); g.font = "30px system-ui"; g.textAlign = "center"; g.textBaseline = "alphabetic"; g.fillText("🐱", 0, 0); }
        g.restore();
      };
      const pinta = t => {
        g.clearRect(0, 0, W, H); const f = g.createLinearGradient(0, 0, 0, H); f.addColorStop(0, "#1b1130"); f.addColorStop(1, "#33205c"); g.fillStyle = f; g.fillRect(0, 0, W, H); g.fillStyle = "rgba(255,255,255,.12)"; g.fillRect(0, H - 18, W, 18);
        g.textAlign = "center"; g.textBaseline = "middle";
        for (const o of cosas) { g.font = `800 ${o.c === "bicho" ? 32 : 30}px "Segoe UI",system-ui`; if (o.c === "letra") { g.fillStyle = color; g.beginPath(); g.roundRect(o.x - 21, o.y - 21, 42, 42, 11); g.fill(); g.fillStyle = "#170c28"; g.fillText(o.l, o.x, o.y + 2); } else { g.fillStyle = "#ffd75e"; g.fillText(o.c === "bicho" ? "🐛" : "★", o.x, o.y); } }
        mascota(t);
      };
      const paso = ms => {
        if (!vivo) return; const t = ms / 1000, dt = Math.min(.04, t - previo); previo = t; const va = t - t0, antes = x;
        const pad = [...(navigator.getGamepads?.() || [])].find(q => q?.connected), eje = pad ? (pad.buttons[14]?.pressed ? -1 : pad.buttons[15]?.pressed ? 1 : Math.abs(pad.axes[0]) > .25 ? pad.axes[0] : 0) : 0, k = (pul.arrowright || pul.d ? 1 : 0) - (pul.arrowleft || pul.a ? 1 : 0) || eje;
        if (k) { x += k * 520 * dt; meta = null; } else if (meta != null) x += Math.max(-620 * dt, Math.min(620 * dt, meta - x));
        x = Math.max(40, Math.min(W - 40, x)); cae = x - antes;
        if (t > sale) { const z = Math.random(); cosas.push({ c: z < Math.min(.38, .16 + va / 300) ? "bicho" : z > .95 ? "estrella" : "letra", l: LETRAS[Math.floor(Math.random() * LETRAS.length)], x: 30 + Math.random() * (W - 60), y: -24, v: 130 + va * 2.6 + Math.random() * 60 }); sale = t + Math.max(.28, .85 - va / 110); }
        cosas = cosas.filter(o => {
          o.y += o.v * dt; if (o.y > H - 104 && o.y < H - 14 && Math.abs(o.x - x) < 46) { if (o.c === "bicho") { vidas--; golpe = t; root.RexSonidos?.tocar?.("error"); } else { puntos += o.c === "estrella" ? 50 : 10; gusto = t; } $("[data-p]", el).textContent = num(puntos); $("[data-v]", el).textContent = "♥".repeat(vidas) + "♡".repeat(3 - vidas); return false; }
          return o.y < H + 30;
        });
        const q = $("[data-tr]", el), tx = typeof trCorriendo !== "undefined" && trCorriendo ? `${tr("Traduciendo")}: ${$("#pct")?.textContent || ""}` : ""; if (q.textContent !== tx) q.textContent = tx;
        pinta(t); if (vidas <= 0) return fin(); raf = requestAnimationFrame(paso);
      };
      const fin = () => {
        root.RexMando?.callar?.(false); const r = S.leer("atrapa", 0), nuevo = puntos > r; if (nuevo) { S.poner("atrapa", puntos); if (r) root.RexVivos?.confeti(); }
        const b = $("[data-ya]", el); b.hidden = false; b.textContent = "Otra vez"; g.fillStyle = "rgba(10,6,20,.72)"; g.fillRect(0, 0, W, H); g.fillStyle = "#fff"; g.textAlign = "center"; g.font = '800 42px "Segoe UI",system-ui'; g.fillText(num(puntos), W / 2, H / 2 - 20); g.font = '600 20px "Segoe UI",system-ui'; g.fillText(tr(nuevo ? "¡Nuevo récord!" : "Tu récord:") + (nuevo ? "" : " " + num(r)), W / 2, H / 2 + 24);
        if (puntos >= 200) S.premio("minijuego", 10, "Jugaste con tu mascota");
      };
      $("[data-ya]", el).onclick = e => { e.target.hidden = true; c.scrollIntoView({ block: "nearest" }); e.target.blur(); root.RexMando?.callar?.(true); cosas = []; puntos = 0; vidas = 3; $("[data-p]", el).textContent = "0"; $("[data-v]", el).textContent = "♥♥♥"; previo = t0 = performance.now() / 1000; sale = t0 + .4; golpe = gusto = -9; raf = requestAnimationFrame(paso); };
      cosas = []; pinta(0);
    },
  });
  // Mientras se traduce, un botón para jugar al lado del progreso.
  const espera = document.createElement("button"); espera.className = "boton sec"; espera.id = "rsMientras"; espera.textContent = "Jugar mientras tanto"; espera.hidden = true; espera.onclick = () => S.abrir("atrapa");
  if ($("#btnIniciar")) { $("#btnIniciar").parentElement.append(espera); new MutationObserver(() => (espera.hidden = !trCorriendo)).observe($("#btnIniciar"), { attributes: true }); }

  /* ================= maratón ================= */
  // { fin, descanso, turno (min), orden: [ids], i, fase: "juego"|"descanso", hasta, jugado: {id: min}, empezo }
  const M = () => S.leer("maraton", null);
  let relojM = 0;
  const reloj = ms => { const s = Math.max(0, Math.ceil(ms / 1000)); return `${s >= 3600 ? Math.floor(s / 3600) + ":" : ""}${String(Math.floor(s / 60) % 60).padStart(s >= 3600 ? 2 : 1, "0")}:${String(s % 60).padStart(2, "0")}`; };
  S.sumar({
    id: "maraton", grupo: "jugar", nombre: "Maratón", texto: "Escoge juegos y horas. REX reparte los turnos, te avisa de los descansos y al final te da el resumen.",
    icono: "M5 21V4M5 4h12l-2 4 2 4H5", vivo: () => M() ? "En marcha" : "",
    montar(el) {
      if (pocos(el, 1)) return; let sel = new Set(), tick = 0;
      this.salir = () => clearInterval(tick);
      const armar = () => {
        el.innerHTML = `<div class="tarjeta"><h2>1. Tus juegos</h2><p class="ayuda">Hasta seis. Con uno solo también vale.</p><div class="rs-tapas rs-elige">${juegos().map(j => `<button class="rs-op ${sel.has(j.id) ? "on" : ""}" aria-pressed="${sel.has(j.id)}" data-id="${esc(j.id)}">${cara(j)}<b data-no-traducir>${esc(j.nombre)}</b></button>`).join("")}</div></div>
          <div class="tarjeta"><h2>2. El tiempo</h2><div class="rh-tres"><label>Cuánto dura <select class="entrada" data-h>${[1, 2, 3, 4, 6, 8, 12].map(h => `<option value="${h}" ${h === 3 ? "selected" : ""}>${h} ${h === 1 ? "hora" : "horas"}</option>`).join("")}</select></label><label>Cada turno <select class="entrada" data-t>${[30, 45, 60, 90].map(m => `<option value="${m}" ${m === 45 ? "selected" : ""}>${m} minutos</option>`).join("")}</select></label><label>Descanso <select class="entrada" data-d>${[5, 10, 15].map(m => `<option value="${m}" ${m === 10 ? "selected" : ""}>${m} minutos</option>`).join("")}</select></label></div><div class="botones rs-arriba"><button class="boton" data-ya disabled>Empezar maratón</button></div></div>`;
        const ya = $("[data-ya]", el); ya.disabled = !sel.size;
        $$("[data-id]", el).forEach(b => (b.onclick = () => { const id = b.dataset.id; if (sel.has(id)) sel.delete(id); else if (sel.size < 6) sel.add(id); else return root.aviso("Máximo seis juegos.", "var(--warn)"); b.classList.toggle("on", sel.has(id)); b.setAttribute("aria-pressed", sel.has(id)); ya.disabled = !sel.size; }));
        ya.onclick = () => { const h = +$("[data-h]", el).value, t = +$("[data-t]", el).value, d = +$("[data-d]", el).value, now = Date.now(); S.poner("maraton", { empezo: now, fin: now + h * 36e5, turno: t, descanso: d, orden: [...sel], i: 0, fase: "juego", hasta: Math.min(now + t * 6e4, now + h * 36e5), jugado: {} }); vigilar(); enMarcha(); };
      };
      const enMarcha = () => {
        clearInterval(tick); const m = M(); if (!m) return armar();
        const j = juego(m.orden[m.i % m.orden.length]), sig = juego(m.orden[(m.i + 1) % m.orden.length]), des = m.fase === "descanso"; if (!j) { S.poner("maraton", null); return armar(); }
        el.innerHTML = `<div class="tarjeta rs-final">${des ? `<h2>Descanso</h2><p>Levántate, toma agua y estira las manos. Después sigue <b data-no-traducir>${esc(j.nombre)}</b>.</p>` : `<h2>Turno de <span data-no-traducir>${esc(j.nombre)}</span></h2>${cara(j, "grande")}`}<div class="rh-reloj" data-r data-no-traducir></div><p data-q></p>
          <div class="botones rs-centro">${des ? `<button class="boton" data-s>Seguir ya</button>` : `<button class="boton" data-j>▶ Jugar</button><button class="boton sec" data-s>Terminar este turno</button>`}<button class="boton sec" data-x>Acabar el maratón</button></div>${!des && m.orden.length > 1 ? `<p class="ayuda">Después: <span data-no-traducir>${esc(sig?.nombre || "")}</span></p>` : ""}</div>`;
        const t = () => { const a = M(); if (!a || a.fase !== m.fase || a.i !== m.i) return enMarcha(); $("[data-r]", el).textContent = reloj(a.hasta - Date.now()); $("[data-q]", el).textContent = `${tr("Al maratón le quedan")} ${reloj(a.fin - Date.now())}`; };
        t(); tick = setInterval(t, 1000);
        if ($("[data-j]", el)) $("[data-j]", el).onclick = () => root.jugar(j.id);
        $("[data-s]", el).onclick = () => { pasar(true); enMarcha(); };
        $("[data-x]", el).onclick = async () => { if (await root.RexDialogo.preguntar({ titulo: "¿Acabar el maratón?", texto: "Te muestro el resumen de lo que jugaste.", si: "Acabar", no: "Seguir jugando" })) resumen(); };
      };
      this.repintar = () => (M() ? enMarcha() : armar()); this.repintar();
    },
  });
  function pasar(aMano) { // cierra el turno o el descanso y prepara lo siguiente
    const m = M(), now = Date.now(); if (!m) return;
    if (now >= m.fin - 6e4) return resumen();
    if (m.fase === "juego") { m.fase = "descanso"; m.i++; m.hasta = Math.min(m.fin, now + m.descanso * 6e4); } else { m.fase = "juego"; m.hasta = Math.min(m.fin, now + m.turno * 6e4); }
    S.poner("maraton", m); const j = juego(m.orden[m.i % m.orden.length]);
    if (!aMano && j) { const t = m.fase === "descanso" ? `Maratón: toca descansar ${m.descanso} minutos.` : `Maratón: es el turno de ${j.nombre}.`; root.aviso(t, "var(--accent)"); root.RexVivos?.avisoWindows?.(t); }
    vigilar();
  }
  function resumen() {
    const m = M(); if (!m) return; S.poner("maraton", null); clearTimeout(relojM); root.RexHerramientas?.ponerLimite();
    const l = Object.entries(m.jugado).map(([id, min]) => [juego(id), min]).filter(x => x[0]).sort((a, b) => b[1] - a[1]), t = l.reduce((a, x) => a + x[1], 0);
    if (t >= 30) { S.premio("maraton", 30, "Terminaste un maratón"); root.RexVivos?.confeti(); }
    const a = S.leer("maratones", []); a.unshift({ t: m.empezo, min: t, n: l.length }); S.poner("maratones", a.slice(0, 20));
    flotante(`<h3>Fin del maratón</h3><p>${t ? `Jugaste ${horas(t)} en ${l.length} ${l.length === 1 ? "juego" : "juegos"}.` : "Esta vez no abriste ningún juego."}</p>${l.map(([j, min]) => `<div class="rs-nota">${cara(j)}<div><b data-no-traducir>${esc(j.nombre)}</b><p>${horas(min)}</p></div></div>`).join("")}<div class="botones"><button class="boton" data-x>Cerrar</button></div>`);
    S.repintar("maraton");
  }
  function vigilar() { // el paso de turno sale solo, aunque la Sala no esté a la vista
    clearTimeout(relojM); const m = M(); if (!m) return; root.RexHerramientas?.ponerLimite();
    // Con el juego abierto no se pasa de turno a la fuerza: el aviso sale encima y se pasa al cerrarlo.
    relojM = setTimeout(() => (jugando.size && M()?.fase === "juego" ? vigilar() : pasar()), Math.max(1000, Math.min(m.hasta - Date.now(), 6e5) + 500));
    if (m.hasta > Date.now() + 6e5) { clearTimeout(relojM); relojM = setTimeout(vigilar, 6e5); }
  }
  // Lo que hay que avisar encima del juego durante un maratón (lo usa el límite de tiempo).
  S.turno = () => { const m = M(); if (!m || m.fase !== "juego") return null; const sig = juego(m.orden[(m.i + 1) % m.orden.length]); return { hasta: m.hasta, texto: m.hasta >= m.fin ? "Se acabó el maratón. Guarda tu partida." : m.orden.length > 1 && sig ? `Se acabó el turno. Descansa; después sigue ${sig.nombre}.` : "Se acabó el turno. Toca descansar." }; };

  /* ================= duelo de la semana ================= */
  // Puntos por hacer cosas distintas, no por horas: un día jugado vale igual con 10 minutos que con 6 horas.
  const semana = (d = new Date()) => { const x = new Date(d.getFullYear(), d.getMonth(), d.getDate()); x.setDate(x.getDate() - (x.getDay() + 6) % 7); return x; }; // lunes
  const RETOS = [["dias", "Días que jugaste", 10, 5], ["estrenos", "Juegos estrenados", 20, 2], ["terminados", "Juegos terminados", 40, 2], ["traducciones", "Traducciones puestas en un juego", 20, 2], ["notas", "Notas en el diario", 5, 4], ["sala", "Actividades distintas de la Sala", 5, 6]];
  const guardado = k => { try { return JSON.parse(localStorage.getItem(k)) || {}; } catch (e) { return {}; } };
  function marcar(que, id) { const k = dia(semana()), s = S.leer("semanas", {}), w = (s[k] = s[k] || {}); w[que] = w[que] || []; if (!w[que].includes(id)) w[que].push(id); for (const v of Object.keys(s).sort().slice(0, -8)) delete s[v]; S.poner("semanas", s); }
  function cuenta(perfil, lunes) {
    const s = guardado("rex.sala." + perfil), d = guardado("rex.dias." + perfil), w = s.semanas?.[dia(lunes)] || {}, fin = new Date(lunes); fin.setDate(fin.getDate() + 7);
    const n = { dias: 0, estrenos: w.estrenos?.length || 0, terminados: w.terminados?.length || 0, traducciones: w.traducciones?.length || 0, notas: (s.diario || []).filter(x => x.t >= lunes && x.t < fin).length, sala: w.sala?.length || 0 };
    for (let i = 0; i < 7; i++) { const x = new Date(lunes); x.setDate(x.getDate() + i); if (d[dia(x)]?.m > 0) n.dias++; }
    return { n, puntos: RETOS.reduce((a, [k, , p, tope]) => a + Math.min(n[k], tope) * p, 0) };
  }
  S.sumar({
    id: "duelo", grupo: "tuyo", nombre: "Duelo de la semana", texto: "Los perfiles de este PC compiten con retos, no con horas. Se reinicia cada lunes.",
    icono: "M6 4h12v4a6 6 0 0 1-12 0zM6 6H3v1a4 4 0 0 0 4 4M18 6h3v1a4 4 0 0 1-4 4M12 14v4M8 21h8",
    vivo: () => { const p = root.REX_APP?.perfil?.id; return p ? `Llevas ${cuenta(p, semana()).puntos} puntos` : ""; },
    montar(el) {
      const yo = root.REX_APP?.perfil, todos = root.REX_APP?.perfiles || (yo ? [yo] : []); if (!yo) { el.innerHTML = "<div class=\"tarjeta\"><p>Entra con un perfil para jugar.</p></div>"; return; }
      const lunes = semana(), pas = new Date(lunes); pas.setDate(pas.getDate() - 7);
      const t = todos.map(p => ({ p, a: cuenta(p.id, lunes), b: cuenta(p.id, pas) })).sort((x, y) => y.a.puntos - x.a.puntos), max = Math.max(1, ...t.map(x => x.a.puntos), ...(t.length === 1 ? [t[0].b.puntos] : [])), mio = t.find(x => x.p.id === yo.id), campeon = t.slice().sort((x, y) => y.b.puntos - x.b.puntos)[0], quedan = 7 - (new Date().getDay() + 6) % 7;
      const barra = (n, v, on) => `<div class="rs-duelo ${on ? "yo" : ""}"><b ${n.t ? "" : "data-no-traducir"}>${esc(n.t || n.p)}</b><div class="barra"><i style="width:${v / max * 100}%"></i></div><strong data-no-traducir>${v}</strong></div>`;
      el.innerHTML = `<div class="tarjeta"><h2>Esta semana</h2><p class="ayuda">${quedan === 1 ? "Hoy es el último día." : `Quedan ${quedan} días.`}${t.length > 1 && campeon.b.puntos ? ` La semana pasada ganó <b data-no-traducir>${esc(campeon.p.nombre)}</b> con ${campeon.b.puntos}.` : ""}</p>${t.length > 1 ? t.map(x => barra({ p: x.p.nombre }, x.a.puntos, x === mio)).join("") : barra({ t: "Esta semana" }, mio.a.puntos, true) + barra({ t: "La semana pasada" }, mio.b.puntos) + "<p class=\"ayuda\">Eres el único perfil de este PC, así que compites contra tu semana pasada. Crea otro perfil en Ajustes para jugar con alguien.</p>"}</div>
        <div class="tarjeta"><h2>Tus retos</h2>${RETOS.map(([k, n, p, tope]) => { const v = Math.min(mio.a.n[k], tope); return `<div class="rs-reto ${v >= tope ? "listo" : ""}"><span>${v >= tope ? "✓" : ""}</span><div><b>${n}</b><small>${p} puntos cada uno, hasta ${tope}</small></div><strong data-no-traducir>${v}/${tope}</strong></div>`; }).join("")}</div>`;
      if (mio.a.puntos >= 100) S.premio("duelo", 10, "Vas fuerte en el duelo de la semana");
    },
    evento(que, d) {
      if (que === "juego-abierto" && d.juego && !d.juego.ultima_vez) marcar("estrenos", d.juego.id);
      if (que === "juego-terminado") marcar("terminados", d.juego.id);
      if (que === "traduccion-aplicada") marcar("traducciones", d.carpeta);
      if (que === "actividad") marcar("sala", d.cual);
      if (que === "juego-cerrado") { const m = M(); if (m && d.juego && m.orden.includes(d.juego.id)) { m.jugado[d.juego.id] = (m.jugado[d.juego.id] || 0) + (d.minutos || 0); S.poner("maraton", m); if (Date.now() >= m.fin - 6e4) resumen(); else if (m.fase === "juego" && Date.now() >= m.hasta) { pasar(); S.repintar("maraton"); } } }
    },
  });

  /* ================= ¿cuál suena mejor? ================= */
  S.sumar({
    id: "gustos", grupo: "tuyo", nombre: "¿Cuál suena mejor?", texto: "Compara dos traducciones de tu juego sin saber de quién es cada una. La que elijas se queda.",
    icono: "M4 5h9M8.5 3v2M11 5c-1 4-3.5 7-7 8.5M6 9c1.2 2 3 3.6 5 4.5M13 21l4-9 4 9M14.5 18h5",
    montar(el) {
      if (pocos(el, 1)) return; let vivo = true; this.salir = () => (vivo = false);
      const NOM = p => $(`#proveedores [data-p="${p}"]`)?.textContent || p, ops = Object.keys(PROV).filter(p => !PROV[p].clave || CLAVES[p]), g = S.leer("gustos", {});
      const inicio = (nota = "") => {
        el.innerHTML = `<div class="tarjeta">${nota ? `<p>${esc(nota)}</p>` : ""}<div class="rh-tres"><label>Juego <select class="entrada" data-j>${juegos().map(j => `<option value="${esc(j.id)}" ${j.id === g.juego ? "selected" : ""} data-no-traducir>${esc(j.nombre)}</option>`).join("")}</select></label><label>Comparar con <select class="entrada" data-p>${ops.map(p => `<option value="${p}" ${p === g.con ? "selected" : ""} data-no-traducir>${esc(NOM(p))}</option>`).join("")}</select></label><label>Frases <select class="entrada" data-n><option>5</option><option selected>10</option><option>15</option></select></label></div><p class="ayuda">El juego tiene que estar traducido con REX. Aparecen los traductores que puedes usar ahora: los que piden clave salen cuando la pones en Traducir.</p><button class="boton" data-ya>Empezar</button></div>`;
        $("[data-ya]", el).onclick = async () => { const j = juego($("[data-j]", el).value), con = $("[data-p]", el).value, n = +$("[data-n]", el).value; Object.assign(g, { juego: j.id, con }); S.poner("gustos", { juego: j.id, con }); preparar(j, con, n); };
      };
      const preparar = async (j, con, n) => {
        el.innerHTML = `<div class="tarjeta rs-final"><h2>Preparando frases…</h2><p>El otro traductor está haciendo su versión. Puede tardar un poco.</p><div class="esqueleto" style="width:60%"></div></div>`;
        const L = idiomas(), vistas = S.leer("gustosVistas", {})[j.id] || [];
        try {
          const f = await inv("gustos_frases", { carpeta: j.carpeta, ...L, cuantas: n, vistas }); if (!vivo) return;
          if (!f.length) return inicio(vistas.length ? "Ya comparaste todas las frases que se pueden de este juego." : "No encontré frases traducidas de este juego. Tradúcelo primero, con los mismos idiomas que tienes puestos en Traducir.");
          const o = await inv("gustos_otra", { cfg: cfgDe(con), ...L, textos: f.map(x => x[0]) }); if (!vivo) return;
          const l = f.map(([t, a], i) => ({ t, a, b: o[i] })).filter(x => x.b && x.b.toLowerCase() !== x.a.toLowerCase());
          if (!l.length) return inicio("Los dos traductores dijeron lo mismo. Prueba con otro."); jugarlo(j, con, l, L);
        } catch (e) { if (vivo) { inicio(); mal(e); } }
      };
      const jugarlo = (j, con, l, L) => {
        let i = 0, otra = 0, cambios = 0, espera = false; const paso = () => {
          espera = false;
          if (i >= l.length) return final(); const x = l[i], voltea = Math.random() < .5, v = voltea ? [x.b, x.a] : [x.a, x.b];
          el.innerHTML = `<p class="rs-marca">${i + 1} de ${l.length}</p><div class="tarjeta rs-frase"><small>En el juego</small><p data-no-traducir>${esc(x.t)}</p></div><div class="rs-versiones">${v.map((s, k) => `<button class="tarjeta flota" data-k="${k}" data-no-traducir>${esc(s)}</button>`).join("")}</div><div class="botones rs-centro rs-arriba"><button class="boton sec" data-igual>Me da igual</button></div>`;
          const sigue = async k => {
            if (espera) return; espera = true;
            const nueva = k != null && (k === 0) === voltea; i++; const g2 = S.leer("gustosVistas", {}); g2[j.id] = [...(g2[j.id] || []), x.t].slice(-400); S.poner("gustosVistas", g2);
            if (nueva) { otra++; try { await inv("gustos_elegir", { ...L, texto: x.t, traduccion: x.b }); cambios++; } catch (e) { mal(e); } } else if (k == null) otra += .5; if (vivo) paso();
          };
          $$("[data-k]", el).forEach(b => (b.onclick = () => sigue(+b.dataset.k))); $("[data-igual]", el).onclick = () => sigue(null);
        };
        const final = () => {
          const m = l.length - otra, p = NOM(con); S.premio("mejor-frase", 10, "Mejoraste la traducción de tu juego");
          el.innerHTML = `<div class="tarjeta rs-final"><h2>${otra > m ? `Prefieres a <span data-no-traducir>${esc(p)}</span>` : otra < m ? "Prefieres la que ya tenías" : "Empate"}</h2><p><span data-no-traducir>${esc(p)}</span>: ${num(otra)}. La que ya tenías: ${num(m)}.</p>${cambios ? `<p>${cambios === 1 ? "Cambié 1 frase" : `Cambié ${cambios} frases`} por la que elegiste. Falta ponerlas en el juego.</p>` : ""}${otra > m * 1.5 ? `<p class="ayuda">Si te sigue pasando, elige ese traductor en Traducir.</p>` : ""}<div class="botones rs-centro">${cambios ? "<button class=\"boton\" data-pon>Ponerlas en el juego</button>" : ""}<button class="boton sec" data-o>Otra ronda</button></div></div>`;
          $("[data-o]", el).onclick = () => inicio(); const b = $("[data-pon]", el); if (b) b.onclick = async () => { b.disabled = true; try { root.aviso(await inv("traduccion_aplicar", { carpeta: j.carpeta, ...L }), "var(--ok)"); root.REX_EVENTO?.("traduccion-aplicada", { carpeta: j.carpeta }); b.remove(); } catch (e) { b.disabled = false; mal(e); } };
        };
        paso();
      };
      inicio();
    },
  });

  root.RexSalaJuegos = { cuenta, semana, vigilar };
  setTimeout(vigilar, 4000); // un maratón sigue aunque se cierre REX
})(window);
