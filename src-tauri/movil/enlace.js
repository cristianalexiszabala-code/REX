// REX móvil · pasar juegos y partidas entre el PC y el celular, y mirar o cambiar la carpeta del juego.
// Solo en la app (en el navegador no hay juegos guardados). Los comandos están en enlace.rs y carpeta.rs.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R?.TAURI) return;
  const { $, esc, aviso, hoja } = R;
  const T = R.TAURI;
  const inv = (c, a) => T.core.invoke(c, a);
  const mb = b => b > 1e9 ? (b / 1e9).toFixed(1) + " GB" : b > 1e6 ? Math.round(b / 1e6) + " MB" : Math.max(1, Math.round(b / 1e3)) + " KB";
  // «save/file3.rmmzsave» → «Partida 3»; lo que no tenga número queda con su nombre.
  const partida = r => { const n = r.split("/").pop(), m = n.match(/^(?:file|save)0*(\d+)\./i); return m ? "Partida " + m[1] : n; };
  const cuando = m => m ? new Date(m).toLocaleString("es", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) : "no está";
  const pc = () => { const p = R.pc(); return p?.llave ? { base: p.base, llave: p.llave } : null; };
  const nombrePC = () => esc(R.pc()?.nombre || "el PC");
  const local = id => R.locales().find(j => j.id === id);

  // Pregunta con una hoja de REX (el confirm() del sistema a veces no sale en Android).
  // Devuelve la opción tocada, o null si se cierra.
  function preguntar(titulo, texto, botones) {
    return new Promise(listo => {
      hoja(`<h2>${titulo}</h2>${texto ? `<p class="ayuda">${texto}</p>` : ""}${botones.map(([a, t, c]) => `<button class="b ancho ${c || ""}" data-a="${a}">${t}</button>`).join("")}`, listo);
      [...document.querySelectorAll("dialog.hoja")].pop().addEventListener("close", () => setTimeout(() => listo(null), 0));
    });
  }
  function hayPC() {
    if (pc()) return true;
    preguntar("Falta conectar el PC", "Abre REX en el PC, enciende el teléfono en Celular y empareja con el PIN.", [["ir", "Conectar con mi PC", "primario"]]).then(a => a && R.mostrarConectar());
    return false;
  }

  /* ---------------- ventana y barra de avance (rex-pase.js dibuja el celular y el PC) ---------------- */
  const caja = document.createElement("div");
  caja.id = "pase"; caja.hidden = true; caja.setAttribute("role", "status");
  caja.innerHTML = `<div class="pt"><button class="anim" aria-label="Ver el envío en grande"></button><b></b><small></small><button class="b x" aria-label="Cancelar el envío">✕</button><div class="barraProg"><i></i></div>
    <div class="bts"><button class="b primario seguir">Seguir usando REX</button><button class="b cancelar">Cancelar</button></div></div>`;
  document.body.appendChild(caja);
  const anim = caja.querySelector(".anim"), seguir = caja.querySelector(".seguir"), texto = caja.querySelector("small");
  let dibujo = null, va = { sentido: "al-pc", fase: "espera", p: 0 }, muestra = null;
  let son = null;
  const conSonido = () => { try { return JSON.parse(localStorage.getItem("rex.movil.ajustes") || "{}").sonido !== false; } catch { return true; } };
  const poner = c => { Object.assign(va, c); dibujo?.poner(va); son?.(va); };
  // Grande en el centro, o encogida a la barra de abajo.
  function ver(grande) {
    caja.classList.toggle("grande", grande); document.body.classList.toggle("pase-grande", grande);
    anim.disabled = grande; dibujo?.quitar();
    dibujo = window.RexPase?.montar(anim, { mini: !grande }); dibujo?.poner(va);
    if (grande && document.body.classList.contains("tele")) seguir.focus();
  }
  function cerrar() {
    caja.hidden = true; dibujo?.quitar(); dibujo = null;
    caja.classList.remove("grande"); document.body.classList.remove("con-pase", "pase-grande");
  }
  const cancelar = () => { texto.textContent = "Cancelando…"; inv("transferencia_cancelar"); };
  caja.querySelector(".x").onclick = caja.querySelector(".cancelar").onclick = cancelar;
  seguir.onclick = () => ver(false);
  caja.querySelector(".pt").onclick = e => { if (!caja.classList.contains("grande") && !e.target.closest(".x,.bts")) ver(true); };
  // El botón «atrás» encoge la ventana: no cancela ni sale.
  window.REX_PASE_ATRAS = () => { if (caja.hidden || !caja.classList.contains("grande")) return false; ver(false); return true; };
  T.event.listen("traer-avance", ({ payload: a }) => {
    if (caja.hidden || va.fase === "listo" || va.fase === "error") return;
    const ahora = performance.now();
    if (a.espera) { poner({ fase: "espera" }); return texto.textContent = "Acepta el juego en la pantalla del PC…"; }
    const p = a.total ? a.hechos / a.total : 0;
    caja.style.setProperty("--p", p); poner({ fase: "pasando", p });
    if (a.total && a.hechos >= a.total) return texto.textContent = "Terminando de guardar…";
    if (!muestra || a.hechos < muestra.b) muestra = { t: ahora, b: a.hechos, v: 0 };
    if (ahora - muestra.t > 1500) {
      const v = (a.hechos - muestra.b) / ((ahora - muestra.t) / 1000);
      muestra = { t: ahora, b: a.hechos, v: muestra.v ? muestra.v * .6 + v * .4 : v };
    }
    const falta = muestra.v > 0 ? (a.total - a.hechos) / muestra.v : 0;
    texto.textContent = `${mb(a.hechos)} de ${mb(a.total)}${muestra.v ? ` · ${(muestra.v / 1e6).toFixed(1)} MB/s · ${falta < 60 ? "menos de 1 min" : Math.ceil(falta / 60) + " min"}` : ""}`;
  });
  // Deja ver cómo acabó (con la pantalla apagada no se espera).
  const verFinal = fase => { poner({ fase }); return document.hidden ? null : new Promise(r => setTimeout(r, 1200)); };
  async function pasando(titulo, fn, sentido) {
    if (!caja.hidden) return aviso("Ya se está pasando un juego. Espera a que termine.", true);
    let luz = null;
    const encender = async () => { try { if (!document.hidden) luz = await navigator.wakeLock.request("screen"); } catch {} };
    document.addEventListener("visibilitychange", encender); encender();
    caja.querySelector("b").textContent = titulo; texto.textContent = "Preparando…";
    caja.style.setProperty("--p", 0); muestra = null; va = { sentido, fase: "espera", p: 0 };
    son = conSonido() ? window.RexPase?.sonidos(sentido === "al-celular") : null;
    caja.hidden = false; document.body.classList.add("con-pase"); ver(true);
    try {
      const r = await fn();
      texto.textContent = "✓ Listo"; caja.style.setProperty("--p", 1); await verFinal("listo");
      return r;
    }
    catch (e) { texto.textContent = "Se detuvo"; await verFinal("error"); aviso(String(e), true); }
    finally {
      cerrar();
      document.removeEventListener("visibilitychange", encender); luz?.release?.().catch(() => {});
    }
  }
  // Las partidas tardan un suspiro: se ve el dibujo chico junto al aviso, hacia donde fueron.
  async function volar(sentidos) {
    if (!window.RexPase || !sentidos.length || !caja.hidden) return;
    document.querySelector("#paseVuelo")?.remove();
    const d = document.createElement("div"); d.id = "paseVuelo"; document.body.appendChild(d);
    const x = window.RexPase.montar(d, { mini: true });
    const suena = conSonido() ? window.RexPase.SON : null;
    suena?.empezar();
    for (const sentido of sentidos) {
      x.poner({ sentido, fase: "pasando", p: 0 }); await new Promise(r => setTimeout(r, 60));
      x.poner({ sentido, fase: "pasando", p: 1 }); await new Promise(r => setTimeout(r, 1500));
    }
    suena?.listo(); d.remove();
  }

  /* ---------------- juegos ---------------- */
  const APK = "¿Juegas la versión Android oficial (el APK)? Android encierra sus partidas dentro de esa app y REX no puede leerlas. Para compartirlas, juega dentro de REX la versión de PC del juego.";
  // «Solo las partidas»: el jugador ya bajó el juego por su cuenta en el teléfono.
  function soloPartidas(id, nombre) {
    const n = llano(nombre), l = R.locales().filter(j => !j.pc).map(j => [llano(j.nombre) === n ? 2 : llano(j.nombre).includes(n) || n.includes(llano(j.nombre)) ? 1 : 0, j]).sort((a, b) => b[0] - a[0]);
    hoja(`<h2>¿Cuál es en este teléfono?</h2><p class="ayuda">Elige tu copia de «${esc(nombre)}». Puede venir de otra descarga: REX revisa que las partidas sirvan antes de pasarlas.</p>
      <div class="lista filas">${l.map(([p, j]) => `<button class="b ancho" data-a="u:${esc(j.id)}">${p ? "⭐ " : ""}${esc(j.nombre)}</button>`).join("") || '<p class="ayuda">No tienes juegos sin unir en el teléfono. Agrégalo en la pestaña Teléfono (.zip, .7z o .exe) y vuelve aquí.</p>'}</div>
      <p class="ayuda">${APK}</p>`, async a => {
      const j = local(a.slice(2)); if (!j) return;
      try { await inv("juego_enlazar", { id: j.id, pcId: id, nombre, auto: true }); await R.recargar(); partidas(j); } catch (e) { aviso(String(e), true); }
    });
  }
  async function traer(id, nombre) {
    if (!hayPC()) return;
    const ya = R.locales().find(j => j.pc?.id === id);
    let conPartidas = true;
    if (!ya) {
      const a = await preguntar("¿Qué quieres pasar al teléfono?", `«${esc(nombre)}»`,
        [["todo", "📦 El juego y mis partidas", "primario"], ["juego", "🎮 Solo el juego (empezar de cero)"], ["partidas", "💾 Solo mis partidas (ya tengo el juego aquí)"]]);
      if (!a) return;
      if (a === "partidas") return soloPartidas(id, nombre);
      conPartidas = a === "todo";
    }
    if (ya) {
      const a = await preguntar(`«${esc(nombre)}» ya está en el teléfono`, "Al actualizar, tus partidas del teléfono no se tocan.",
        [["partidas", "🔄 Solo las partidas", "primario"], ...(ya.motor === "renpy" ? [] : [["archivos", "⬇ Actualizar los archivos del juego"]])]);
      if (a === "partidas") return partidas(ya);
      if (a !== "archivos") return;
    }
    const j = await pasando(`📲 ${nombre}`, () => inv("juego_traer", { pc: pc(), id, local: ya?.id || null }), "al-celular");
    if (!j) return;
    await portada(j, id);
    if (!ya) await R.devolver(j.id);
    await R.recargar();
    if (!ya && conPartidas) await alDia(j.id, "traer", true);
    if (!ya && !conPartidas) await inv("juego_enlazar", { id: j.id, pcId: null, nombre: null, auto: false }).catch(() => {});
    if (await preguntar(`✓ «${esc(j.nombre)}» está en el teléfono`, !conPartidas && !ya ? "Tus partidas del PC no se tocaron. Si algún día las quieres aquí: toca el juego › «Partidas con el PC»." : "Sus partidas se ponen al día solas antes y después de jugar, cuando el PC esté encendido.", [["jugar", "▶ Jugar ahora", "primario"]]) === "jugar") R.jugar(j.id);
  }
  async function portada(j, id) {
    if (j.portada) return;
    try {
      const r = await fetch(`${pc().base}/api/portada/${encodeURIComponent(id)}`, { headers: { Authorization: "Bearer " + pc().llave } });
      if (r.ok) await inv("juego_portada", { id: j.id, datos: await R.achicar(await r.arrayBuffer()) });
    } catch {}
  }
  async function llevar(j) {
    if (!hayPC()) return;
    const que = await preguntar(`¿Qué quieres enviar a ${nombrePC()}?`, `«${esc(j.nombre)}». El juego pesa ${mb(j.bytes)}: el PC te preguntará si lo aceptas y lo guardará en Documentos › REX › Juegos del celular.`,
      [["todo", "📦 El juego y mis partidas", "primario"], ["partidas", "💾 Solo mis partidas (el juego ya está en el PC)"]]);
    if (que === "partidas") return j.pc ? partidas(j) : unir(j);
    if (!que) return;
    const r = await pasando(`💻 ${j.nombre}`, () => inv("juego_llevar", { pc: pc(), id: j.id }), "al-pc");
    if (!r) return;
    await R.recargar();
    await alDia(j.id, "llevar", true);
    preguntar(`✓ «${esc(r.nombre || j.nombre)}» ya está en el PC`, r.aviso ? esc(r.aviso) : "Quedó en su biblioteca, con tus partidas.", []);
  }

  /* ---------------- partidas ---------------- */
  // callado = no molestar si no hubo cambios o el PC está apagado (se usa al entrar y salir del juego).
  async function alDia(id, solo, callado, choque, versiones) {
    if (!pc()) return null;
    try {
      const r = await inv("partidas_al_dia", { pc: pc(), id, solo: solo || null, choque: choque || null, versiones: !!versiones });
      if (r.distinto?.length) {
        if (await versionesDistintas(r.distinto)) return alDia(id, solo, callado, choque, true);
        // Dijo que no: que no vuelva a preguntar cada vez que juegue.
        if (local(id)?.pc?.auto) { await inv("juego_enlazar", { id, pcId: null, nombre: null, auto: false }); await R.recargar(); aviso("No se pasó nada. Puedes hacerlo a mano en «Partidas con el PC»."); }
        return r;
      }
      const t = [r.traidas && `${r.traidas} del PC`, r.llevadas && `${r.llevadas} al PC`].filter(Boolean).join(" y ");
      if (t) { aviso("🔄 Partidas al día: " + t); if (!callado) volar([r.traidas && "al-celular", r.llevadas && "al-pc"].filter(Boolean)); }
      else if (r.abierto) aviso("El juego está abierto en el PC: ciérralo para enviarle tus partidas.", true);
      else if (!callado && !r.choques.length) aviso("✓ Las partidas ya están iguales");
      R.recargar();
      return r;
    } catch (e) { if (!callado) aviso(String(e), true); return null; }
  }
  async function versionesDistintas(d) {
    return await preguntar("Tus dos copias del juego no son la misma versión", `${d.map(esc).join("<br>")}<br><br>Pasar una partida a una versión <b>más nueva</b> casi siempre funciona. A una más vieja puede fallar o perder cosas. De lo que se reemplace queda copia en la carpeta rex_copias.`,
      [["si", "Pasar las partidas igual"], ["no", "No pasar nada", "primario"]]) === "si";
  }
  async function resolver(id, choques) {
    const que = await preguntar("La misma partida avanzó en los dos lados", `${choques.map(r => esc(partida(r))).join(", ")}<br>¿Cuál quieres conservar? De la otra queda una copia en la carpeta rex_copias.`,
      [["nueva", "🕒 La más reciente", "primario"], ["pc", "💻 La del PC"], ["celular", "📱 La del teléfono"]]);
    return que ? alDia(id, null, false, que) : null;
  }
  // El límite no cuenta mientras hay una pregunta en pantalla.
  const conLimite = (p, ms) => Promise.race([p, new Promise(r => { const t = setInterval(() => { if (!document.querySelector("dialog.hoja[open]")) { clearInterval(t); r(null); } }, ms); })]);
  // Antes de jugar: trae lo nuevo del PC. Si el PC está apagado no se espera más de 4 s.
  async function antes(id) {
    const j = local(id); if (!j?.pc?.auto || !pc()) return;
    const vivo = await conLimite(R.pedir("/api/hola", undefined, { tiempo: 1500 }).then(() => true, () => false), 1600);
    if (!vivo) return;
    aviso("Mirando tus partidas del PC…");
    const r = await conLimite(alDia(id, "traer", true), 8000);
    if (r?.choques.length) await resolver(id, r.choques);
  }
  async function despues(id) {
    pronto();
    if (!local(id)?.pc?.auto) return;
    const r = await alDia(id, null, true);
    if (r?.choques.length) resolver(id, r.choques);
  }
  const ESTADO = { igual: "✓ iguales", traer: "⬇ nueva en el PC", llevar: "⬆ nueva en el teléfono", choque: "⚠ cambió en los dos" };
  async function partidas(j) {
    if (!hayPC()) return;
    j = local(j.id) || j;
    if (!j.pc) return unir(j);
    let c;
    aviso("Comparando las partidas…");
    try { c = await inv("partidas_comparar", { pc: pc(), id: j.id }); } catch (e) {
      const a = await preguntar("No pude comparar", esc(e), [["unir", "🔗 Elegir otro juego del PC"], ["otra", "↻ Probar otra vez", "primario"]]);
      if (a === "unir") unir(j); if (a === "otra") partidas(j);
      return;
    }
    const hay = e => c.filas.some(f => f.estado === e);
    hoja(`<h2>🔄 Partidas con el PC</h2><p class="ayuda">Unido con «${esc(j.pc.nombre)}» de ${nombrePC()}.${c.abierto ? " <b>El juego está abierto en el PC.</b>" : ""}</p>
      ${c.distinto?.length ? `<p class="ayuda">⚠️ Las dos copias no son la misma versión: ${c.distinto.map(esc).join("; ")}. REX te pregunta antes de pasar algo.</p>` : ""}
      <div class="lista filas">${c.filas.map(f => `<div class="fila-p ${f.estado}"><b>${esc(partida(f.r))}</b><small>${ESTADO[f.estado]}</small><small>📱 ${cuando(f.cel)} · 💻 ${cuando(f.pc)}</small></div>`).join("") || '<p class="ayuda">Aún no hay partidas en ninguno de los dos.</p>'}</div>
      ${c.filas.length ? '<button class="b primario ancho" data-a="todo">🔄 Poner al día</button>' : ""}
      <div class="fila">${hay("traer") ? '<button class="b" data-a="traer">⬇ Solo traer</button>' : ""}${hay("llevar") ? '<button class="b" data-a="llevar">⬆ Solo llevar</button>' : ""}
      <button class="b" data-a="auto">${j.pc.auto ? "✓ Al día solas" : "Al día solas: no"}</button><button class="b" data-a="unir">🔗 Cambiar</button></div>`, async a => {
      if (a === "unir") return unir(j);
      if (a === "auto") {
        try { await inv("juego_enlazar", { id: j.id, pcId: null, nombre: null, auto: !j.pc.auto }); await R.recargar(); partidas(j); } catch (e) { aviso(String(e), true); }
        return;
      }
      const r = await alDia(j.id, a === "todo" ? null : a);
      if (r?.choques.length) resolver(j.id, r.choques);
    });
  }
  const llano = s => String(s).toLowerCase().normalize("NFD").replace(/[^a-z0-9]/g, "");
  async function unir(j) {
    let l;
    try { l = await R.invoke("biblioteca_listar"); } catch (e) { return aviso(String(e), true); }
    const n = llano(j.nombre), parecido = x => { const m = llano(x.nombre); return m === n ? 2 : m && n && (m.includes(n) || n.includes(m)) ? 1 : 0; };
    l = l.map(x => [parecido(x), x]).sort((a, b) => b[0] - a[0] || a[1].nombre.localeCompare(b[1].nombre));
    hoja(`<h2>¿Cuál es en el PC?</h2><p class="ayuda">Une «${esc(j.nombre)}» con el mismo juego del PC para compartir las partidas. Sirve aunque bajaras cada uno por separado: tiene que ser el mismo juego y el mismo motor.</p>
      <div class="lista filas">${l.map(([p, x]) => `<button class="b ancho" data-a="u:${esc(x.id)}">${p ? "⭐ " : ""}${esc(x.nombre)}</button>`).join("") || '<p class="ayuda">No hay juegos en la biblioteca del PC.</p>'}</div>
      ${j.pc ? '<button class="b peligro ancho" data-a="u:">Separar del PC</button>' : '<button class="b ancho" data-a="enviar">💻 No está: enviarlo al PC</button>'}
      <p class="ayuda">${APK}</p>`, async a => {
      if (a === "enviar") return llevar(j);
      const id = a.slice(2), x = l.find(y => y[1].id === id)?.[1];
      try { await inv("juego_enlazar", { id: j.id, pcId: id, nombre: x?.nombre || "", auto: true }); await R.recargar(); id ? partidas(j) : aviso("Separado del PC"); }
      catch (e) { aviso(String(e), true); }
    });
  }

  /* ---------------- carpeta del juego: mirar y cambiar ---------------- */
  const TIPO = { imagen: "🖼 Imágenes", audio: "🎵 Música y sonidos", video: "🎬 Videos", texto: "📝 Textos y datos", cifrado: "🔒 Cifrados", otro: "📦 Otros" };
  const ICONO = { carpeta: "📁", imagen: "🖼", audio: "🎵", video: "🎬", texto: "📝", cifrado: "🔒" };
  async function carpeta(j) {
    aviso("Mirando la carpeta…");
    let c; try { c = await inv("carpeta_analizar", { id: j.id }); } catch (e) { return aviso(String(e), true); }
    hoja(`<h2>📁 ${esc(j.nombre)}</h2><p class="ayuda">${c.archivos} archivos · ${mb(c.bytes)}</p>
      <div class="tipos">${c.tipos.sort((a, b) => b.b - a.b).map(t => `<div><span>${TIPO[t.t] || esc(t.t)}</span><i style="--p:${c.bytes ? t.b / c.bytes : 0}"></i><small>${t.n} · ${mb(t.b)}</small></div>`).join("")}</div>
      ${c.notas.map(n => `<p class="ayuda">${n.ok ? "✅" : "⚠️"} ${esc(n.t)}</p>`).join("")}
      ${c.ajustes ? '<button class="b primario ancho" data-a="ajustes">🎚 Ajustes del juego (experiencia, oro…)</button>' : ""}
      <button class="b ancho" data-a="ver">📂 Ver y cambiar archivos</button>`, a => a === "ajustes" ? ajustes(j) : explorar(j, ""));
  }
  async function explorar(j, r) {
    let l; try { l = await inv("carpeta_listar", { id: j.id, r }); } catch (e) { return aviso(String(e), true); }
    const MAX = 300;
    hoja(`<h2>📂 ${esc(r.split("/").pop() || j.nombre)}</h2><p class="ayuda">${esc(r || "Toca una carpeta, una imagen o un texto.")}</p>
      ${r ? '<button class="b ancho" data-a="subir">↩ Subir una carpeta</button>' : ""}
      <div class="lista filas">${l.slice(0, MAX).map((x, i) => `<button class="archivo" data-a="f:${i}"><span>${ICONO[x.t] || "📄"}</span><b>${esc(x.n)}</b><small>${x.cambiado ? "✏️ cambiado · " : ""}${x.t === "carpeta" ? "" : mb(x.b)}</small></button>`).join("") || '<p class="ayuda">Vacía.</p>'}</div>
      ${l.length > MAX ? `<p class="ayuda">Se muestran ${MAX} de ${l.length}.</p>` : ""}`, a => {
      if (a === "subir") return explorar(j, r.split("/").slice(0, -1).join("/"));
      const x = l[+a.slice(2)];
      if (x.t === "carpeta") return explorar(j, x.r);
      if (x.t === "imagen" || x.t === "texto") return abrir(j, x, r);
      aviso("Ese archivo no se puede abrir aquí."); explorar(j, r);
    });
  }
  async function abrir(j, x, r) {
    let f; try { f = await inv("archivo_leer", { id: j.id, r: x.r }); } catch (e) { aviso(String(e), true); return explorar(j, r); }
    const img = f.tipo === "imagen";
    let texto = f.texto;
    hoja(`<h2>${img ? "🖼" : "📝"} ${esc(x.n)}</h2>
      ${img ? `<img class="previa" src="${esc(f.datos)}" alt=""><p class="ayuda">${esc(f.medida || "")} · Usa otra imagen del mismo tamaño para que no se vea corrida.</p><button class="b primario ancho" data-a="cambiar">🔁 Cambiar por otra imagen</button>`
        : `<textarea id="editorTexto" spellcheck="false" ${f.editable ? "" : "readonly"}></textarea>${f.editable ? '<button class="b primario ancho" data-a="guardar">💾 Guardar</button>' : '<p class="ayuda">Este texto se puede leer, pero no guardar: usa una codificación antigua y se dañaría.</p>'}`}
      <div class="fila">${x.cambiado ? '<button class="b" data-a="original">↩ Volver al original</button>' : ""}<button class="b" data-a="volver">Volver a la carpeta</button></div>`, async a => {
      try {
        if (a === "guardar") aviso(await inv("archivo_guardar", { id: j.id, r: x.r, texto }));
        if (a === "original") aviso(await inv("archivo_original", { id: j.id, r: x.r }));
        if (a === "cambiar") {
          const datos = await elegirImagen(f.medida, x.n);
          if (datos) aviso(await inv("archivo_imagen", { id: j.id, r: x.r, datos }));
        }
      } catch (e) {
        aviso(String(e), true);
        if (a === "guardar") return abrirCon(j, x, r, texto); // no perder lo escrito
      }
      explorar(j, r);
    });
    const t = $("#editorTexto"); if (t) { t.value = texto; t.oninput = () => (texto = t.value); }
  }
  async function abrirCon(j, x, r, texto) { await abrir(j, x, r); const t = $("#editorTexto"); if (t) { t.value = texto; t.dispatchEvent(new Event("input")); } }
  // La imagen nueva se ajusta al tamaño y formato de la que reemplaza: el juego recorta por píxeles.
  async function elegirImagen(medida, nombre) {
    const ruta = await inv("plugin:dialog|open", { options: { multiple: false, directory: false, filters: [{ name: "Imagen", extensions: ["png", "jpg", "jpeg", "webp", "gif", "bmp"] }] } });
    if (!ruta) return null;
    const bmp = await createImageBitmap(new Blob([await inv("imagen_leer", { ruta: typeof ruta === "string" ? ruta : ruta.path })]));
    const [w, h] = (medida || "").split("×").map(n => parseInt(n, 10));
    const c = document.createElement("canvas"); c.width = w || bmp.width; c.height = h || bmp.height;
    c.getContext("2d").drawImage(bmp, 0, 0, c.width, c.height); bmp.close?.();
    const mime = /\.jpe?g$/i.test(nombre) ? "image/jpeg" : /\.webp$/i.test(nombre) ? "image/webp" : "image/png";
    return c.toDataURL(mime, .95);
  }
  async function ajustes(j) {
    let a; try { a = await inv("ajustes_leer", { id: j.id }); } catch (e) { return aviso(String(e), true); }
    const grupo = (k, t) => `<h3>${t}</h3><div class="fila">${[1, 2, 5, 10].map(n => `<button class="b${a[k] === n ? " primario" : ""}" data-k="${k}" data-n="${n}">${n === 1 ? "Normal" : "×" + n}</button>`).join("")}</div>`;
    const si = (k, t) => `<label class="marca"><input type="checkbox" data-k="${k}" ${a[k] ? "checked" : ""}> ${t}</label>`;
    hoja(`<h2>🎚 Ajustes del juego</h2><p class="ayuda">Cambian los datos del juego, no tus partidas. Con «Normal» todo vuelve a como venía.</p>
      ${grupo("exp", "Experiencia al ganar")}${grupo("oro", "Oro al ganar")}
      ${si("tiendas_gratis", "Tiendas gratis")}${si("enemigos_debiles", "Enemigos con la mitad de vida")}
      <button class="b primario ancho" data-a="poner">✓ Poner en el juego</button>`, async x => {
      if (x !== "poner") return;
      try { aviso(await inv("ajustes_poner", { id: j.id, ajustes: a })); } catch (e) { aviso(String(e), true); }
    });
    const d = [...document.querySelectorAll("dialog.hoja")].pop();
    d.addEventListener("click", e => {
      const b = e.target.closest("[data-n]"); if (!b) return;
      a[b.dataset.k] = +b.dataset.n;
      b.parentElement.querySelectorAll("button").forEach(x => x.classList.toggle("primario", x === b));
    });
    d.addEventListener("change", e => e.target.type === "checkbox" && (a[e.target.dataset.k] = e.target.checked));
  }

  // «Enviar al celular» desde el PC.
  async function ofrecido(j) {
    if (document.body.classList.contains("jugando")) return aviso(`El PC quiere enviarte «${j.nombre}». Sal del juego y búscalo en Juegos.`);
    if (await preguntar("El PC te envía un juego", `«${esc(j.nombre)}» se copiará a este teléfono.`, [["si", "📲 Recibir", "primario"]]) === "si") traer(j.id, j.nombre);
  }

  /* ---------------- partidas al día solas (al_dia.rs) ---------------- */
  let estado = null, reloj = 0, dando = false;
  const luego = new Set(); // «Después»: no volver a preguntar hasta abrir REX otra vez
  const jugando = () => document.body.classList.contains("jugando");
  async function anotar(mas) {
    const p = R.pc();
    const a = p?.llave ? { pc: { base: p.base, llave: p.llave, nombre: p.nombre || "" } } : { sinPc: true };
    try { estado = await inv("al_dia_config", { ...a, ...mas }); } catch {}
    dibujar();
  }
  const fecha = s => cuando(s ? s * 1000 : 0);
  function dibujar() {
    const t = $("#tarjetaPC"); if (!t) return;
    t.querySelector("#alDia")?.remove();
    if (!pc() || !estado) return;
    const u = estado.ultima || {}, n = (u.traidas || 0) + (u.llevadas || 0);
    const d = document.createElement("div"); d.id = "alDia";
    d.innerHTML = `<label class="marca"><input type="checkbox" data-ad="activo" ${estado.activo ? "checked" : ""}> Partidas al día solas</label>
      ${estado.activo ? `<p class="ayuda">${u.cuando ? `Última vez: ${fecha(u.cuando)}${n ? ` · ${n === 1 ? "1 partida" : n + " partidas"}` : ""}` : "Se hacen al llegar al wifi de la casa."}</p>
      ${u.error ? `<p class="ayuda">⚠️ ${esc(u.error)}</p>` : ""}<button class="b" data-ad="ya">🔄 Poner al día ahora</button>` : ""}
      ${(estado.pendientes || []).filter(p => !luego.has(p.clave)).map(p => {
        const v = p.tipo === "versiones", k = esc(p.clave);
        return `<p><b>${v ? "Tus dos copias no son la misma versión" : "Esta partida avanzó en los dos"}</b></p>
          <p class="ayuda"><span data-no-traducir>${esc(p.nombre)}${p.consola && p.consola !== "ps1" ? " · " + esc(p.carpeta) : ""}</span><br>📱 ${fecha(p.cel)} · 💻 ${fecha(p.pc)}${v ? p.detalle.map(x => "<br>" + esc(x)).join("") : ""}</p>
          <p class="ayuda">De lo que se reemplace queda una copia.</p>
          <div class="fila">${v ? `<button class="b" data-ad="pasar" data-k="${k}">Pasar igual</button><button class="b" data-ad="no" data-k="${k}">No pasar</button>`
            : `<button class="b" data-ad="celular" data-k="${k}">📱 La del celular</button><button class="b" data-ad="pc" data-k="${k}">💻 La del PC</button>`}<button class="b" data-ad="despues" data-k="${k}">Después</button></div>`;
      }).join("")}`;
    t.appendChild(d);
  }
  function pronto() { clearTimeout(reloj); reloj = setTimeout(() => ahora(), 3000); }
  async function ahora(solo, aMano) {
    if (!pc() || jugando()) return;
    if (dando) return pronto();
    dando = true;
    try {
      await anotar();
      const r = await inv("al_dia_ronda", { solo: solo || null });
      if (r.ocupada) pronto();
      const n = r.traidas + r.llevadas;
      if (n) { aviso(`🔄 ${n === 1 ? "1 partida" : n + " partidas"} al día`); R.recargar(); }
      else if (aMano) aviso(r.error || (r.pendientes ? "Hay partidas que elegir" : "✓ Las partidas ya están al día"), !!r.error);
      estado = await inv("al_dia_estado"); dibujar();
    } catch (e) { if (aMano) aviso(String(e), true); }
    finally { dando = false; }
  }
  async function contestar(clave, que) {
    try { estado = await inv("al_dia_resolver", { clave, que }); aviso("✓ Listo"); R.recargar(); }
    catch (e) { aviso(String(e), true); }
    dibujar();
  }
  // Antes de un juego de consola: trae lo nuevo. Si el PC está apagado no se espera.
  async function antesConsola(consola, serie) {
    if (!pc() || !estado?.activo) return;
    const vivo = await conLimite(R.pedir("/api/hola", undefined, { tiempo: 1500 }).then(() => true, () => false), 1600);
    if (!vivo) return;
    aviso("Mirando tus partidas del PC…");
    await conLimite(ahora(`${consola}:${serie}`), 8000);
    const p = estado?.pendientes?.find(x => x.tipo === "consola" && x.consola === consola && x.serie === serie && !luego.has(x.clave));
    if (!p) return;
    const que = await preguntar("Esta partida avanzó en los dos", `<span data-no-traducir>${esc(p.nombre)}</span><br>📱 ${fecha(p.cel)} · 💻 ${fecha(p.pc)}<br>De la otra queda una copia.`,
      [["celular", "📱 La del celular"], ["pc", "💻 La del PC"], ["despues", "Después"]]);
    if (que === "celular" || que === "pc") await contestar(p.clave, que); else luego.add(p.clave);
  }
  document.addEventListener("click", e => {
    const b = e.target.closest("button[data-ad]"); if (!b) return;
    const a = b.dataset.ad;
    if (a === "ya") { aviso("Poniendo al día…"); ahora(null, true); }
    else if (a === "despues") { luego.add(b.dataset.k); dibujar(); }
    else { b.disabled = true; contestar(b.dataset.k, a); }
  });
  document.addEventListener("change", e => { if (e.target.dataset?.ad === "activo") anotar({ activo: e.target.checked }).then(() => e.target.checked && pronto()); });
  document.addEventListener("visibilitychange", () => { if (!document.hidden) pronto(); });
  window.REX_AL_DIA = { pronto, antes: antesConsola, pintar: () => anotar(), consolas: l => anotar({ consolas: l }) };
  anotar().then(pronto);

  window.REX_ENLACE = { traer, llevar, partidas, carpeta, antes, despues, ofrecido, hayPC, pasando, pc };
})();
