// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Teclas de los juegos de Android (v0.40): guía de la primera vez y editor por juego.
// El editor pone las teclas encima de una foto del juego: se arrastran y se cambian. Rust: apk_teclas.rs.
"use strict";
(() => {
  const LETRA = { 32: "Espacio", 13: "Enter", 16: "Mayús", 17: "Ctrl", 160: "Mayús", 161: "Mayús der", 162: "Ctrl", 163: "Ctrl der", 8: "Retroceso", 45: "Insert", 46: "Supr", 186: "Ñ", 192: "º" };
  const letra = k => LETRA[k] || (k >= 112 && k <= 123 ? "F" + (k - 111) : k >= 96 && k <= 105 ? "Num " + (k - 96) : (k >= 48 && k <= 90) ? String.fromCharCode(k) : "Tecla " + k);
  // Tab, F8 y F9 son de REX; WASD y flechas, de la palanca; Esc cierra; Alt y Windows no se tocan.
  const NO = new Set([9, 27, 119, 120, 18, 91, 92, 164, 165, 87, 65, 83, 68, 37, 38, 39, 40]);

  const css = document.createElement("style");
  css.textContent = `
.rxk{position:relative;border-radius:12px;overflow:hidden;background:#0c0814;touch-action:none;user-select:none;cursor:crosshair}
.rxk img{display:block;width:100%;max-height:56vh;object-fit:fill;pointer-events:none}
.rxk.vacia{aspect-ratio:16/9;background:linear-gradient(160deg,#241a3a,#0e0a18)}
.rxk button{position:absolute;transform:translate(-50%,-50%);min-width:38px;height:38px;padding:0 9px;border-radius:19px;border:2px solid #fff;background:rgba(20,12,36,.86);color:#fff;font:700 13px var(--font,system-ui);cursor:grab;display:grid;place-items:center}
.rxk button.on{background:var(--accent,#9b6dff);box-shadow:0 0 0 4px rgba(155,109,255,.35)}
.rxk button.pal{border-radius:50%;padding:0;background:rgba(155,109,255,.35)}
.rxk button.mira{border-style:dashed}
.rxk-ay{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin:10px 0}
.rxs-caja:has(.rxk-pasos){width:min(820px,94vw);padding:32px;gap:20px;font-size:17px}.rxs-caja:has(.rxk-pasos) h3{font-size:26px;line-height:1.2}.rxs-caja:has(.rxk-pasos) .boton{min-height:50px;padding:10px 32px;font-size:17px}
.rxk-pasos{display:grid;gap:10px;margin:0 0 20px;padding:0;list-style:none}
.rxk-pasos li{display:grid;grid-template-columns:230px 1fr;gap:22px;align-items:center;min-height:72px;padding:12px 18px;border-radius:14px;background:color-mix(in srgb,var(--text,#f3eefe) 6%,transparent);line-height:1.5}
.rxk-pasos li>span:first-child{display:flex;gap:7px}.rxk-pasos .rxk-t{min-width:46px;height:46px;padding:0 13px;border-radius:10px;border-bottom-width:4px;font-size:17px;background:var(--panel-solid,#231735)}
@media (max-width:640px){.rxk-pasos li{grid-template-columns:1fr;gap:8px}}
.rxk-t{display:inline-grid;place-items:center;min-width:30px;height:30px;padding:0 8px;border-radius:8px;border:1px solid var(--line,rgba(255,255,255,.2));border-bottom-width:3px;font-weight:700;font-size:13px}`;
  document.head.append(css);

  // Ventana con botones: devuelve el id tocado, o null si se cierra.
  function elegir(titulo, html, botones, ancha) {
    return new Promise(ok => {
      const antes = document.activeElement, c = document.createElement("div");
      c.className = "rxs-capa";
      c.innerHTML = `<div class="rxs-caja${ancha ? " ancha" : ""}" role="dialog" aria-modal="true" aria-label="${esc(titulo)}"><h3>${esc(titulo)}</h3><div class="rxs-cuerpo">${html}</div>
        <div class="rxs-bts">${botones.map(([id, t], i) => `<button class="boton${i ? " sec" : ""}" data-r="${id}">${esc(t)}</button>`).join("")}</div></div>`;
      const fin = r => { document.removeEventListener("keydown", tecla, true); c.remove(); antes?.focus?.(); ok(r); };
      const tecla = e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); fin(null); } };
      c.onclick = e => { if (e.target === c) fin(null); const b = e.target.closest("[data-r]"); if (b) fin(b.dataset.r); };
      document.addEventListener("keydown", tecla, true);
      document.body.append(c);
      c.querySelector("[data-r]").focus();
    });
  }

  /* ---------- guía corta (la primera vez, o con «¿Cómo se usa?») ---------- */
  async function guia(siempre) {
    if (!siempre && localStorage.getItem("rex-apk-guia")) return;
    localStorage.setItem("rex-apk-guia", "1");
    const t = x => `<span class="rxk-t">${x}</span>`;
    await elegir("Juegos de Android: cómo se juega", `<ul class="rxk-pasos">
      <li><span>${t("W")} ${t("A")} ${t("S")} ${t("D")}</span><span>Mueven al personaje.</span></li>
      <li><span>${t("Espacio")} ${t("E")} ${t("Q")}</span><span>Aprietan los botones del juego. El ratón también sirve para tocar.</span></li>
      <li><span>${t("Tab")}</span><span>Apuntar con el ratón: mover la cámara y clic para disparar. Tab otra vez para salir.</span></li>
      <li><span>${t("F8")}</span><span>Buscar los botones otra vez, si cambió la pantalla.</span></li>
      <li><span>${t("F9")}</span><span>Pausar las teclas.</span></li></ul>
      <p>REX pone las teclas solo cuando ve los controles dibujados en el juego. Si alguna no te gusta, entra en «Teclas» y muévela.</p>`, [["ok", "Entendido"]]);
  }

  /* ---------- editor ---------- */
  let abierto = false;
  async function editar(paquete, nombre) {
    if (abierto) return;
    let foto = null, P;
    const ahora = await invoke("apk_teclas_ahora").catch(() => "");
    if (!paquete) paquete = ahora;
    if (!paquete) return elegir("Teclas", "<p>Abre un juego desde REX, déjalo en una parte donde se vean los controles y vuelve aquí.</p>", [["ok", "Entendido"]]);
    if (ahora === paquete) { aviso("Mirando la pantalla del juego…"); foto = await invoke("apk_teclas_foto").catch(() => null); if (foto?.paquete !== paquete) foto = null; }
    P = await invoke("apk_teclas_leer", { paquete });
    const vacio = p => !p.palanca && !p.botones.length;
    if (vacio(P) && foto) P = foto.detectado;
    if (vacio(P)) P = await invoke("apk_teclas_plantilla");
    let sel = null;
    abierto = true;
    const c = document.createElement("div"); c.className = "rxs-capa";
    c.innerHTML = `<div class="rxs-caja ancha" style="width:min(900px,95vw)" role="dialog" aria-modal="true" aria-label="Teclas del juego"><h3>Teclas de ${esc(nombre || paquete)}</h3>
      <p class="rxs-nota">${foto ? "Arrastra cada tecla a su botón. Toca un sitio vacío para agregar una." : "El juego no está abierto, así que no se ve su pantalla. Ábrelo desde REX para poner las teclas encima de sus botones."}</p>
      <div class="rxk${foto ? "" : " vacia"}">${foto ? `<img src="${foto.imagen}" alt="Pantalla del juego">` : ""}</div>
      <div class="rxk-ay"><span id="rxkDice" role="status" style="flex:1;min-width:200px"></span><button class="boton sec" data-a="borrar" disabled>Quitar</button></div>
      <div class="rxs-bts"><button class="boton" data-a="guardar">Guardar</button>${foto ? '<button class="boton sec" data-a="buscar">Buscar botones</button>' : ""}<button class="boton sec" data-a="palanca"></button><button class="boton sec" data-a="auto">Volver a automático</button><button class="boton sec" data-a="cerrar">Cerrar</button></div></div>`;
    document.body.append(c);
    const zona = c.querySelector(".rxk"), dice = t => c.querySelector("#rxkDice").textContent = t;
    const obj = id => id === "pal" ? P.palanca : id === "mira" ? P.mirar : P.botones[id];
    function pintar() {
      zona.querySelectorAll("button").forEach(b => b.remove());
      const pon = (id, o, t, cl = "") => {
        const b = document.createElement("button"); b.dataset.id = id; b.textContent = t; b.className = cl + (String(sel) === String(id) ? " on" : "");
        b.style.left = o.x * 100 + "%"; b.style.top = o.y * 100 + "%";
        if (id === "pal") { const l = Math.max(44, o.r * 2 * zona.clientHeight); b.style.width = b.style.height = l + "px"; }
        zona.append(b);
      };
      if (P.palanca) pon("pal", P.palanca, "WASD", "pal");
      if (P.mirar) pon("mira", P.mirar, "Cámara", "mira");
      P.botones.forEach((b, i) => pon(i, b, letra(b.tecla)));
      c.querySelector('[data-a="borrar"]').disabled = sel === null;
      c.querySelector('[data-a="palanca"]').textContent = P.palanca ? "Quitar palanca" : "Agregar palanca";
      dice(sel === null ? "" : sel === "pal" ? "Palanca: arrástrala al centro. Rueda del ratón = tamaño." : sel === "mira" ? "Cámara: ponla en un sitio sin botones." : `Aprieta la tecla nueva para «${letra(P.botones[sel].tecla)}».`);
    }
    const cerrar = () => { document.removeEventListener("keydown", tecla, true); removeEventListener("resize", pintar); c.remove(); abierto = false; };
    const tecla = e => {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); return cerrar(); }
      if (typeof sel !== "number") return;
      e.preventDefault(); e.stopPropagation();
      const k = e.code === "ShiftLeft" ? 160 : e.code === "ShiftRight" ? 161 : e.code === "ControlLeft" ? 162 : e.code === "ControlRight" ? 163 : e.keyCode;
      if (NO.has(k) || k < 8 || k > 254) return dice("Esa tecla está reservada. Prueba otra.");
      if (P.botones.some((b, i) => i !== sel && b.tecla === k)) return dice(`«${letra(k)}» ya está en otro botón.`);
      P.botones[sel].tecla = k; sel = null; pintar(); dice(`Listo: ${letra(k)}`);
    };
    document.addEventListener("keydown", tecla, true);
    addEventListener("resize", pintar);
    const punto = e => { const r = zona.getBoundingClientRect(), f = v => Math.min(.99, Math.max(.01, v)); return { x: f((e.clientX - r.left) / r.width), y: f((e.clientY - r.top) / r.height) }; };
    zona.onpointerdown = e => {
      e.preventDefault();
      const b = e.target.closest("button");
      if (b) {
        const id = b.dataset.id; sel = id === "pal" || id === "mira" ? id : +id;
        zona.setPointerCapture(e.pointerId);
        zona.onpointermove = m => { Object.assign(obj(sel), punto(m)); pintar(); };
        zona.onpointerup = zona.onpointercancel = () => { zona.onpointermove = null; };
        return pintar();
      }
      const libre = [32, 69, 81, 82, 70, 67, 88, 86, 49, 50, 51, 52, 53, 71, 84, 90].find(k => !P.botones.some(x => x.tecla === k));
      if (!libre) return dice("Ya hay muchas teclas.");
      P.botones.push({ tecla: libre, ...punto(e) }); sel = P.botones.length - 1; pintar();
    };
    zona.addEventListener("wheel", e => { if (sel === "pal") { e.preventDefault(); P.palanca.r = Math.min(.4, Math.max(.04, P.palanca.r - Math.sign(e.deltaY) * .01)); pintar(); } }, { passive: false });
    c.addEventListener("click", async e => {
      if (e.target === c) return cerrar();
      const a = e.target.closest("[data-a]")?.dataset.a;
      try {
        if (a === "cerrar") cerrar();
        if (a === "borrar") { if (sel === "pal") P.palanca = null; else if (sel === "mira") P.mirar = null; else P.botones.splice(sel, 1); sel = null; pintar(); }
        if (a === "palanca") { if (P.palanca) P.palanca = null; else { const x = await invoke("apk_teclas_plantilla"); P.palanca = x.palanca; P.mirar ||= x.mirar; } sel = null; pintar(); }
        if (a === "guardar") { await invoke("apk_teclas_guardar", { paquete, perfil: P }); cerrar(); aviso("Teclas guardadas"); }
        if (a === "auto") { await invoke("apk_teclas_guardar", { paquete, perfil: null }); cerrar(); aviso("REX buscará los botones solo la próxima vez que se vean"); }
        if (a === "buscar") {
          dice("Buscando…"); foto = await invoke("apk_teclas_foto"); zona.querySelector("img").src = foto.imagen;
          if (vacio(foto.detectado)) return dice("No vi botones redondos. Ponlos tú: toca la imagen donde va cada uno.");
          P = foto.detectado; sel = null; pintar(); dice(`Encontré ${P.palanca ? "la palanca y " : ""}${P.botones.length} ${P.botones.length === 1 ? "botón" : "botones"}`);
        }
      } catch (err) { dice(String(err)); }
    });
    c.querySelector("img")?.addEventListener("load", pintar);
    pintar();
  }

  addEventListener("DOMContentLoaded", () => TAURI?.event?.listen("apk-teclas", ({ payload: p }) => {
    if (p.que === "listas") aviso(`🎮 Teclas listas: ${p.perfil.palanca ? "WASD mover, " : ""}${p.perfil.botones.slice(0, 4).map(b => letra(b.tecla)).join(", ")}${p.perfil.mirar ? ", Tab apuntar" : ""}`);
    if (p.que === "no") aviso("No vi los controles. Ponlos en Emuladores › Juegos de Android › Teclas", "#f5b400");
    if (p.que === "pausa") aviso("Teclas en pausa (F9 para seguir)");
  }));
  window.RexApkTeclas = { guia, editar, elegir };
})();
