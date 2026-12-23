// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Pestaña «Mods» de cada juego: agregar, encender, ordenar, quitar y volver al juego original.
// REX no trae ni descarga mods; solo coloca el archivo que el jugador bajó y guarda copia de lo que cambia.
(() => {
  "use strict";
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);
  const caja = $("#modsPanel");
  let j = null, v = null, ocupado = "", turno = 0;
  const peso = b => (b >= 1073741824 ? (b / 1073741824).toFixed(1).replace(".", ",") + " GB" : b >= 1048576 ? mb(b) : Math.max(1, Math.round(b / 1024)) + " KB");
  const E = s => esc(tr(s));

  async function abrir(juego) {
    if (!juego) return;
    if (j?.id !== juego.id) { v = null; j = juego; }
    if (!TAURI) { caja.innerHTML = `<div class="tarjeta"><h2>Mods</h2><p class="ayuda">${E("Modo demostración: abre REX con «npm run dev».")}</p></div>`; return; }
    if (!ocupado) await cargar();
    else if (!v) caja.innerHTML = `<div class="tarjeta"><h2>Mods</h2><p class="ayuda">${E("Espera a que termine el mod anterior.")}</p></div>`;
  }
  async function cargar() {
    const yo = ++turno, id = j.id;
    if (!v) caja.innerHTML = `<div class="tarjeta"><h2>Mods</h2><p class="ayuda">${E("Mirando el juego…")}</p></div>`;
    try { const n = await invoke("mods_ver", { carpeta: j.carpeta }); if (yo !== turno || j.id !== id) return; v = n; pintar(); }
    catch (e) { if (yo === turno) caja.innerHTML = `<div class="tarjeta"><h2>Mods</h2><p class="ayuda">${esc(String(e))}</p></div>`; }
  }

  /* ---------- acciones ---------- */
  // Todas pasan por aquí: juego cerrado, un aviso de «trabajando» y la lista al día al terminar.
  async function hacer(texto, fn, toca = true) {
    if (ocupado) return;
    const de = j; ocupado = texto; pintar();
    try {
      if (toca && !await RexDialogo.juegoCerrado(de.carpeta, { texto: tr("Ciérralo antes de cambiar sus mods: con el juego abierto, Windows no deja tocar sus archivos.") })) return;
      const r = await fn(de);
      if (Array.isArray(r) && r.length) aviso(r.join(" "), "var(--warn)");
    } catch (e) { aviso(String(e?.message || e), "var(--bad)"); }
    finally { ocupado = ""; await cargar(); }
  }
  // Una vez por juego: en línea o con antitrampas. Avisa y decide el jugador.
  async function riesgo(de) {
    const L = v?.en_linea, a = v?.antitrampas || [];
    if (!L && !a.length) return true;
    const k = "rex.mods.riesgo." + de.id; if (localStorage.getItem(k)) return true;
    const si = await RexDialogo.preguntar({
      titulo: L ? `${tr("Mods solo sin conexión: no los uses en")} ${L.juego}` : tr("Este juego trae antitrampas"),
      texto: [L ? tr(L.texto) : tr("Jugar en línea con mods puede hacer que bloqueen tu cuenta. Úsalos solo sin conexión."), a.length ? `${tr("Antitrampas que vi:")} ${a.join(", ")}. ${tr("REX no lo toca ni lo esquiva.")}` : ""].filter(Boolean).join("\n\n"),
      si: tr("Entiendo, poner mods"), no: tr("Ahora no"),
    });
    if (si) localStorage.setItem(k, "1");
    return si;
  }
  async function agregarUno(de, origen, destino) {
    let r;
    try { r = await invoke("mods_agregar", { carpeta: de.carpeta, origen, destino: destino || null }); }
    catch (e) {
      e = String(e);
      if (destino || !e.includes("elegirla tú")) throw e;
      if (!await RexDialogo.preguntar({ titulo: tr("No sé dónde va este mod"), texto: `${e}\n\n${tr("Al quitar el mod, REX devuelve lo que hubiera en esa carpeta.")}`, si: tr("Elegir la carpeta"), no: tr("Cancelar") })) return;
      const d = await TAURI.dialog.open({ directory: true, title: tr("¿En qué carpeta del juego va?"), defaultPath: de.carpeta });
      return d ? agregarUno(de, origen, d) : undefined;
    }
    if (r.peligros.length && !await RexDialogo.preguntar({ titulo: `${tr("Ojo con")} «${r.nombre}»`, texto: `${tr("Trae cosas que un mod normal no suele traer:")}\n${r.peligros.map(p => "• " + p).join("\n")}\n\n${tr("Si no confías en la página de donde lo bajaste, no lo pongas.")}`, si: tr("Ponerlo igual"), no: tr("Dejarlo apagado"), peligro: true })) return [`«${r.nombre}» ${tr("quedó en la lista, apagado.")}`];
    const a = await invoke("mods_activar", { carpeta: de.carpeta, id: r.id, si: true });
    aviso(v?.puestos === false ? `«${r.nombre}» ${tr("agregado. Enciende «Jugar con mods» para usarlo.")}` : `«${r.nombre}» ${tr("puesto en el juego")}`);
    return a;
  }
  const agregar = rutas => hacer(tr("Poniendo el mod…"), async de => {
    if (!await riesgo(de)) return;
    const a = []; for (const r of rutas) a.push(...(await agregarUno(de, r) || []));
    return a;
  });
  async function elegir(carpeta) {
    const r = await TAURI.dialog.open(carpeta ? { directory: true, title: tr("Elige la carpeta del mod") } : { multiple: true, title: tr("Elige el mod que descargaste") });
    if (r) agregar([].concat(r));
  }
  const encender = (m, si) => hacer(tr(si ? "Poniendo el mod…" : "Quitando el mod…"), async de => (si && !await riesgo(de) ? null : invoke("mods_activar", { carpeta: de.carpeta, id: m.id, si })));
  const todos = si => hacer(tr(si ? "Poniendo los mods…" : "Dejando el juego como el original…"), async de => {
    if (si && !await riesgo(de)) return;
    const r = await invoke("mods_todos", { carpeta: de.carpeta, si });
    aviso(tr(si ? "Mods puestos" : "Mods apagados: el juego está como el original")); return r;
  });
  function mover(i, d) {
    const o = v.mods.map(m => m.id); [o[i], o[i + d]] = [o[i + d], o[i]];
    hacer(tr("Cambiando el orden…"), de => invoke("mods_ordenar", { carpeta: de.carpeta, orden: o }));
  }
  async function borrar(m) {
    if (!await RexDialogo.preguntar({ titulo: `${tr("¿Borrar")} «${m.nombre}»?`, texto: tr("Se quita del juego y se borra de REX. El juego recupera sus archivos originales. Si solo quieres dejar de usarlo, apágalo."), si: tr("Borrar"), no: tr("Cancelar"), peligro: true })) return;
    hacer(tr("Quitando el mod…"), de => invoke("mods_borrar", { carpeta: de.carpeta, id: m.id }));
  }

  /* ---------- pantalla ---------- */
  const ico = d => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
  const sw = (on, que, k) => `<button class="switch ${on ? "on" : ""}" role="switch" aria-checked="${on}" aria-label="${esc(que)}" ${k} ${ocupado ? "disabled" : ""}></button>`;
  const dis = () => (ocupado ? "disabled" : "");
  function fila(m, i) {
    const n = v.mods.length, pierde = v.choques.filter(c => c.pierde === m.nombre), gana = v.choques.filter(c => c.gana === m.nombre);
    const choque = [
      ...gana.map(c => `<small class="mods-gana">${E("Gana a")} «${esc(c.pierde)}» ${E("en")} ${c.cuantos === 1 ? esc(c.ejemplo) : `${c.cuantos} ${E("archivos")}`}</small>`),
      ...pierde.map(c => `<small class="prep-ojo">«${esc(c.gana)}» ${E("le gana en")} ${c.cuantos === 1 ? esc(c.ejemplo) : `${c.cuantos} ${E("archivos")}`}. ${E("Súbelo si prefieres este.")}</small>`)].join("");
    return `<li class="mods-fila ${m.activo && v.puestos ? "" : "mods-off"}">
      <div class="mods-orden"><button data-sube="${i}" aria-label="${E("Subir")} ${esc(m.nombre)}" ${i === 0 ? "disabled" : dis()}>${ico("M6 15l6-6 6 6")}</button><button data-baja="${i}" aria-label="${E("Bajar")} ${esc(m.nombre)}" ${i === n - 1 ? "disabled" : dis()}>${ico("M6 9l6 6 6-6")}</button></div>
      <div class="mods-txt"><b>${esc(m.nombre)}</b><small>${m.archivos === 1 ? E("1 archivo") : `${m.archivos} ${E("archivos")}`} · ${peso(m.bytes)} · ${m.donde === "carpeta del juego" ? E(m.donde) : `${E("carpeta")} «${esc(m.donde)}»`}</small>${choque}${m.ojo.map(o => `<small class="prep-ojo">⚠ ${esc(tr(o))}</small>`).join("")}</div>
      <button class="mods-quitar" data-borrar="${i}" aria-label="${E("Borrar")} ${esc(m.nombre)}" title="${E("Borrar")}" ${dis()}>${ico("M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5")}</button>
      ${sw(m.activo, m.nombre, `data-si="${i}"`)}</li>`;
  }
  function pintar() {
    if (!v) return;
    const foco = caja.contains(document.activeElement) ? Object.entries(document.activeElement.dataset)[0] : null;
    const L = v.en_linea, n = v.mods.length, on = v.mods.filter(m => m.activo).length;
    const pag = (id, t) => `<button class="prep-ir" data-pagina="${id}">${E(t)}</button>`;
    const avisoLinea = L ? `<p class="mods-aviso"><b>${esc(L.juego)}:</b> ${E(L.texto)} ${L.paginas.map(p => pag(...p)).join(" · ")}</p>`
      : v.antitrampas.length ? `<p class="mods-aviso"><b>${esc(v.antitrampas.join(", "))}:</b> ${E("Este juego trae antitrampas. Usa los mods solo sin conexión: en línea te pueden bloquear la cuenta.")}</p>` : "";
    const estado = ocupado ? ocupado : !n ? "" : !v.puestos ? tr("Apagados: el juego está como el original.") : `${on} ${tr("de")} ${n} ${tr("encendidos")}`;
    caja.innerHTML = `
      <div class="tarjeta">
        <div class="mods-cab"><div><h2>${E("Mods de este juego")}</h2><p class="ayuda">${E(v.explica)}</p></div>
          ${n ? `<div class="mods-todo"><div><b id="modsTodoT">${E("Jugar con mods")}</b><small role="status">${esc(estado)}</small></div>${sw(v.puestos, tr("Jugar con mods"), "data-todos")}</div>` : ocupado ? `<small role="status">${esc(ocupado)}</small>` : ""}</div>
        ${avisoLinea}
        ${v.perdidos ? `<div class="mods-aviso mods-act"><span>${v.perdidos === 1 ? E("El juego cambió o borró 1 archivo de tus mods, seguramente al actualizarse.") : `${E("El juego cambió o borró archivos de tus mods, seguramente al actualizarse:")} ${v.perdidos}.`}</span><button class="boton sec mini2" data-reponer ${dis()}>${E("Volver a poner")}</button></div>` : ""}
        ${n ? `<ol class="mods-lista">${v.mods.map(fila).join("")}</ol>${n > 1 ? `<p class="ayuda">${E(v.orden)}</p>` : ""}`
          : `<div class="mods-vacio"><b>${E("Aún no hay mods")}</b><p>${E("Baja un mod de su página y agrégalo aquí, tal como viene: .zip, .7z, .rar, un archivo suelto o una carpeta. REX lo pone en su sitio y guarda lo que cambie, para que siempre puedas volver atrás.")}</p></div>`}
        <div class="botones"><button class="boton" data-agregar ${dis()}>＋ ${E("Agregar mod")}</button><button class="boton sec" data-carpeta ${dis()}>${E("Agregar una carpeta")}</button><button class="boton sec" data-pagina="${v.buscar}">${E("Buscar mods en internet")}</button></div>
        <p class="ayuda">${E("También puedes soltar el archivo aquí.")}</p>
      </div>
      ${v.cargadores.length ? `<div class="tarjeta"><h2>${E("Programas que usan los mods")}</h2><p class="ayuda">${E("Los hace otra gente, no REX. Bájalos de su página y agrégalos con «Agregar mod», igual que un mod.")}</p>
        ${v.cargadores.map(c => `<div class="mods-prog"><div><b>${esc(c.nombre)}</b><small>${E(c.para)}</small>${c.hace_falta ? `<small class="prep-ojo">${E("Un mod que encendiste lo necesita.")}</small>` : ""}</div>${c.listo ? `<strong class="etiqueta e-ok">${E("Puesto")}</strong>` : `<button class="boton ${c.hace_falta ? "" : "sec"} mini2" data-pagina="${c.id}">${E("Página oficial")}</button>`}</div>`).join("")}</div>` : ""}
      ${v.ajenos.length ? `<div class="tarjeta"><h2>${E("Mods que ya tenías")}</h2><p class="ayuda">${E("Los pusiste a mano o con otro programa. REX no los toca y no se apagan con «Jugar con mods».")}</p><p class="mods-ajenos">${v.ajenos.slice(0, 12).map(esc).join(" · ")}${v.ajenos.length > 12 ? ` ${E("y")} ${v.ajenos.length - 12} ${E("más")}` : ""}</p></div>` : ""}`;
    const c = (s, fn) => caja.querySelectorAll(s).forEach(b => (b.onclick = () => fn(b.dataset)));
    c("[data-agregar]", () => elegir(false)); c("[data-carpeta]", () => elegir(true));
    c("[data-todos]", () => todos(!v.puestos)); c("[data-reponer]", () => hacer(tr("Volviendo a poner los mods…"), de => invoke("mods_reponer", { carpeta: de.carpeta })));
    c("[data-si]", d => encender(v.mods[d.si], !v.mods[d.si].activo)); c("[data-sube]", d => mover(+d.sube, -1)); c("[data-baja]", d => mover(+d.baja, 1));
    c("[data-borrar]", d => borrar(v.mods[d.borrar])); c("[data-pagina]", d => invoke("mods_pagina", { id: d.pagina }).catch(e => aviso(String(e), "var(--bad)")));
    if (foco) caja.querySelector(`[data-${foco[0]}="${foco[1]}"]`)?.focus();
  }

  // Soltar archivos sobre la pestaña (app.js pregunta aquí primero). true = lo tomó.
  function soltar(rutas) {
    if (!v || !$("#pag-mods").classList.contains("visible")) return false;
    if (ocupado) aviso(tr("Espera a que termine el mod anterior."), "var(--warn)"); else agregar(rutas);
    return true;
  }
  window.RexMods = { abrir, soltar };
})();
