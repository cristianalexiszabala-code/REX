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
.rxpase{position:relative;width:300px;height:150px;margin:0 auto;--ida:150px;--alto:36px;color:var(--text,#fff)}
.rxpase *{box-sizing:border-box}
.rxpase-ap{position:absolute;bottom:14px;border:3px solid var(--text,#fff);background:var(--bg,#120a1c);overflow:hidden}
.rxpase-cel{left:10px;width:58px;height:106px;border-radius:13px}
.rxpase-pc{right:4px;width:118px;height:82px;border-radius:10px;bottom:32px}
.rxpase-pie{position:absolute;right:45px;bottom:14px;width:36px;height:18px;border-bottom:4px solid var(--text,#fff);border-radius:0 0 6px 6px}
.rxpase-pie::before{content:"";position:absolute;left:12px;top:0;width:12px;height:15px;background:var(--text,#fff)}
.rxpase-agua{position:absolute;inset:0;background:linear-gradient(0deg,var(--accent,#9b6dff),var(--accent2,#ff5fd2));transform:translateY(calc(100% - var(--lleno,0) * 100%));transition:transform .5s ease-out;opacity:.85}
.rxpase-n{position:absolute;inset:0;display:grid;place-items:center;font-weight:800;font-size:17px;color:#fff;text-shadow:0 1px 5px #000c,0 0 2px #000}
.rxpase-cel .rxpase-n{font-size:14px}.rxpase-ap:not(.rxpase-llega) .rxpase-n{font-size:26px}
.rxpase-via{position:absolute;left:78px;right:130px;bottom:70px;height:3px;background:repeating-linear-gradient(90deg,var(--muted,#a99cc4) 0 7px,transparent 7px 15px);opacity:.4}
.rxpase-v{position:absolute;left:36px;bottom:70px;width:34px;height:34px;opacity:0}
.rxpase-v i{display:grid;place-items:center;width:34px;height:34px;border-radius:10px;background:var(--panel2,var(--panel-solid,#2b1d47));border:2px solid var(--accent,#9b6dff);font:normal 18px/1 system-ui,"Segoe UI Emoji","Noto Color Emoji",sans-serif}
.rxpase[data-fase=pasando] .rxpase-v{animation:rxpase-x 2.4s linear infinite;animation-delay:calc(var(--i) * .6s)}
.rxpase[data-fase=pasando] .rxpase-v i{animation:rxpase-y 2.4s linear infinite;animation-delay:calc(var(--i) * .6s)}
.rxpase[data-sentido=al-celular][data-fase=pasando] .rxpase-v{animation-name:rxpase-x2}
.rxpase[data-fase=espera] .rxpase-via{animation:rxpase-late 1.2s ease-in-out infinite alternate}
.rxpase[data-fase=espera] .rxpase-llega{animation:rxpase-llama 1.4s ease-in-out infinite}
.rxpase[data-fase=listo] .rxpase-llega{animation:rxpase-bota .6s ease-out;border-color:var(--ok,#59d99d)}
.rxpase[data-fase=error] .rxpase-llega{animation:rxpase-no .45s linear;border-color:var(--bad,#ff6b81)}
.rxpase[data-fase=error] .rxpase-agua{filter:grayscale(.8)}
@keyframes rxpase-x{0%{transform:translateX(0);opacity:0}12%,85%{opacity:1}100%{transform:translateX(var(--ida));opacity:0}}
@keyframes rxpase-x2{0%{transform:translateX(var(--ida));opacity:0}12%,85%{opacity:1}100%{transform:translateX(0);opacity:0}}
@keyframes rxpase-y{0%,100%{transform:translateY(6px) scale(.55);animation-timing-function:ease-out}50%{transform:translateY(calc(var(--alto) * -1)) rotate(var(--g));animation-timing-function:ease-in}}
@keyframes rxpase-late{to{opacity:.95}}
@keyframes rxpase-llama{50%{transform:scale(1.05)}}
@keyframes rxpase-bota{35%{transform:scale(1.13)}65%{transform:scale(.96)}}
@keyframes rxpase-no{20%,60%{transform:translateX(-6px)}40%,80%{transform:translateX(6px)}}
.rxpase.mini{width:112px;height:44px;--ida:46px;--alto:9px}
.rxpase.mini .rxpase-ap{border-width:2px;bottom:4px}
.rxpase.mini .rxpase-cel{left:2px;width:21px;height:36px;border-radius:5px}
.rxpase.mini .rxpase-pc{right:2px;width:42px;height:29px;border-radius:5px;bottom:11px}
.rxpase.mini .rxpase-pie{right:15px;bottom:4px;width:16px;height:7px;border-bottom-width:2px}
.rxpase.mini .rxpase-pie::before{left:5px;width:6px;height:6px}
.rxpase.mini .rxpase-ap .rxpase-n{font-size:0}.rxpase.mini[data-fase=listo] .rxpase-llega .rxpase-n,.rxpase.mini[data-fase=error] .rxpase-llega .rxpase-n{font-size:14px}
.rxpase.mini .rxpase-via{left:27px;right:48px;bottom:22px;height:2px}
.rxpase.mini .rxpase-v,.rxpase.mini .rxpase-v i{width:16px;height:16px}
.rxpase.mini .rxpase-v{left:16px;bottom:16px}
.rxpase.mini .rxpase-v i{border:0;background:none;font-size:13px}
@media (prefers-reduced-motion:reduce){.rxpase *{animation:none!important}}
`;
  const COSAS = [["🎮", "-10deg"], ["🖼️", "8deg"], ["💾", "-6deg"], ["🎵", "10deg"]];
  function montar(caja, { mini = false } = {}) {
    if (!document.getElementById("rxpase-css")) {
      const s = document.createElement("style"); s.id = "rxpase-css"; s.textContent = CSS; document.head.append(s);
    }
    const el = document.createElement("div");
    el.className = "rxpase" + (mini ? " mini" : ""); el.setAttribute("aria-hidden", "true"); el.setAttribute("data-no-traducir", "");
    const ap = c => `<div class="rxpase-ap ${c}"><div class="rxpase-agua"></div><div class="rxpase-n"></div></div>`;
    el.innerHTML = `<div class="rxpase-via"></div><div class="rxpase-pie"></div>${ap("rxpase-cel")}${ap("rxpase-pc")}`
      + COSAS.map(([c, g], i) => `<div class="rxpase-v" style="--i:${i};--g:${g}"><i>${c}</i></div>`).join("");
    caja.append(el);
    const cel = el.querySelector(".rxpase-cel"), pc = el.querySelector(".rxpase-pc");
    let antes = "";
    function poner({ sentido = "al-pc", fase = "pasando", p = 0 }) {
      p = Math.min(1, Math.max(0, +p || 0)); if (fase === "listo") p = 1;
      const [sale, llega] = sentido === "al-pc" ? [cel, pc] : [pc, cel];
      // Cambiar data-* solo si hace falta: así la animación no vuelve a empezar en cada aviso.
      if (antes !== sentido + fase) {
        antes = sentido + fase; el.dataset.sentido = sentido; el.dataset.fase = fase;
        sale.classList.remove("rxpase-llega"); llega.classList.add("rxpase-llega");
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
