/*! REX Actualizar v1.0 · avisa cuando hay una versión nueva en GitHub Releases.
 *  Está APAGADO hasta que REX tenga repositorio: escribe "dueño/repositorio" en
 *  ui/actualizar.json → { "repo": "usuario/rex" }. No usa claves.
 *  Al abrir REX (como mucho una vez al día) mira la última versión publicada y,
 *  si es más nueva que la instalada, muestra un aviso con el enlace de descarga.
 */
(function (root) {
  "use strict";
  const num = v => String(v || "").replace(/^v/i, "").split(/[.-]/).map(x => parseInt(x, 10) || 0);
  const mayor = (a, b) => { const x = num(a), y = num(b); for (let i = 0; i < Math.max(x.length, y.length); i++) { if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0); } return false; };

  // Dentro de REX lo hace Rust (actualizador.rs): baja el instalador del propio repositorio,
  // comprueba su huella SHA-256 y lo abre. Aquí solo se pregunta y se muestra el aviso.
  function ofrecer(r) {
    if (document.getElementById("rex-act")) return;
    const inv = root.__TAURI__.core.invoke;
    const esc = s => String(s ?? "").replace(/[&<>"']/g, m => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "\"": "&quot;", "'": "&#39;" })[m]);
    const c = document.createElement("div"); c.id = "rex-act";
    c.style.cssText = "position:fixed;right:24px;top:24px;z-index:85;max-width:360px;padding:16px;border-radius:16px;background:rgba(20,14,34,.95);border:1px solid rgba(201,182,255,.4);box-shadow:0 20px 50px rgba(0,0,0,.5);color:#f5f1ff;font:14px 'Segoe UI',sans-serif;display:grid;gap:10px";
    c.innerHTML = `<b style="font-size:16px">🆕 REX ${esc(r.version)} ya está aquí</b><span style="opacity:.75">Tienes la ${esc(r.actual)}${r.megas ? ` · descarga de ${r.megas} MB` : ""}.</span>
      <div style="display:flex;gap:8px;flex-wrap:wrap"><button data-a="si" class="boton">${r.instalable ? "Actualizar ahora" : "Ver la descarga"}</button><button data-a="no" class="boton sec">Luego</button></div><small class="act-txt" style="opacity:.7"></small>`;
    document.body.append(c);
    const txt = c.querySelector(".act-txt");
    // Un solo escuchador por aviso: se quita al cerrarlo (antes se sumaba uno cada vez).
    const quitar = root.__TAURI__.event.listen("actualizacion-progreso", e => {
      const p = e.payload || {};
      txt.textContent = p.texto || (p.fase === "instalando" ? "Instalando… REX se cerrará y volverá a abrirse." : p.fase === "error" ? String(p.error || "Algo falló") : p.total ? `Bajando… ${Math.round(p.hechos / p.total * 100)} %` : "Bajando…");
    });
    const cerrar = () => { c.remove(); quitar.then(f => f()).catch(() => {}); };
    c.querySelector('[data-a="no"]').onclick = cerrar;
    c.querySelector('[data-a="si"]').onclick = async () => {
      try { if (r.instalable) { txt.textContent = "Preparando…"; await inv("actualizacion_instalar"); } else { await inv("actualizacion_pagina"); cerrar(); } }
      catch (e) { txt.textContent = String(e); }
    };
  }

  async function revisar({ version, aviso, forzar } = {}) {
    if (root.__TAURI__?.core) {
      const hoy = new Date().toISOString().slice(0, 10);
      if (!forzar && localStorage.getItem("rex-act-dia") === hoy) return { estado: "hoy-ya" };
      const r = await root.__TAURI__.core.invoke("actualizacion_buscar");
      if (r.estado !== "apagado") localStorage.setItem("rex-act-dia", hoy);
      if (r.estado === "nueva") ofrecer(r);
      return r;
    }
    let cfg = {};
    try { cfg = await (await fetch("actualizar.json", { cache: "no-store" })).json(); } catch (e) { return { estado: "apagado" }; }
    if (!cfg.repo || !/^[\w.-]+\/[\w.-]+$/.test(cfg.repo)) return { estado: "apagado" };
    const hoy = new Date().toISOString().slice(0, 10);
    if (!forzar && localStorage.getItem("rex-act-dia") === hoy) return { estado: "hoy-ya" };
    localStorage.setItem("rex-act-dia", hoy);
    const r = await fetch(`https://api.github.com/repos/${cfg.repo}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!r.ok) return { estado: "error", detalle: r.status };
    const rel = await r.json();
    if (mayor(rel.tag_name, version)) {
      const url = rel.html_url;
      if (aviso) aviso(`🆕 Hay una versión nueva de REX: ${rel.tag_name}. Ábrela en Ajustes → Acerca de.`);
      return { estado: "nueva", version: rel.tag_name, url, notas: rel.body || "" };
    }
    return { estado: "al-dia" };
  }
  root.RexActualizar = { revisar, mayor };
})(window);
