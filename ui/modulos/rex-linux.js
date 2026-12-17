// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Versión Linux: marca el sistema, cambia los textos que hablan de Windows por los
// de Linux y avisa una sola vez de qué funciona distinto. En Windows no hace nada.
(function (root) {
  "use strict";
  const esLinux = /Linux/i.test(navigator.userAgent) && !/Android/i.test(navigator.userAgent);
  root.REX_LINUX = esLinux;
  if (!esLinux) return;
  document.documentElement.classList.add("rx-linux");

  // Frase de Windows → frase de Linux (exactas o como trozo dentro del texto).
  const CAMBIOS = [
    ["Defender no está instalado o no es tu antivirus; usa el tuyo.", "ClamAV no está instalado. Instálalo con: sudo apt install clamav"],
    ["Defender no pudo terminar el análisis.", "ClamAV no pudo terminar el análisis."],
    ["Defender no encontró amenazas.", "ClamAV no encontró amenazas."],
    ["Defender encontró amenazas", "ClamAV encontró amenazas"],
    ["Defender está revisando la carpeta", "ClamAV está revisando la carpeta"],
    ["Analizar con Defender", "Analizar con ClamAV"],
    ["Windows no da este sensor", "El sistema no da este sensor"],
    ["Segoe UI (Windows)", "Letra del sistema"],
    ["Voces de Windows", "Voces del sistema"],
    ["Notificaciones de Windows", "Notificaciones del escritorio"],
    ["Sistema sigue lo que tengas en Windows.", "Sistema sigue lo que tengas en tu escritorio."],
    ["las voces en español de Windows", "las voces en español del sistema"],
    ["ajustes de Windows", "ajustes"],
  ];
  const cambiar = t => {
    if (!t || t.indexOf("Windows") < 0 && t.indexOf("Defender") < 0) return t;
    for (const [a, b] of CAMBIOS) if (t.indexOf(a) >= 0) t = t.split(a).join(b);
    return t;
  };
  const repasar = n => {
    if (n.nodeType === 3) { const t = cambiar(n.nodeValue); if (t !== n.nodeValue) n.nodeValue = t; return; }
    if (n.nodeType !== 1) return;
    const w = document.createTreeWalker(n, NodeFilter.SHOW_TEXT);
    for (let x = w.nextNode(); x; x = w.nextNode()) { const t = cambiar(x.nodeValue); if (t !== x.nodeValue) x.nodeValue = t; }
    for (const a of ["title", "aria-label", "placeholder"]) n.querySelectorAll?.(`[${a}*="Windows"]`).forEach(e => e.setAttribute(a, cambiar(e.getAttribute(a))));
  };
  // Solo mira lo que se añade (barato): no recorre toda la página en cada cambio.
  new MutationObserver(ms => { for (const m of ms) { if (m.type === "characterData") repasar(m.target); else m.addedNodes.forEach(repasar); } })
    .observe(document.documentElement, { childList: true, subtree: true, characterData: true });
  document.addEventListener("DOMContentLoaded", () => repasar(document.body));
  const conf = root.confirm, alerta = root.alert;
  root.confirm = m => conf.call(root, cambiar(String(m)));
  root.alert = m => alerta.call(root, cambiar(String(m)));

  // Aviso de una sola vez.
  const CLAVE = "rex.linux.avisoVisto";
  if (localStorage.getItem(CLAVE)) return;
  const css = `.rxl{position:fixed;right:18px;bottom:18px;z-index:80;max-width:420px;padding:16px 18px 14px;border-radius:16px;
    background:rgba(18,14,30,.92);color:#f5f1ff;font:14px/1.45 system-ui,sans-serif;box-shadow:0 18px 50px rgba(0,0,0,.5);border:1px solid rgba(255,255,255,.12);
    animation:rxlE .5s cubic-bezier(.34,1.56,.6,1)}.rxl b{font-size:15px}.rxl ul{margin:8px 0 10px 18px;padding:0}.rxl li{margin:2px 0}
    .rxl button{float:right;border:0;border-radius:10px;padding:7px 14px;background:#a970ff;color:#fff;font:inherit;cursor:pointer}
    @keyframes rxlE{from{opacity:0;transform:translateY(20px) scale(.96)}}`;
  const mostrar = () => {
    if (document.querySelector(".rxl")) return;
    const st = document.createElement("style"); st.textContent = css; document.head.append(st);
    const d = document.createElement("div"); d.className = "rxl"; d.setAttribute("role", "status");
    d.innerHTML = `<b>🐧 REX para Linux</b><ul>
      <li>Traducción, editores de partidas, biblioteca, voz y fondos: igual que en Windows.</li>
      <li>Juegos de Windows (.exe): se abren con Wine o Proton si los tienes.</li>
      <li>Trucos en vivo: si Linux no deja leer el juego, mira LEEME_LINUX.md.</li>
      <li>Ajustes de Windows, Defender, Magpie y AMD Adrenalin no existen aquí: REX te muestra lo equivalente de Linux.</li></ul>
      <button>Entendido</button>`;
    d.querySelector("button").onclick = () => { localStorage.setItem(CLAVE, "1"); d.remove(); };
    document.body.append(d);
  };
  // Solo cuando no hay nada encima (intro, idioma, perfiles, carga), para no taparlo.
  const libre = () => {
    for (let e = document.elementFromPoint(innerWidth / 2, innerHeight / 2); e && e !== document.body; e = e.parentElement) {
      const cs = getComputedStyle(e);
      if (cs.position === "fixed" && (+cs.zIndex || 0) >= 60) return false;
    }
    return true;
  };
  // Primero el idioma: el aviso sale solo cuando ya se eligió (revisión v7, D1).
  const idiomaListo = () => !!localStorage.getItem("rex-idioma-elegido");
  // Y que no haya intro, carga ni perfiles abiertos, dos veces seguidas (entre una
  // pantalla y la siguiente hay un instante libre que no cuenta).
  const nadaEncima = () => libre() && !document.querySelector(".rxp-capa, .rxb, .rxc");
  let seguidas = 0;
  const esperar = () => {
    seguidas = idiomaListo() && nadaEncima() ? seguidas + 1 : 0;
    if (seguidas >= 2) mostrar(); else setTimeout(esperar, 2000);
  };
  root.addEventListener("load", () => setTimeout(esperar, 6000));
})(window);
