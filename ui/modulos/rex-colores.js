// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Módulo «Colores» de Ajustes: paletas, color principal, segundo color, paneles y letra de TODA la app.
// Las variables del estilo viven en body[data-theme]: por eso se cambian en body.style; en «Automático» se quitan.
(function (root) {
  "use strict";
  const AJ = root.RexAjustes; if (!AJ) return;
  // id, nombre, principal, segundo, panel oscuro, panel claro (estilo Suave)
  const PAL = [["violeta", "Violeta neón", "#a970ff", "#ff5fd2", "#1c1230", "#f6f1ff"], ["fuego", "Fuego", "#ff6a2b", "#ffc531", "#221009", "#fff4ec"],
    ["oceano", "Océano", "#28b8ff", "#3ddcc4", "#081b2c", "#eef8ff"], ["bosque", "Bosque", "#3ddc84", "#c3e86b", "#0c1f15", "#effaf1"],
    ["rosa", "Rosa", "#ff4fa0", "#ff9ecf", "#2a0f1e", "#fff0f7"], ["oro", "Oro", "#ffc93c", "#ff8f3c", "#211a08", "#fff9e8"],
    ["hielo", "Hielo", "#8fd8ff", "#c9c4ff", "#101a26", "#f3f9ff"], ["grises", "Grises", "#c8c8cf", "#8d8d98", "#18181b", "#f4f4f5"],
    ["despegue", "Despegue", "#ff7a3d", "#ffd166", "#141a38", "#fff3ea"]]; // regalo: la opción la suma rex-lanzamiento.js
  const SUELTOS = ["ui.acento", "col.acento2", "col.panel", "col.texto"];
  const color = (k, e, d, ops) => ({ k, c: "colores", t: "color", e, d, def: "auto", ops: ["auto", ...ops], al: (x, v) => suelto(v) });
  function suelto(v) { v["col.paleta"] = SUELTOS.every(k => v[k] === "auto") ? "auto" : "mano"; return ["col.paleta"]; }
  AJ.sumarAjuste({ k: "col.paleta", c: "colores", t: "paletas", e: "Paleta", d: "Colores ya combinados. Si cambias uno suelto queda «A tu manera».", def: "auto",
    ops: [["auto", "Automática", "#a27bff", "#ff5fd2", "#1a1129"], ...PAL.filter(p => p[0] !== "despegue").map(p => [p[0], p[1], p[2], p[3], p[4]]), ["mano", "A tu manera", "#888", "#bbb", "#333"]],
    al(x, v) { const p = PAL.find(y => y[0] === x); if (x === "mano") return []; const n = p ? [p[2], p[3], p[4], "auto"] : ["auto", "auto", "auto", "auto"]; SUELTOS.forEach((k, i) => (v[k] = n[i])); return SUELTOS; } }, "ui.acento");
  AJ.sumarAjuste({ k: "col.vista", c: "colores", t: "info", e: "Vista previa", html: '<div class="rxa-prev"><div><h3>Título</h3><p>Así se ve el texto de la app.</p></div><button class="boton">Principal</button><button class="boton sec">Secundario</button><button class="switch on" tabindex="-1" aria-hidden="true"></button><div class="barra"><i></i></div></div>' }, "ui.acento");
  const acento = AJ.catalogo.find(a => a.k === "ui.acento"); acento.al = (x, v) => suelto(v);
  AJ.sumarAjuste(color("col.acento2", "Segundo color", "El otro extremo de los degradados.", ["#ff5fd2", "#ffc531", "#3ddcc4", "#c3e86b", "#8fd8ff", "#ffffff"]), "ui.tema");
  AJ.sumarAjuste(color("col.panel", "Color de los paneles", "Tarjetas, menú y ventanas.", ["#1c1230", "#07050b", "#081b2c", "#0c1f15", "#2a0f1e", "#f4f2f8"]), "ui.tema");
  AJ.sumarAjuste(color("col.texto", "Color de la letra", "Si no se lee bien sobre los paneles, REX la aclara u oscurece.", ["#ffffff", "#ffe9b0", "#bfe8ff", "#c9ffd9", "#1e1828"]), "ui.tema");

  /* ---------- cuentas de color ---------- */
  const rgb = h => { let m = String(h).trim().replace("#", ""); if (m.length === 3) m = m.replace(/./g, "$&$&"); return /^[0-9a-f]{6}/i.test(m) ? [0, 2, 4].map(i => parseInt(m.slice(i, i + 2), 16)) : null; };
  const hex = c => "#" + c.map(x => Math.round(x).toString(16).padStart(2, "0")).join("");
  const luz = h => { const c = rgb(h).map(x => (x /= 255) <= .03928 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4); return .2126 * c[0] + .7152 * c[1] + .0722 * c[2]; };
  const contraste = (a, b) => { const x = luz(a), y = luz(b); return (Math.max(x, y) + .05) / (Math.min(x, y) + .05); };
  const mezcla = (a, b, t) => { const x = rgb(a), y = rgb(b); return hex(x.map((n, i) => n + (y[i] - n) * t)); };
  const oscuro = h => contraste(h, "#ffffff") > contraste(h, "#000000");
  // Acerca el color al blanco o al negro hasta que se lea sobre el fondo.
  function legible(c, fondo, min) { const meta = oscuro(fondo) ? "#ffffff" : "#000000"; for (let t = 0; t <= 1; t += .1) { const m = mezcla(c, meta, t); if (contraste(m, fondo) >= min) return m; } return meta; }
  const sobre = c => (contraste(c, "#ffffff") >= 4.5 ? "#ffffff" : contraste(c, "#0b0714") >= 4.5 ? "#0b0714" : "#000000");

  const VARS = ["--accent", "--accent2", "--on-accent", "--glow", "--panel", "--panel-solid", "--text", "--muted", "--line", "--bg", "--bg2", "--radius", "--radius-sm", "--col-fuera"];
  const css = document.createElement("style");
  css.textContent = "body.col-inv :is(.pagina>h1,.pagina>.sub,.cabecera-inicio h1,.cabecera-inicio .sub){color:var(--col-fuera)!important}";
  document.head.append(css);

  function aplicar(v) {
    const b = document.body, st = b.style, pon = (k, x) => st.setProperty(k, x);
    VARS.forEach(k => st.removeProperty(k)); b.classList.remove("col-inv");
    const cs = getComputedStyle(b), tema = k => cs.getPropertyValue(k).trim();
    const base = { panel: tema("--panel-solid"), texto: tema("--text") }, suave = b.dataset.theme === "suave";
    if (+v["ui.esquinas"] !== 100) ["--radius", "--radius-sm"].map(k => [k, parseFloat(tema(k))]).forEach(([k, x]) => pon(k, (x * v["ui.esquinas"] / 100).toFixed(1) + "px"));
    const pal = PAL.find(p => p[0] === v["col.paleta"]);
    let panel = v["col.panel"] && v["col.panel"] !== "auto" ? v["col.panel"] : { negro: "#07050b", claro: "#f4f2f8" }[v["ui.tema"]] || "";
    if (pal && suave && v["col.panel"] === pal[4]) panel = pal[5];
    if (panel && !rgb(panel)) panel = "";
    const fondo = panel || (rgb(base.panel) ? base.panel : "#1a1129");
    let texto = "";
    if (panel) {
      const d = oscuro(panel); texto = legible(d ? "#f6f2ff" : "#1e1828", panel, 4.5);
      pon("--panel", panel + "e6"); pon("--panel-solid", panel); pon("--bg", mezcla(panel, "#000000", d ? .35 : .08)); pon("--bg2", panel);
      pon("--line", d ? "rgba(255,255,255,.14)" : "rgba(0,0,0,.2)");
      if (d !== oscuro(base.panel)) { b.classList.add("col-inv"); pon("--col-fuera", base.texto); }
    }
    if (v["col.texto"] && v["col.texto"] !== "auto") texto = legible(v["col.texto"], fondo, 4.5);
    if (texto) { pon("--text", texto); pon("--muted", legible(mezcla(texto, fondo, .25), fondo, 4.5)); }
    let a = v["ui.acento"];
    if (a && a !== "auto" && rgb(a)) {
      if (!oscuro(fondo)) a = legible(a, fondo, 3); // un principal muy claro se perdería sobre paneles claros
      pon("--accent", a); pon("--on-accent", sobre(a)); pon("--glow", `0 0 24px color-mix(in srgb, ${a} 45%, transparent)`);
    }
    if (v["col.acento2"] && v["col.acento2"] !== "auto") pon("--accent2", v["col.acento2"]);
  }
  addEventListener("load", () => document.addEventListener("rex-tema-cambiado", () => AJ.v && aplicar(AJ.v)));
  root.RexColores = { aplicar, paletas: PAL, contraste };
})(window);
