// REX · Tutorial «Conectar PC y celular»: paso a paso para cada combinación
// (PC Windows / Linux / Mac  ↔  Android / iPhone / Android TV), en los dos sentidos.
// El mismo archivo sirve en la app del PC (ui/modulos/) y en la web/app del celular (movil/).
// Uso: RexTutorial.abrir({ desde: "pc" | "cel", ip: "192.168.1.5", puerto: 47800 })
// Firmado: CAZU
(() => {
  "use strict";
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  const ua = navigator.userAgent || "";
  const adivinarPC = () => /Mac/.test(navigator.platform || ua) && !/iPhone|iPad/.test(ua) ? "mac" : /Linux/.test(navigator.platform || "") && !/Android/.test(ua) ? "linux" : "win";
  const adivinarCel = () => /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1) ? "ios" : /Android TV|AFT|BRAVIA|GoogleTV/i.test(ua) ? "tv" : "android";

  const PCS = { win: "🪟 Windows", linux: "🐧 Linux", mac: "🍎 Mac" };
  const CELS = { android: "🤖 Android", ios: " iPhone / iPad", tv: "📺 Android TV" };
  const QUES = { control: "🎛️ Usar REX desde el celular", jugar: "🎮 Jugar los juegos del PC en el celular", llevar: "📦 Llevar un juego al celular" };
  const QUE_D = {
    control: "Trucos, partidas, biblioteca y traducciones del PC desde el celular (PIN de 6 números).",
    jugar: "Ver y jugar en vivo cualquier juego del PC con Sunshine + Moonlight (PIN de 4 números).",
    llevar: "Pasar un juego al celular y jugarlo sin el PC (app REX).",
  };

  // ---------- los pasos (d = dónde se hace: "pc" o "cel") ----------
  function pasos(o) {
    const { pc, cel, que, ip, puerto } = o;
    const dir = `http://${ip || "IP-del-PC"}:${puerto}`;
    const ipTxt = ip ? `<b>${esc(ip)}</b>` : "la IP del PC (empieza por <b>192.168.</b> o <b>10.</b>)";
    const tienda = cel === "ios" ? "App Store" : cel === "tv" ? "Google Play de la tele" : "Google Play";
    const mac = pc === "mac", tv = cel === "tv", ios = cel === "ios";
    const wifi = { d: "cel", t: "Mismo Wi-Fi", h: `El PC y ${tv ? "la tele" : "el celular"} deben estar en el <b>mismo Wi-Fi de casa</b> (el PC también puede ir por cable al mismo router). No uses Wi-Fi públicos ni la red de invitados.` };
    const P = [], C = [];

    if (que === "control") {
      if (mac) {
        P.push({ d: "pc", t: "REX todavía no tiene versión para Mac", aviso: 1, h: `Lo que sí puedes hacer hoy:<br>• <b>Jugar los juegos del Mac en el celular</b> con Sunshine + Moonlight (elige «${QUES.jugar}» arriba).<br>• <b>Llevar un juego al celular</b> y jugarlo con la app REX (elige «${QUES.llevar}»).<br>• Si también tienes un PC con Windows o Linux con REX, el Mac sirve como «celular»: abre Safari en el Mac y escribe <b>${esc(dir)}</b>, luego el PIN.` });
        return P;
      }
      P.push({ d: "pc", t: "Abre REX en el PC", h: pc === "linux" ? "Abre REX (AppImage o .deb). Si tienes firewall (ufw), deja pasar el puerto una vez: <code>sudo ufw allow 47800/tcp</code>." : "Abre REX. Si Windows pregunta por el <b>Firewall</b>, marca <b>Redes privadas</b> y toca <b>Permitir</b>." });
      P.push({ d: "pc", t: "Enciende el puente", h: `En REX: <b>Inicio › 📱 Conectar con Android › Encender</b>. Verás un <b>QR</b>, la dirección (${ipTxt}) y un <b>PIN de 6 números</b> que cambia cada 5 minutos.` });
      if (ios) C.push({ d: "cel", t: "Abre REX en el iPhone", h: `No hace falta instalar nada: abre <b>Safari</b> y escribe <b>${esc(dir)}</b> (o escanea el QR del PC con la <b>Cámara</b>). Para tenerlo como app: botón <b>Compartir › Agregar a inicio</b>.<br><small>Opcional: la app REX para iPhone (REX-iphone-sinfirma.ipa) se instala desde el PC con Sideloadly; con Apple ID gratis dura 7 días.</small>` });
      else C.push({ d: "cel", t: tv ? "Instala REX en la tele" : "Instala REX en el celular", h: tv ? `Baja <b>REX-android.apk</b> (página de REX en GitHub › Releases) con la app <b>Downloader</b> de la tele o pásalo por USB, y ábrelo. Permite «instalar apps de origen desconocido».` : `Baja <b>REX-android.apk</b> (página de REX en GitHub › Releases) y ábrelo; Android pedirá permitir «instalar apps desconocidas». O sin instalar nada: abre <b>Chrome</b> y escribe <b>${esc(dir)}</b>.` });
      C.push(wifi);
      C.push({ d: "cel", t: "Busca el PC", h: ios ? `Si abriste la dirección del PC, ya está: pasa al PIN.` : tv ? `En la app: <b>Conectar con mi PC › 🔎 Buscar mi PC en el Wi-Fi</b>. Si no aparece, escribe ${ipTxt} con el control remoto.` : `En la app: <b>Conectar con mi PC</b> y toca <b>🔎 Buscar mi PC en el Wi-Fi</b> o <b>📷 Escanear QR</b>. Si no aparece, escribe ${ipTxt}.` });
      C.push({ d: "cel", t: "Escribe el PIN", h: `Escribe el <b>PIN de 6 números</b> que muestra REX en el PC y toca <b>Conectar</b>. Solo se pide una vez por ${tv ? "tele" : "celular"}. Si cambió, en el PC toca <b>Otro PIN</b>.` });
      return o.desde === "cel" ? [C[0], C[1], ...P, C[2], C[3], fin(o)] : [...P, ...C, fin(o)];
    }

    if (que === "jugar") {
      if (pc === "win") {
        P.push({ d: "pc", t: "Prepara el PC (Sunshine)", h: "En REX: <b>Inicio › 📱 Conectar con Android</b>, sección «Jugar cualquier juego del PC», toca <b>Preparar el PC (instalar Sunshine)</b>. Windows pide permiso: acepta. Si REX lo dice, abre <b>Sunshine</b> desde el menú Inicio." });
        P.push({ d: "pc", t: "Conecta REX con Sunshine", h: "Toca <b>Conectar REX con Sunshine</b> (crea el usuario solo). Si ya tenías usuario, toca <b>Ya tengo usuario de Sunshine</b> y escríbelo. Opcional: <b>Poner mis juegos en Moonlight</b> para que salgan en la lista." });
      } else if (pc === "linux") {
        P.push({ d: "pc", t: "Instala Sunshine", h: "En Linux REX no lo instala solo. Usa <b>Flatpak</b> (Flathub: «Sunshine», <code>flatpak install flathub dev.lizardbyte.app.Sunshine</code>) o el .deb/AppImage de <b>github.com/LizardByte/Sunshine › Releases</b>. Ábrelo y entra a <b>https://localhost:47990</b> para crear usuario y contraseña. Si el mando o el ratón no responden, sigue su guía de permisos (uinput)." });
        P.push({ d: "pc", t: "Conecta REX con Sunshine", h: "En REX: <b>📱 Conectar con Android › Ya tengo usuario de Sunshine</b>, escribe el usuario y la contraseña. Opcional: <b>Poner mis juegos en Moonlight</b>." });
      } else {
        P.push({ d: "pc", t: "Instala Sunshine en el Mac (experimental)", aviso: 1, h: "REX aún no tiene versión para Mac, pero Sunshine sí (en prueba; puede fallar en macOS nuevos). En <b>Terminal</b>: <code>brew tap LizardByte/homebrew</code> y <code>brew install sunshine</code>, luego escribe <code>sunshine</code> para abrirlo." });
        P.push({ d: "pc", t: "Dale permisos y crea usuario", h: "<b>Ajustes del Sistema › Privacidad y seguridad</b>: permite a Sunshine en <b>Grabación de pantalla</b> y <b>Accesibilidad</b>. Abre <b>https://localhost:47990</b> en Safari y crea usuario y contraseña." });
      }
      C.push({ d: "cel", t: "Instala Moonlight", h: `En ${tienda} busca <b>«Moonlight Game Streaming»</b> (gratis) e instálalo.${ios ? "" : " Si usas la app REX, el botón <b>📺 Ver el juego aquí</b> te lleva."}` });
      C.push(wifi);
      C.push({ d: "cel", t: "Busca el PC en Moonlight", h: `Abre Moonlight: tu ${mac ? "Mac" : "PC"} debería aparecer solo. Si no, toca <b>+</b> y escribe ${ipTxt}.` });
      C.push({ d: "cel", t: "Pide emparejar", h: "Toca el PC en Moonlight: te mostrará <b>4 números</b>. <b>No cierres Moonlight ni cambies de app</b>: si lo haces, el número cambia." });
      const pin = mac
        ? { d: "pc", t: "Escribe los 4 números en el Mac", h: "En el Mac abre <b>https://localhost:47990 › PIN</b>, escribe los 4 números y un nombre para el celular, y toca <b>Enviar</b>." }
        : { d: "pc", t: "Escribe los 4 números en el PC", h: "En REX, en la misma pantalla <b>Conectar con Android</b>, aparece «Moonlight en … está esperando el PIN». Escribe los 4 números (se envía solo con el 4.º) y verás <b>¡Emparejado!</b>.<br><small>Otra forma: desde la app REX del celular, <b>📺 Ver el juego aquí</b>, y en el PC aceptas el aviso.</small>" };
      const jugar = { d: "cel", t: "¡A jugar!", h: `Toca el PC en Moonlight y elige <b>Desktop</b>${mac ? "" : " o uno de tus juegos"}. Consejos: Wi-Fi de <b>5 GHz</b>, el PC por cable si puedes, y un mando Bluetooth${tv ? " en la tele" : ""} se usa como en el PC.` };
      return o.desde === "cel" ? [C[0], C[1], ...P, C[2], C[3], pin, jugar, fin(o)] : [...P, ...C, pin, jugar, fin(o)];
    }

    // llevar: el juego se copia al celular y se juega con la app REX (sin el PC).
    const comprimir = { win: "clic derecho en la carpeta del juego › <b>Enviar a › Carpeta comprimida (zip)</b>", linux: "clic derecho en la carpeta del juego › <b>Comprimir…</b> › .zip", mac: "clic derecho en la carpeta del juego › <b>Comprimir</b>" }[pc];
    const pasar = ios
      ? (mac ? "Con <b>AirDrop</b> al iPhone (se guarda en Archivos) o por <b>iCloud Drive</b>." : "Súbelo a <b>iCloud Drive</b> (icloud.com) o Google Drive y en el iPhone guárdalo en la app <b>Archivos</b>.")
      : tv ? "Con una <b>memoria USB</b>, o súbelo a Google Drive y bájalo en la tele."
      : mac ? "Con cable USB y la app <b>Android File Transfer</b>, o por Google Drive / Telegram a <b>Descargas</b>."
      : "Con cable USB (carpeta <b>Descargas</b> del celular), Google Drive o Telegram.";
    P.push({ d: "pc", t: "Comprime el juego", h: `En el ${mac ? "Mac" : "PC"}: ${comprimir}. Funcionan RPG Maker MV/MZ, 2000/2003 y XP/VX/VX Ace.${mac ? " (No necesitas REX en el Mac para esto.)" : ""}` });
    P.push({ d: "pc", t: "Pásalo al " + (tv ? "televisor" : "celular"), h: pasar });
    C.push(ios
      ? { d: "cel", t: "Instala la app REX para iPhone", aviso: 1, h: "Jugar sin el PC necesita la <b>app</b> (Safari no basta). Se instala desde un PC con <b>Sideloadly</b> y el archivo <b>REX-iphone-sinfirma.ipa</b> (GitHub › Releases); con Apple ID gratis hay que reinstalarla cada 7 días." }
      : { d: "cel", t: "Instala la app REX", h: `Baja <b>REX-android.apk</b> (GitHub › Releases) e instálalo${tv ? " con Downloader o por USB" : ""}.` });
    C.push({ d: "cel", t: "Agrega el juego", h: "En la app: pestaña <b>Teléfono › ＋ Agregar juego (.zip o .exe)</b> y elige el .zip." });
    C.push({ d: "cel", t: "Juega", h: "Tócalo para abrirlo. RPG Maker 2000/2003 baja <b>EasyRPG</b> solo la primera vez; XP/VX/VX Ace pide el <b>RTP</b> si el juego lo usa. Las partidas se guardan en el " + (tv ? "televisor" : "celular") + ". Tienes ⚡ trucos y 🎮 botones táctiles." });
    return o.desde === "cel" ? [C[0], ...P, C[1], C[2], fin(o)] : [...P, ...C, fin(o)];
  }

  function fin(o) {
    const comun = o.que === "jugar"
      ? ["«Sunshine no aceptó el PIN»: escríbelo en el PC (paso de arriba) y no cambies de app en el celular mientras tanto.", "Moonlight no ve el PC: añádelo con + y la IP. En Windows la red debe ser <b>Privada</b>: Configuración › Red › tu Wi-Fi › Perfil de red privado.", "Se corta o va lento: Wi-Fi de 5 GHz, menos calidad en Moonlight (720p, 30 fps) o el PC por cable."]
      : o.que === "control"
        ? ["No encuentra el PC: escribe la IP a mano. Si tienes VPN (Radmin, Hamachi), usa la IP que empieza por <b>192.168.</b>", "En Windows pon la red como <b>Privada</b>: Configuración › Red › tu Wi-Fi › Perfil de red privado.", "Algunos routers aíslan los aparatos (Wi-Fi de invitados o «aislamiento AP»): usa la red normal de casa.", "PIN incorrecto: cambia cada 5 minutos; en el PC toca <b>Otro PIN</b>."]
        : ["«Zip con contraseña» o «compresión rara»: vuelve a comprimirlo normal (zip).", "No encuentra el juego dentro del zip: comprime la carpeta que tiene Game.exe o RPG_RT.exe.", "Falta espacio: borra juegos que ya no uses en la app."];
    return { d: "ok", t: "¡Listo!", h: `<details class="rxtu-falla"><summary>¿Algo no funciona?</summary><ul>${comun.map(x => `<li>${x}</li>`).join("")}</ul></details>` };
  }

  const CSS = `
  .rxtu-capa{position:fixed;inset:0;z-index:2147483000;display:grid;place-items:center;background:rgba(6,3,14,.62);backdrop-filter:blur(6px);animation:rxtuIn .2s ease}
  .rxtu{width:min(560px,94vw);max-height:90vh;overflow:auto;padding:18px 18px 14px;border-radius:var(--radius,18px);background:linear-gradient(var(--panel,#22163a),var(--panel,#22163a)),#140b22;color:var(--text,#f3eefe);border:1px solid var(--line,#ffffff22);box-shadow:0 20px 60px #0008;font:15px/1.45 var(--font,system-ui,"Segoe UI",Roboto,sans-serif)}
  .rxtu h2{margin:0;font-size:19px;flex:1} .rxtu h3{margin:12px 0 6px;font-size:13px;color:var(--muted,#a99cc4);font-weight:600;text-transform:uppercase;letter-spacing:.04em}
  .rxtu .cab{display:flex;align-items:center;gap:8px;margin-bottom:6px}
  .rxtu button{font:inherit;cursor:pointer;color:inherit}
  .rxtu .x{background:none;border:0;font-size:20px;padding:4px 8px;opacity:.7}
  .rxtu .chips{display:flex;flex-wrap:wrap;gap:6px}
  .rxtu .chip{padding:8px 12px;border-radius:999px;border:1px solid var(--line,#ffffff33);background:var(--bg2,#1b1029);transition:transform .12s,background .15s}
  .rxtu .chip:active{transform:scale(.96)} .rxtu .chip[aria-pressed=true]{background:var(--accent,#9b6dff);border-color:transparent;color:#fff}
  .rxtu .que{display:block;width:100%;text-align:left;border-radius:14px;margin:4px 0} .rxtu .que small{display:block;opacity:.75}
  .rxtu .barra{height:6px;border-radius:9px;background:var(--bg2,#1b1029);overflow:hidden;margin:6px 0 12px} .rxtu .barra i{display:block;height:100%;background:linear-gradient(90deg,var(--accent,#9b6dff),var(--accent2,#ff5fd2));transition:width .3s}
  .rxtu .paso{animation:rxtuPaso .25s ease} .rxtu .paso p{margin:8px 0}
  .rxtu .donde{display:inline-block;font-size:12px;font-weight:700;padding:3px 9px;border-radius:999px;background:var(--bg2,#1b1029);border:1px solid var(--line,#ffffff33)}
  .rxtu .donde.pc{color:#6ec3ff} .rxtu .donde.cel{color:#59d99d} .rxtu .donde.ok{color:var(--accent2,#ff5fd2)}
  .rxtu .aviso{border-left:3px solid var(--warn,#ffc15e);padding-left:10px}
  .rxtu code{font:13px ui-monospace,Consolas,monospace;background:var(--bg2,#1b1029);padding:1px 5px;border-radius:6px;user-select:all}
  .rxtu .pie{display:flex;gap:8px;justify-content:space-between;margin-top:14px}
  .rxtu .bt{padding:10px 16px;border-radius:12px;border:1px solid var(--line,#ffffff33);background:var(--bg2,#1b1029)} .rxtu .bt.pri{background:var(--accent,#9b6dff);border-color:transparent;color:#fff}
  .rxtu .bt:disabled{opacity:.35;cursor:default}
  .rxtu .lista{margin:6px 0 0;padding-left:20px;font-size:13px;color:var(--muted,#a99cc4)} .rxtu .lista li.ya{text-decoration:line-through} .rxtu .lista li.aqui{color:var(--text,#fff);font-weight:600}
  .rxtu-falla summary{cursor:pointer;font-weight:600} .rxtu-falla ul{padding-left:20px;margin:6px 0}
  @keyframes rxtuIn{from{opacity:0}} @keyframes rxtuPaso{from{opacity:0;transform:translateX(14px)}}
  @media (prefers-reduced-motion:reduce){.rxtu-capa,.rxtu .paso{animation:none}}`;

  function abrir(op = {}) {
    if (document.querySelector(".rxtu-capa")) return;
    if (!document.getElementById("rxtu-css")) { const st = document.createElement("style"); st.id = "rxtu-css"; st.textContent = CSS; document.head.append(st); }
    let g = {}; try { g = JSON.parse(localStorage.getItem("rex.tutorial") || "{}") || {}; } catch (_) {}
    const o = { desde: op.desde || "pc", ip: op.ip || "", puerto: op.puerto || 47800, pc: g.pc || (op.desde === "pc" ? adivinarPC() : "win"), cel: g.cel || (op.desde === "cel" ? adivinarCel() : "android"), que: g.que || "control" };
    let n = -1, lista = [];
    const capa = document.createElement("div"); capa.className = "rxtu-capa";
    capa.innerHTML = `<div class="rxtu" role="dialog" aria-modal="true" aria-labelledby="rxtu-t"><div class="cab"><h2 id="rxtu-t">🧭 Tutorial: conectar PC y celular</h2><button class="x" data-a="x" aria-label="Cerrar">✕</button></div><div class="cuerpo"></div></div>`;
    const cuerpo = capa.querySelector(".cuerpo");
    const chips = (k, m) => `<div class="chips">${Object.entries(m).map(([v, t]) => `<button class="chip" data-k="${k}" data-v="${v}" aria-pressed="${o[k] === v}">${t}</button>`).join("")}</div>`;
    const pintar = () => {
      if (n < 0) {
        cuerpo.innerHTML = `<h3>Tu computador</h3>${chips("pc", PCS)}<h3>Tu celular o tele</h3>${chips("cel", CELS)}
          <h3>¿Qué quieres hacer?</h3>${Object.entries(QUES).map(([v, t]) => `<button class="chip que" data-k="que" data-v="${v}" aria-pressed="${o.que === v}">${t}<small>${QUE_D[v]}</small></button>`).join("")}
          <h3>¿Dónde estás ahora?</h3>${chips("desde", { pc: "💻 Empiezo en el PC", cel: "📱 Empiezo en el celular" })}
          <div class="pie"><span></span><button class="bt pri" data-a="sig">Empezar →</button></div>`;
        return;
      }
      const p = lista[n], donde = { pc: o.pc === "mac" ? "💻 En el Mac" : "💻 En el PC", cel: o.cel === "tv" ? "📺 En la tele" : "📱 En el celular", ok: "✅ Fin" }[p.d];
      cuerpo.innerHTML = `<small>${PCS[o.pc]} ⇄ ${CELS[o.cel]} · ${QUES[o.que]}</small>
        <div class="barra"><i style="width:${((n + 1) / lista.length) * 100}%"></i></div>
        <div class="paso"><span class="donde ${p.d}">${donde}</span> <small>Paso ${n + 1} de ${lista.length}</small>
          <h2 style="margin-top:8px">${esc(p.t)}</h2><p class="${p.aviso ? "aviso" : ""}">${p.h}</p></div>
        <ol class="lista">${lista.map((x, i) => `<li class="${i < n ? "ya" : i === n ? "aqui" : ""}">${esc(x.t)}</li>`).join("")}</ol>
        <div class="pie"><button class="bt" data-a="ant">← ${n ? "Anterior" : "Cambiar"}</button><button class="bt pri" data-a="${n === lista.length - 1 ? "x" : "sig"}">${n === lista.length - 1 ? "Terminar ✓" : "Siguiente →"}</button></div>`;
      cuerpo.querySelector(".pri")?.focus();
    };
    const cerrar = () => { capa.remove(); document.removeEventListener("keydown", tecla, true); op.alCerrar?.(); };
    const tecla = e => {
      if (e.key === "Escape") { e.stopPropagation(); cerrar(); }
      else if (n >= 0 && e.key === "ArrowRight" && n < lista.length - 1) { n++; pintar(); }
      else if (n >= 0 && e.key === "ArrowLeft") { n--; pintar(); }
    };
    capa.addEventListener("click", e => {
      if (e.target === capa) return cerrar();
      const b = e.target.closest("button"); if (!b) return;
      if (b.dataset.k) { o[b.dataset.k] = b.dataset.v; try { localStorage.setItem("rex.tutorial", JSON.stringify({ pc: o.pc, cel: o.cel, que: o.que })); } catch (_) {} return pintar(); }
      if (b.dataset.a === "x") return cerrar();
      if (b.dataset.a === "sig") { if (n < 0) lista = pasos(o); n++; }
      if (b.dataset.a === "ant") n--;
      pintar();
    });
    document.addEventListener("keydown", tecla, true);
    document.body.append(capa); pintar();
  }

  // Cualquier botón con data-rex-tutorial="pc|cel" lo abre (así el celular no toca app.js).
  const ipConocida = () => {
    try { if (typeof PC !== "undefined" && PC?.base) return new URL(PC.base).hostname; } catch (_) {}
    return location.port == "47800" ? location.hostname : "";
  };
  document.addEventListener("click", e => {
    const b = e.target.closest?.("[data-rex-tutorial]"); if (!b) return;
    e.preventDefault(); abrir({ desde: b.dataset.rexTutorial || "cel", ip: ipConocida() });
  });
  try { if (typeof COMANDOS !== "undefined" && Array.isArray(COMANDOS)) COMANDOS.push(["Tutorial: conectar PC y celular (Android, iPhone, Mac…)", () => abrir({ desde: "pc" })]); } catch (_) {}

  window.RexTutorial = { abrir, pasos };
})();
