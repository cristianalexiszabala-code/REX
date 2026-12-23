// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ventana del parche: muestra la ficha, deja elegir la carpeta del juego y aplica o quita.
(function () {
  "use strict";
  const T = window.__TAURI__, invoke = T.core.invoke;
  const ES = /^(es|ca|gl|eu)/i.test(navigator.language || "es");
  const $ = id => document.getElementById(id);
  const TXT = ES ? {
    lema: "Parche de traducción", vacio: "Abre un parche", vacioTxt: "Elige el archivo .rexparche que te compartieron.", abrir: "Elegir archivo", carpeta: "Carpeta del juego", elegir: "Elegir carpeta",
    sinCarpeta: "Elige la carpeta donde está el .exe del juego, o suéltala aquí.", admin: "Abrir como administrador", quitar: "Quitar traducción", aplicar: "Aplicar traducción", otra: "Aplicar solo lo que encaja", encima: "Volver a aplicar",
    programas: "Este parche agrega programas al juego (.dll o .exe) para mostrar la traducción. Úsalo solo si confías en quien te lo pasó.",
    version: "Versión del juego", motor: "Motor", con: "Traducido con", autor: "Hecho por", parche: "Versión del parche", textos: "Textos traducidos", fecha: "Fecha", contacto: "Contacto", nose: "Sin indicar",
    mirando: "Comprobando el juego…", poniendo: "Aplicando…", quitando: "Quitando…",
    listo: "Es el juego correcto. Todo listo para aplicar.", listoExe: "Es el juego, aunque parece de otra versión. Este parche suele funcionar igual y se puede quitar.",
    puesto: d => `Este juego ya tiene puesta la traducción${d.autor ? " de " + d.autor : ""}${d.version_parche ? " (parche " + d.version_parche + ")" : ""}.`, hecho: "¡Listo! La traducción está puesta. Ya puedes abrir el juego.",
    quitado: "El juego volvió a su idioma original.", dejados: n => `Traducción quitada. ${n} archivo(s) habían cambiado después (por una actualización o un mod) y se dejaron como están.`,
    parcial: (a, b, v) => `Tu juego es de otra versión${v ? " (el parche es para la " + v + ")" : ""}. Encajan ${a} de ${b} archivos: el resto seguirá en su idioma original.`,
    otra_version: v => `Tu juego es de otra versión y el parche no encaja${v ? ". Es para la versión " + v : ""}. No se cambió nada.`,
    traducido_rex: "Este juego ya se tradujo con REX en este PC. Abre REX, pulsa «Deshacer» en Traducir y vuelve a intentarlo.", no_es: "En esa carpeta no está este juego. Elige la carpeta donde está su .exe.",
    pie: v => `Hecho con REX${v ? " " + v : ""}. No usa internet y guarda los archivos originales para poder quitarlo.`,
  } : {
    lema: "Translation patch", vacio: "Open a patch", vacioTxt: "Choose the .rexparche file you received.", abrir: "Choose file", carpeta: "Game folder", elegir: "Choose folder",
    sinCarpeta: "Choose the folder that contains the game's .exe, or drop it here.", admin: "Run as administrator", quitar: "Remove translation", aplicar: "Apply translation", otra: "Apply only what fits", encima: "Apply again",
    programas: "This patch adds programs to the game (.dll or .exe) to show the translation. Use it only if you trust whoever gave it to you.",
    version: "Game version", motor: "Engine", con: "Translated with", autor: "Made by", parche: "Patch version", textos: "Translated lines", fecha: "Date", contacto: "Contact", nose: "Not given",
    mirando: "Checking the game…", poniendo: "Applying…", quitando: "Removing…",
    listo: "This is the right game. Ready to apply.", listoExe: "This is the game, but it looks like a different version. This patch usually works anyway and can be removed.",
    puesto: d => `This game already has the translation${d.autor ? " by " + d.autor : ""}${d.version_parche ? " (patch " + d.version_parche + ")" : ""}.`, hecho: "Done! The translation is in place. You can open the game now.",
    quitado: "The game is back to its original language.", dejados: n => `Translation removed. ${n} file(s) had changed afterwards (an update or a mod) and were left as they are.`,
    parcial: (a, b, v) => `Your game is a different version${v ? " (the patch is for " + v + ")" : ""}. ${a} of ${b} files fit: the rest will stay in the original language.`,
    otra_version: v => `Your game is a different version and the patch doesn't fit${v ? ". It is for version " + v : ""}. Nothing was changed.`,
    traducido_rex: "This game was already translated with REX on this PC. Open REX, press «Deshacer» in Traducir and try again.", no_es: "This game is not in that folder. Choose the folder that contains its .exe.",
    pie: v => `Made with REX${v ? " " + v : ""}. It doesn't use the internet and keeps the original files so it can be removed.`,
  };
  document.documentElement.lang = ES ? "es" : "en";
  document.querySelectorAll("[data-t]").forEach(e => e.textContent = TXT[e.dataset.t]);

  let ficha = null, carpeta = "", rev = null, ocupado = false;
  const nombre = c => { try { const n = new Intl.DisplayNames([ES ? "es" : "en"], { type: "language" }).of(c); return n[0].toUpperCase() + n.slice(1); } catch { return c; } };

  function avisar(texto, tipo) { const a = $("aviso"); a.hidden = !texto; a.className = "aviso " + (tipo || ""); a.textContent = texto || ""; }

  function pintarFicha() {
    $("vacio").hidden = !!ficha; $("ficha").hidden = $("paso").hidden = !ficha;
    $("pie").textContent = TXT.pie(ficha?.rex);
    if (!ficha) return;
    $("juego").textContent = ficha.juego || "?";
    $("idiomas").textContent = [ficha.origen, ficha.destino].filter(Boolean).map(nombre).join(" → ");
    const l = ES ? "es" : "en";
    const datos = [["version", ficha.version_juego || TXT.nose], ["motor", ficha.motor], ["con", ficha.herramienta || TXT.nose], ["autor", ficha.autor || TXT.nose], ["parche", ficha.version_parche],
      ["textos", ficha.textos ? ficha.textos.toLocaleString(l) : ""], ["fecha", ficha.fecha ? new Date(ficha.fecha * 1000).toLocaleDateString(l, { dateStyle: "medium" }) : ""], ["contacto", ficha.contacto]];
    $("datos").replaceChildren(...datos.filter(d => d[1]).map(([k, v]) => {
      const d = document.createElement("div"), a = document.createElement("dt"), b = document.createElement("dd");
      a.textContent = TXT[k]; b.textContent = v; d.append(a, b); return d;
    }));
    $("notas").hidden = !ficha.notas; $("notas").textContent = ficha.notas;
    $("programas").hidden = !ficha.programas;
  }

  function pintarPaso() {
    $("ruta").textContent = carpeta || TXT.sinCarpeta; $("ruta").classList.toggle("lista", !!carpeta);
    const e = rev?.estado;
    $("aplicar").textContent = e === "parcial" ? TXT.otra : e === "puesto" ? TXT.encima : TXT.aplicar;
    const encaja = rev && rev.encajan === rev.total && (e === "listo" || e === "puesto");
    $("aplicar").disabled = ocupado || !(encaja || e === "parcial");
    $("aplicar").classList.toggle("sec", e === "puesto");
    $("quitar").hidden = !rev?.puesto; $("quitar").disabled = $("elegir").disabled = ocupado;
    $("barra").hidden = !ocupado;
  }

  function fallo(e) {
    avisar(typeof e === "string" ? e : e[ES ? "es" : "en"], "mal");
    $("admin").hidden = e?.clave !== "permiso";
  }

  async function haciendo(texto, f) {
    if (ocupado) return;
    ocupado = true; $("admin").hidden = true; $("barra").firstElementChild.style.width = "0"; avisar(texto); pintarPaso();
    try { return await f(); } catch (e) { fallo(e); } finally { ocupado = false; pintarPaso(); }
  }

  // `despues`: mensaje de lo que se acaba de hacer (no lo tapa el estado).
  const comprobar = (c, despues) => haciendo(TXT.mirando, async () => {
    carpeta = c; rev = null; $("ruta").textContent = c;
    rev = await invoke("comprobar", { carpeta: c }); carpeta = rev.carpeta;
    if (despues) return avisar(...despues);
    const v = ficha.version_juego, e = rev.estado;
    if (e === "listo") rev.exe_distinto ? avisar(TXT.listoExe, "ojo") : avisar(TXT.listo, "ok");
    else if (e === "puesto") avisar(TXT.puesto(rev.puesto || {}), "ok");
    else if (e === "parcial") avisar(TXT.parcial(rev.encajan, rev.total, v), "ojo");
    else if (e === "otra_version") avisar(TXT.otra_version(v), "ojo");
    else avisar(TXT[e], "mal");
  });

  $("abrir").onclick = async () => { try { const f = await invoke("elegir_parche"); if (f) { ficha = f; $("vacio").classList.remove("con-error"); avisar(""); pintarFicha(); pintarPaso(); } } catch (e) { errorAbrir(e); } };
  $("elegir").onclick = async () => { const c = await invoke("elegir_carpeta"); if (c) comprobar(c); };
  $("aplicar").onclick = async () => {
    const ok = await haciendo(TXT.poniendo, async () => { await invoke("aplicar", { carpeta, parcial: rev.estado === "parcial" }); return true; });
    if (ok) comprobar(carpeta, [TXT.hecho, "ok"]);
  };
  $("quitar").onclick = async () => {
    const n = await haciendo(TXT.quitando, () => invoke("quitar", { carpeta }));
    if (n !== undefined) comprobar(carpeta, n ? [TXT.dejados(n), "ojo"] : [TXT.quitado, "ok"]);
  };
  $("admin").onclick = () => invoke("como_admin", { carpeta });
  const errorAbrir = e => { $("vacio").querySelector("p").textContent = e[ES ? "es" : "en"]; };

  T.event.listen("avance", e => { $("barra").firstElementChild.style.width = e.payload + "%"; });
  T.event.listen("tauri://drag-enter", () => document.body.classList.toggle("soltar", !!ficha));
  T.event.listen("tauri://drag-leave", () => document.body.classList.remove("soltar"));
  T.event.listen("tauri://drag-drop", e => { document.body.classList.remove("soltar"); const c = e.payload.paths?.[0]; if (c && ficha) comprobar(c); });

  invoke("estado").then(s => {
    ficha = s.ficha; pintarFicha(); pintarPaso();
    if (s.error) errorAbrir(s.error);
    if (ficha && s.carpeta) comprobar(s.carpeta);
  });
})();
