// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Animación de pasar archivos entre el celular y el PC. El MISMO archivo va en la app del PC
// (ui/modulos) y en la del celular (android/movil): si cambias uno, copia el otro.
// Solo dibuja: quien lo usa le dice cómo va. Todo se mueve con transform y opacity (no gasta).
//   const p = RexPase.montar(caja, { mini: false });
//   p.poner({ sentido: "al-pc" | "al-celular", fase: "espera" | "pasando" | "listo" | "error", p: 0..1 });
//   p.quitar();
(function (root) {
  "use strict";
  const CSS = `
.rxp{position:relative;width:300px;height:150px;margin:0 auto;--ida:150px;--alto:36px;color:var(--text,#fff)}
.rxp *{box-sizing:border-box}
.rxp-ap{position:absolute;bottom:14px;border:3px solid var(--text,#fff);background:var(--bg,#120a1c);overflow:hidden}
.rxp-cel{left:10px;width:58px;height:106px;border-radius:13px}
.rxp-pc{right:4px;width:118px;height:82px;border-radius:10px;bottom:32px}
.rxp-pie{position:absolute;right:45px;bottom:14px;width:36px;height:18px;border-bottom:4px solid var(--text,#fff);border-radius:0 0 6px 6px}
.rxp-pie::before{content:"";position:absolute;left:12px;top:0;width:12px;height:15px;background:var(--text,#fff)}
.rxp-agua{position:absolute;inset:0;background:linear-gradient(0deg,var(--accent,#9b6dff),var(--accent2,#ff5fd2));transform:translateY(calc(100% - var(--lleno,0) * 100%));transition:transform .5s ease-out;opacity:.85}
.rxp-n{position:absolute;inset:0;display:grid;place-items:center;font-weight:800;font-size:17px;color:#fff;text-shadow:0 1px 5px #000c,0 0 2px #000}
.rxp-cel .rxp-n{font-size:14px}.rxp-ap:not(.rxp-llega) .rxp-n{font-size:26px}
.rxp-via{position:absolute;left:78px;right:130px;bottom:70px;height:3px;background:repeating-linear-gradient(90deg,var(--muted,#a99cc4) 0 7px,transparent 7px 15px);opacity:.4}
.rxp-v{position:absolute;left:36px;bottom:70px;width:34px;height:34px;opacity:0}
.rxp-v i{display:grid;place-items:center;width:34px;height:34px;border-radius:10px;background:var(--panel2,var(--panel-solid,#2b1d47));border:2px solid var(--accent,#9b6dff);font:normal 18px/1 system-ui,"Segoe UI Emoji","Noto Color Emoji",sans-serif}
.rxp[data-fase=pasando] .rxp-v{animation:rxp-x 2.4s linear infinite;animation-delay:calc(var(--i) * .6s)}
.rxp[data-fase=pasando] .rxp-v i{animation:rxp-y 2.4s linear infinite;animation-delay:calc(var(--i) * .6s)}
.rxp[data-sentido=al-celular][data-fase=pasando] .rxp-v{animation-name:rxp-x2}
.rxp[data-fase=espera] .rxp-via{animation:rxp-late 1.2s ease-in-out infinite alternate}
.rxp[data-fase=espera] .rxp-llega{animation:rxp-llama 1.4s ease-in-out infinite}
.rxp[data-fase=listo] .rxp-llega{animation:rxp-bota .6s ease-out;border-color:var(--ok,#59d99d)}
.rxp[data-fase=error] .rxp-llega{animation:rxp-no .45s linear;border-color:var(--bad,#ff6b81)}
.rxp[data-fase=error] .rxp-agua{filter:grayscale(.8)}
@keyframes rxp-x{0%{transform:translateX(0);opacity:0}12%,85%{opacity:1}100%{transform:translateX(var(--ida));opacity:0}}
@keyframes rxp-x2{0%{transform:translateX(var(--ida));opacity:0}12%,85%{opacity:1}100%{transform:translateX(0);opacity:0}}
@keyframes rxp-y{0%,100%{transform:translateY(6px) scale(.55);animation-timing-function:ease-out}50%{transform:translateY(calc(var(--alto) * -1)) rotate(var(--g));animation-timing-function:ease-in}}
@keyframes rxp-late{to{opacity:.95}}
@keyframes rxp-llama{50%{transform:scale(1.05)}}
@keyframes rxp-bota{35%{transform:scale(1.13)}65%{transform:scale(.96)}}
@keyframes rxp-no{20%,60%{transform:translateX(-6px)}40%,80%{transform:translateX(6px)}}
.rxp.mini{width:112px;height:44px;--ida:46px;--alto:9px}
.rxp.mini .rxp-ap{border-width:2px;bottom:4px}
.rxp.mini .rxp-cel{left:2px;width:21px;height:36px;border-radius:5px}
.rxp.mini .rxp-pc{right:2px;width:42px;height:29px;border-radius:5px;bottom:11px}
.rxp.mini .rxp-pie{right:15px;bottom:4px;width:16px;height:7px;border-bottom-width:2px}
.rxp.mini .rxp-pie::before{left:5px;width:6px;height:6px}
.rxp.mini .rxp-ap .rxp-n{font-size:0}.rxp.mini[data-fase=listo] .rxp-llega .rxp-n,.rxp.mini[data-fase=error] .rxp-llega .rxp-n{font-size:14px}
.rxp.mini .rxp-via{left:27px;right:48px;bottom:22px;height:2px}
.rxp.mini .rxp-v,.rxp.mini .rxp-v i{width:16px;height:16px}
.rxp.mini .rxp-v{left:16px;bottom:16px}
.rxp.mini .rxp-v i{border:0;background:none;font-size:13px}
@media (prefers-reduced-motion:reduce){.rxp *{animation:none!important}}
`;
  const COSAS = [["🎮", "-10deg"], ["🖼️", "8deg"], ["💾", "-6deg"], ["🎵", "10deg"]];
  function montar(caja, { mini = false } = {}) {
    if (!document.getElementById("rxp-css")) {
      const s = document.createElement("style"); s.id = "rxp-css"; s.textContent = CSS; document.head.append(s);
    }
    const el = document.createElement("div");
    el.className = "rxp" + (mini ? " mini" : ""); el.setAttribute("aria-hidden", "true"); el.setAttribute("data-no-traducir", "");
    const ap = c => `<div class="rxp-ap ${c}"><div class="rxp-agua"></div><div class="rxp-n"></div></div>`;
    el.innerHTML = `<div class="rxp-via"></div><div class="rxp-pie"></div>${ap("rxp-cel")}${ap("rxp-pc")}`
      + COSAS.map(([c, g], i) => `<div class="rxp-v" style="--i:${i};--g:${g}"><i>${c}</i></div>`).join("");
    caja.append(el);
    const cel = el.querySelector(".rxp-cel"), pc = el.querySelector(".rxp-pc");
    let antes = "";
    function poner({ sentido = "al-pc", fase = "pasando", p = 0 }) {
      p = Math.min(1, Math.max(0, +p || 0)); if (fase === "listo") p = 1;
      const [sale, llega] = sentido === "al-pc" ? [cel, pc] : [pc, cel];
      // Cambiar data-* solo si hace falta: así la animación no vuelve a empezar en cada aviso.
      if (antes !== sentido + fase) {
        antes = sentido + fase; el.dataset.sentido = sentido; el.dataset.fase = fase;
        sale.classList.remove("rxp-llega"); llega.classList.add("rxp-llega");
        sale.lastChild.textContent = "📁";
      }
      // Solo se llena el que recibe: lo que se manda es una copia y no se borra del otro.
      sale.style.setProperty("--lleno", 0); llega.style.setProperty("--lleno", p);
      llega.lastChild.textContent = fase === "listo" ? "✓" : fase === "error" ? "✕" : fase === "espera" ? "?" : Math.floor(p * 100) + "%";
    }
    poner({ fase: "espera" });
    return { poner, quitar: () => el.remove() };
  }
  root.RexPase = { montar, version: "1.0.0" };
})(window);
