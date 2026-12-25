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
  const CELS = { android: "🤖 Android", ios: "🍏 iPhone / iPad", tv: "📺 Android TV" };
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
        P.push({ d: "pc", t: "Deja listo el PC (un solo botón)", h: "En REX: <b>Celular</b>, sección «Jugar cualquier juego del PC», toca <b>Dejar este PC listo</b>. REX instala y conecta <b>Sunshine</b>, abre el Firewall y pone tus juegos en la lista. Windows pide permiso: acepta. También puedes pedirlo desde el celular con <b>📺 Jugar aquí</b>." });
      } else if (pc === "linux") {
        P.push({ d: "pc", t: "Instala Sunshine", h: "En Linux REX no lo instala solo. Usa <b>Flatpak</b> (Flathub: «Sunshine», <code>flatpak install flathub dev.lizardbyte.app.Sunshine</code>) o el .deb/AppImage de <b>github.com/LizardByte/Sunshine › Releases</b>. Ábrelo y entra a <b>https://localhost:47990</b> para crear usuario y contraseña. Si el mando o el ratón no responden, sigue su guía de permisos (uinput)." });
        P.push({ d: "pc", t: "Conecta REX con Sunshine", h: "En REX: <b>📱 Conectar con Android › Ya tengo usuario de Sunshine</b>, escribe el usuario y la contraseña. Opcional: <b>Poner mis juegos en Moonlight</b>." });
      } else {
        P.push({ d: "pc", t: "Instala Sunshine en el Mac (experimental)", aviso: 1, h: "REX aún no tiene versión para Mac, pero Sunshine sí (en prueba; puede fallar en macOS nuevos). En <b>Terminal</b>: <code>brew tap LizardByte/homebrew</code> y <code>brew install sunshine</code>, luego escribe <code>sunshine</code> para abrirlo." });
        P.push({ d: "pc", t: "Dale permisos y crea usuario", h: "<b>Ajustes del Sistema › Privacidad y seguridad</b>: permite a Sunshine en <b>Grabación de pantalla</b> y <b>Accesibilidad</b>. Abre <b>https://localhost:47990</b> en Safari y crea usuario y contraseña." });
      }
      C.push({ d: "cel", t: "Instala Moonlight", h: `En ${tienda} busca <b>«Moonlight Game Streaming»</b> (gratis) e instálalo.${ios ? "" : " Si usas la app REX, el botón <b>📺 Jugar aquí</b> te lleva."}` });
      C.push(wifi);
      C.push({ d: "cel", t: "Busca el PC en Moonlight", h: `Abre Moonlight: tu ${mac ? "Mac" : "PC"} debería aparecer solo. Si no, toca <b>+</b> y escribe ${ipTxt}.` });
      C.push({ d: "cel", t: "Pide emparejar", h: "Toca el PC en Moonlight: te mostrará <b>4 números</b>. <b>No cierres Moonlight ni cambies de app</b>: si lo haces, el número cambia." });
      const pin = mac
        ? { d: "pc", t: "Escribe los 4 números en el Mac", h: "En el Mac abre <b>https://localhost:47990 › PIN</b>, escribe los 4 números y un nombre para el celular, y toca <b>Enviar</b>." }
        : { d: "pc", t: "Escribe los 4 números en el PC", h: "En REX, en la misma pantalla <b>Conectar con Android</b>, aparece «Moonlight en … está esperando el PIN». Escribe los 4 números (se envía solo con el 4.º) y verás <b>¡Emparejado!</b>.<br><small>Otra forma: desde la app REX del celular, <b>📺 Jugar aquí</b>, y en el PC aceptas el aviso.</small>" };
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

  // Clases con prefijo a propósito: .paso, .chip, .lista y .pie ya existen en la app del PC y en la del celular, y aplastaban la guía.
  const CSS = `
  .rxtu-capa{position:fixed;top:0;right:0;bottom:0;left:0;z-index:2147483000;display:grid;place-items:center;padding:20px;background:rgba(6,3,14,.72);backdrop-filter:blur(6px);animation:rxtuIn .2s ease}
  .rxtu{--rxs:color-mix(in srgb,var(--text,#f3eefe) 7%,transparent);box-sizing:border-box;width:min(1000px,100%);height:min(680px,100%);display:flex;flex-direction:column;overflow:hidden;border-radius:24px;background:linear-gradient(var(--panel-solid,var(--panel,#22163a)) 0 0),var(--bg,#140b22);color:var(--text,#f3eefe);border:1px solid var(--line,#ffffff22);box-shadow:0 24px 70px #0009;font:17px/1.6 var(--font,system-ui,"Segoe UI",Roboto,sans-serif)}
  .rxtu *{box-sizing:border-box}
  .rxtu button{font:inherit;color:inherit;cursor:pointer;text-align:left}
  .rxtu button:focus-visible{outline:3px solid var(--accent,#9b6dff);outline-offset:3px}
  .rxtu-cab{flex:none;display:flex;align-items:center;gap:12px;padding:18px 18px 16px 28px;border-bottom:1px solid var(--line,#ffffff22)}
  .rxtu-cab h2{flex:1;display:block;margin:0;font-size:22px;line-height:1.25;font-weight:700}
  .rxtu .rxtu-x{flex:none;width:44px;height:44px;padding:0;border:0;border-radius:12px;background:var(--rxs);font-size:18px;text-align:center}
  .rxtu-cuerpo{flex:1;min-height:0;display:flex;flex-direction:column}
  .rxtu-zona{flex:1;min-height:0;overflow:auto;padding:24px 28px}
  .rxtu-eleg{display:grid;grid-template-columns:1fr 1fr;gap:24px 28px;align-content:start}
  .rxtu-gr{min-width:0} .rxtu-gr.todo{grid-column:1/-1}
  .rxtu-gr h3{margin:0 0 10px;font-size:17px;line-height:1.3;font-weight:700;letter-spacing:0;text-transform:none;color:inherit}
  .rxtu-ops{display:grid;grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);gap:10px}
  .rxtu .rxtu-op{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;min-height:88px;padding:12px 8px;border-radius:16px;border:2px solid transparent;background:var(--rxs);font-size:16px;font-weight:600;line-height:1.3;text-align:center;transition:background .15s,border-color .15s}
  .rxtu-op i{font-style:normal;font-size:28px;line-height:1.2}
  .rxtu .rxtu-op.que{align-items:flex-start;justify-content:flex-start;padding:16px;text-align:left}
  .rxtu-op small{display:block;font-size:15px;font-weight:400;line-height:1.45;color:var(--muted,#a99cc4)}
  .rxtu .rxtu-op.rxtu-f{flex-direction:row;gap:12px;min-height:60px} .rxtu-op.rxtu-f i{font-size:24px}
  .rxtu .rxtu-op[aria-pressed=true]{border-color:var(--accent,#9b6dff);background:color-mix(in srgb,var(--accent,#9b6dff) 24%,transparent)}
  .rxtu-op[aria-pressed=true] small{color:inherit}
  .rxtu-guia{flex:1;min-height:0;display:grid;grid-template-columns:290px minmax(0,1fr)}
  .rxtu-lado{overflow:auto;padding:20px 14px;border-right:1px solid var(--line,#ffffff22);background:var(--rxs)}
  .rxtu-lado ol{display:grid;gap:4px;margin:0;padding:0;list-style:none}
  .rxtu .rxtu-ir{display:flex;align-items:center;gap:12px;width:100%;min-height:48px;padding:8px 10px;border:0;border-radius:12px;background:none;font-size:15px;line-height:1.3;color:var(--muted,#a99cc4)}
  .rxtu .rxtu-ir:hover{background:var(--rxs)}
  .rxtu-ir b{flex:none;display:grid;place-items:center;width:30px;height:30px;border-radius:50%;background:var(--rxs);font-size:14px}
  .rxtu .rxtu-ir.ya{color:var(--text,#f3eefe)} .rxtu-ir.ya b{background:color-mix(in srgb,var(--ok,#59d99d) 30%,transparent)}
  .rxtu .rxtu-ir.aqui{color:var(--text,#f3eefe);font-weight:700;background:color-mix(in srgb,var(--accent,#9b6dff) 24%,transparent)} .rxtu-ir.aqui b{background:var(--accent,#9b6dff);color:var(--on-accent,#fff)}
  .rxtu-paso{max-width:600px;margin:0 auto;animation:rxtuPaso .25s ease}
  .rxtu-dib{display:block;width:min(330px,100%);height:auto;margin:0 auto 18px;color:var(--muted,#a99cc4)}
  .rxtu-dib g{opacity:.4} .rxtu-dib g.on{opacity:1;color:var(--accent,#9b6dff)} .rxtu-dib g.on .lleno{fill:color-mix(in srgb,var(--accent,#9b6dff) 28%,transparent)}
  .rxtu-num{display:flex;flex-wrap:wrap;align-items:center;gap:6px 12px;font-size:15px;color:var(--muted,#a99cc4)}
  .rxtu-donde{padding:4px 14px;border-radius:999px;background:color-mix(in srgb,var(--accent,#9b6dff) 24%,transparent);color:var(--text,#f3eefe);font-weight:700}
  .rxtu-paso h2{display:block;margin:12px 0 10px;font-size:28px;line-height:1.2;font-weight:700}
  .rxtu-txt{font-size:18px;line-height:1.65;overflow-wrap:break-word} .rxtu-txt small{font-size:15px;color:var(--muted,#a99cc4)}
  .rxtu-txt.rxtu-av{padding:14px 18px;border-radius:14px;background:color-mix(in srgb,var(--warn,#ffc15e) 14%,transparent)}
  .rxtu-txt code{font:15px ui-monospace,Consolas,monospace;background:var(--rxs);padding:3px 8px;border-radius:7px;user-select:all;overflow-wrap:anywhere}
  .rxtu-falla summary{cursor:pointer;font-weight:700;padding:8px 0} .rxtu-falla ul{display:grid;gap:10px;margin:6px 0 0;padding-left:22px;list-style:disc}
  .rxtu-barra{flex:none;display:none;height:5px;background:var(--rxs)} .rxtu-barra i{display:block;height:100%;background:var(--accent,#9b6dff);transition:width .3s}
  .rxtu-pie{flex:none;display:flex;gap:12px;justify-content:space-between;padding:16px 28px;border-top:1px solid var(--line,#ffffff22)}
  .rxtu .rxtu-bt{min-height:50px;padding:10px 24px;border-radius:14px;border:0;background:var(--rxs);font-size:17px;font-weight:600;text-align:center} .rxtu .rxtu-bt.pri{margin-left:auto;min-width:180px;background:var(--accent,#9b6dff);color:var(--on-accent,#fff)}
  @keyframes rxtuIn{from{opacity:0}} @keyframes rxtuPaso{from{opacity:0;transform:translateX(14px)}}
  @media (max-width:760px){
    .rxtu-capa{padding:0} .rxtu{width:100%;height:100%;border:0;border-radius:0;padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)}
    .rxtu-cab{padding:12px 12px 12px 20px} .rxtu-cab h2{font-size:20px} .rxtu-zona{padding:20px} .rxtu-pie{padding:12px 20px}
    .rxtu-eleg{grid-template-columns:minmax(0,1fr)} .rxtu-ops.alto{grid-auto-flow:row}
    .rxtu-guia{display:flex} .rxtu-lado{display:none} .rxtu-barra{display:block} .rxtu-dib{width:min(250px,80%)} .rxtu-paso h2{font-size:25px}
    .rxtu-pie .rxtu-bt.pri{flex:1;min-width:0}
  }
  @media (max-height:520px){
    .rxtu-capa{padding:0} .rxtu{width:100%;height:100%;border:0;border-radius:0} .rxtu-cab{padding:6px 12px 6px 20px} .rxtu-cab h2{font-size:18px} .rxtu-dib{display:none} .rxtu-zona{padding:14px 20px} .rxtu-pie{padding:8px 20px} .rxtu .rxtu-bt{min-height:44px;padding:6px 20px} .rxtu-lado{padding:10px}
  }
  @media (prefers-reduced-motion:reduce){.rxtu-capa,.rxtu-paso{animation:none}}`;

  // Dibujo de cada paso: el aparato donde hay que hacer algo se enciende.
  const dibujo = (o, d) => `<svg class="rxtu-dib" viewBox="0 0 330 130" fill="none" stroke="currentColor" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <g class="${d !== "cel" ? "on" : ""}"><rect class="lleno" x="12" y="12" width="136" height="84" rx="10"/><path d="M80 96v20M50 118h60"/>${d === "ok" ? `<path d="m62 55 13 13 25-27"/>` : `<path d="M34 34h40M34 50h64M34 66h28"/>`}</g>
    <g class="${d === "ok" ? "on" : ""}"><path d="M170 64h44" stroke-dasharray="1 14"/></g>
    <g class="${d !== "pc" ? "on" : ""}">${o.cel === "tv" ? `<rect class="lleno" x="232" y="26" width="90" height="62" rx="8"/><path d="M256 104h42"/>${d === "ok" ? `<path d="m264 57 9 9 17-18"/>` : ""}` : `<rect class="lleno" x="242" y="8" width="64" height="112" rx="13"/><path d="M267 105h14"/>${d === "ok" ? `<path d="m261 56 9 9 17-18"/>` : `<path d="M258 32h32M258 48h20"/>`}`}</g></svg>`;

  function abrir(op = {}) {
    if (document.querySelector(".rxtu-capa")) return;
    if (!document.getElementById("rxtu-css")) { const st = document.createElement("style"); st.id = "rxtu-css"; st.textContent = CSS; document.head.append(st); }
    let g = {}; try { g = JSON.parse(localStorage.getItem("rex.tutorial") || "{}") || {}; } catch (_) {}
    const o = { desde: op.desde || "pc", ip: op.ip || "", puerto: op.puerto || 47800, pc: g.pc || (op.desde === "pc" ? adivinarPC() : "win"), cel: g.cel || (op.desde === "cel" ? adivinarCel() : "android"), que: g.que || "control" };
    let n = -1, lista = [];
    const capa = document.createElement("div"); capa.className = "rxtu-capa";
    capa.innerHTML = `<div class="rxtu" role="dialog" aria-modal="true" aria-labelledby="rxtu-t"><div class="rxtu-cab"><h2 id="rxtu-t">Conectar PC y celular</h2><button class="rxtu-x" data-a="x" aria-label="Cerrar">✕</button></div><div class="rxtu-cuerpo"></div></div>`;
    const cuerpo = capa.querySelector(".rxtu-cuerpo");
    const ops = (k, m, clase = "", desc) => `<div class="rxtu-ops${clase ? " alto" : ""}">${Object.entries(m).map(([v, t]) => { const [ic, ...tx] = t.split(" "); return `<button class="rxtu-op ${clase}" data-k="${k}" data-v="${v}" aria-pressed="${o[k] === v}"><i aria-hidden="true">${ic}</i><span>${tx.join(" ")}</span>${desc ? `<small>${desc[v]}</small>` : ""}</button>`; }).join("")}</div>`;
    const pintar = () => {
      if (n < 0) {
        cuerpo.innerHTML = `<div class="rxtu-zona rxtu-eleg"><div class="rxtu-gr"><h3>Tu computador</h3>${ops("pc", PCS)}</div><div class="rxtu-gr"><h3>Tu celular o tele</h3>${ops("cel", CELS)}</div>
          <div class="rxtu-gr todo"><h3>¿Qué quieres hacer?</h3>${ops("que", QUES, "que", QUE_D)}</div>
          <div class="rxtu-gr todo"><h3>¿Dónde estás ahora?</h3>${ops("desde", { pc: "💻 Empiezo en el PC", cel: "📱 Empiezo en el celular" }, "rxtu-f")}</div></div>
          <div class="rxtu-pie"><button class="rxtu-bt pri" data-a="sig">Empezar</button></div>`;
        return;
      }
      const p = lista[n], ult = n === lista.length - 1, donde = { pc: o.pc === "mac" ? "En el Mac" : "En el PC", cel: o.cel === "tv" ? "En la tele" : "En el celular", ok: "Terminaste" }[p.d];
      cuerpo.innerHTML = `<div class="rxtu-barra"><i style="width:${((n + 1) / lista.length) * 100}%"></i></div>
        <div class="rxtu-guia"><nav class="rxtu-lado" aria-label="Pasos"><ol>${lista.map((x, i) => `<li><button class="rxtu-ir ${i < n ? "ya" : i === n ? "aqui" : ""}" data-i="${i}"${i === n ? ' aria-current="step"' : ""}><b>${i < n ? "✓" : i + 1}</b><span>${esc(x.t)}</span></button></li>`).join("")}</ol></nav>
        <div class="rxtu-zona"><div class="rxtu-paso">${dibujo(o, p.d)}<div class="rxtu-num"><span class="rxtu-donde">${donde}</span><span>Paso ${n + 1} de ${lista.length}</span></div>
          <h2>${esc(p.t)}</h2><div class="rxtu-txt${p.aviso ? " rxtu-av" : ""}">${p.h}</div></div></div></div>
        <div class="rxtu-pie"><button class="rxtu-bt" data-a="ant">${n ? "Anterior" : "Cambiar"}</button><button class="rxtu-bt pri" data-a="${ult ? "x" : "sig"}">${ult ? "Terminar" : "Siguiente"}</button></div>`;
      cuerpo.querySelector(".pri").focus();
      const lado = cuerpo.querySelector(".rxtu-lado"), aqui = lado.querySelector(".aqui"); lado.scrollTop = aqui.offsetTop - lado.clientHeight / 2;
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
      if (b.dataset.k) { o[b.dataset.k] = b.dataset.v; try { localStorage.setItem("rex.tutorial", JSON.stringify({ pc: o.pc, cel: o.cel, que: o.que })); } catch (_) {} const y = cuerpo.firstChild.scrollTop; pintar(); cuerpo.firstChild.scrollTop = y; return cuerpo.querySelector(`[data-k="${b.dataset.k}"][aria-pressed=true]`).focus({ preventScroll: true }); }
      if (b.dataset.i) { n = +b.dataset.i; return pintar(); }
      if (b.dataset.a === "x") return cerrar();
      if (b.dataset.a === "sig") { if (n < 0) lista = pasos(o); n++; }
      if (b.dataset.a === "ant") n--;
      pintar();
    });
    document.addEventListener("keydown", tecla, true);
    document.body.append(capa); pintar(); capa.querySelector(".pri").focus({ preventScroll: true });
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
