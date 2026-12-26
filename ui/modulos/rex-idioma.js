/*! REX Idioma v1.0 · la interfaz de REX en varios idiomas
 *  RexIdioma.poner('en')  ·  RexIdioma.actual  ·  RexIdioma.elegir() (ventana para escoger)
 *  - Español es el idioma original. Inglés trae un diccionario hecho a mano para lo principal.
 *  - Lo demás (y los otros idiomas) lo traduce el traductor local de REX, sin IA ni claves,
 *    una sola vez: queda guardado en este equipo y después funciona sin internet.
 *  - No traduce lo que escribe el jugador, nombres de juegos ni nada con [data-no-traducir].
 */
(function (root) {
  "use strict";
  const IDIOMAS = [
    ["es", "Español", "🇪🇸"], ["en", "English", "🇬🇧"], ["pt", "Português", "🇧🇷"],
    ["fr", "Français", "🇫🇷"], ["de", "Deutsch", "🇩🇪"], ["it", "Italiano", "🇮🇹"], ["ja", "日本語", "🇯🇵"], ["ko", "한국어", "🇰🇷"], ["zh", "中文", "🇨🇳"],
  ];
  // Lo principal, hecho a mano para que suene natural.
  const EN = {
    "📱 Tu celular te está enviando": "📱 Your phone is sending you", "📲 Enviando a tu celular": "📲 Sending to your phone", "✓ Ya está en el PC:": "✓ Now on the PC:", "✓ Ya está en tu celular:": "✓ Now on your phone:",
    "Se detuvo. Pídelo otra vez en el celular: sigue donde quedó.": "It stopped. Ask again on your phone: it resumes where it left off.", "Esperando al celular…": "Waiting for the phone…", "Terminando de guardar…": "Finishing saving…", "Envío con el celular": "Phone transfer",
    "Juegos": "Games", "Emuladores": "Emulators", "Consolas": "Consoles", "Celular": "Phone", "Mi PC": "My PC", "Actividad": "Activity", "Resumen": "Overview", "Trucos y partidas": "Cheats and saves", "Rendimiento": "Performance", "‹ Juegos": "‹ Games", "🎮 Juegos": "🎮 Games", "＋ Agregar juegos": "＋ Add games", "Traducción": "Translation", "Cambios": "Changes", "Versiones de REX": "REX versions", "En tu PC": "On your PC", "En la nube": "In the cloud", "Opciones avanzadas": "Advanced options", "Abrir": "Open", "Ver": "View", "Cambiar": "Change", "Modo": "Mode", "Traduciendo": "Translating", "falta": "left", "Todo se puede deshacer": "Everything can be undone", "Lo que REX cambió aquí": "What REX changed here", "Pasa sus textos a tu idioma": "Puts its text in your language", "Dinero, vida, objetos y más": "Money, health, items and more", "Juega o usa los trucos desde el teléfono": "Play or use cheats from your phone", "Una actualización del juego la quitó": "A game update removed it",
    "Cofre de partidas": "Save vault", "Guardar una copia de mis partidas": "Keep a copy of my saves", "REX guarda tus partidas muy comprimidas en este PC. Si borras un juego sin querer, al instalarlo otra vez te las devuelve.": "REX keeps your saves tightly compressed on this PC. If you delete a game by accident, it gives them back when you install it again.", "Todas las copias ocupan": "All copies take up", "Guardar ahora": "Save now", "Borrar todas las copias": "Delete all copies", "Devolver": "Restore", "El juego ya no está en su carpeta": "The game is no longer in its folder", "¿Guardar una copia de tus partidas?": "Keep a copy of your saves?", "Sí, guardarlas": "Yes, keep them", "¿Devolver tus partidas?": "Restore your saves?", "Este juego está sin partidas y REX tiene guardada una copia:": "This game has no saves and REX has a copy:", "Si algún día borras un juego sin querer, REX te devuelve tu progreso. Las copias van muy comprimidas y se quedan en este PC.\nPuedes activarlo, apagarlo o borrar las copias cuando quieras en Ajustes, «Cofre de partidas».": "If you ever delete a game by accident, REX gives you your progress back. Copies are tightly compressed and stay on this PC.\nYou can turn this on or off, or delete the copies, any time in Settings, «Save vault».",
    "Inicio": "Home", "Biblioteca": "Library", "Abrir juego": "Open game", "Traducir": "Translate", "Guardados": "Saves",
    "Monitor": "Monitor", "Ajustes": "Settings", "Cheats": "Cheats", "Estilo": "Style", "Fondo": "Background", "Mascota": "Mascot",
    "traductor de juegos": "game translator", "Hola de nuevo": "Welcome back", "Recientes": "Recent", "Más jugados": "Most played",
    "▶ Jugar": "▶ Play", "Jugar": "Play", "Cancelar": "Cancel", "Pausar": "Pause", "Limpiar": "Clear", "Comprobar": "Check",
    "Consola": "Console", "Calidad": "Quality", "Normal": "Normal", "Alta": "High", "Baja": "Low", "Media": "Medium", "Máximo": "Maximum", "Extremo": "Extreme",
    "Automática": "Automatic", "Equilibrado": "Balanced", "Animaciones": "Animations", "Preferencias": "Preferences",
    "Objetos": "Items", "Armas": "Weapons", "Armaduras": "Armor", "Variables": "Variables", "Interruptores": "Switches",
    "Oro": "Gold", "nivel": "level", "habilidades": "skills", "Español": "Spanish", "Inglés": "English", "Japonés": "Japanese",
    "Chino": "Chinese", "Coreano": "Korean", "Ruso": "Russian", "Francés": "French", "Alemán": "German", "Portugués": "Portuguese",
    "Compartir la traducción": "Share the translation", "Crea un parche con tu nombre para que otros traduzcan su juego sin tener REX, o pon el que te pasaron.": "Make a patch with your name so others can translate their game without REX, or apply one you were given.", "Crear parche": "Create patch", "Abrir un parche": "Open a patch", "Crear parche para compartir": "Create a patch to share", "Este juego": "This game", "Otra traducción": "Another translation", "Juego original": "Original game", "Juego traducido": "Translated game", "Sin elegir": "Not chosen", "Versión del juego": "Game version", "Traducido con": "Translated with", "Hecho por": "Made by", "Versión del parche": "Patch version", "Notas y contacto (opcional)": "Notes and contact (optional)", "Notas para quien lo use": "Notes for whoever uses it", "Contacto o página": "Contact or page", "Programa (.exe)": "Program (.exe)", "Archivo (.rexparche)": "File (.rexparche)", "Se abre solo, sin tener REX. Windows puede avisar porque no está firmado.": "Opens by itself, without REX. Windows may warn because it isn't signed.", "Más liviano. Se abre con REX o con cualquier parche .exe de REX.": "Lighter. Opens with REX or any REX .exe patch.", "El parche solo lleva lo que cambió la traducción, nunca el juego. Quien lo reciba elige la carpeta de su juego y lo aplica.": "The patch only carries what the translation changed, never the game. Whoever gets it picks their game folder and applies it.", "Guardar parche": "Save patch", "Carpeta del juego": "Game folder", "Quitar traducción": "Remove translation", "REX está creando o poniendo un parche de traducción.": "REX is creating or applying a translation patch.",
    "¿Seguro que quieres cerrar REX?": "Are you sure you want to close REX?", "Cerrar REX": "Close REX", "Seguir en REX": "Stay in REX", "Dejarlo junto al reloj": "Keep it next to the clock",
    "No volver a preguntar si no hay nada en marcha": "Don't ask again when nothing is running", "Ahora mismo:": "Right now:",
    "Recomendado": "Recommended", "Juego": "Game", "Cómo traducir": "How to translate", "Traducir": "Translate", "Poner en el juego": "Put it in the game", "Todo listo para traducir": "Ready to translate",
    "Solo falta ponerla en el juego": "Just put it in the game", "Traduciendo el juego": "Translating the game", "Listo: el juego ya está traducido": "Done: the game is translated",
    "Elige el juego que quieres traducir": "Choose the game you want to translate", "Traducir sin IA": "Translate without AI", "Conseguir la clave ↗": "Get the key ↗",
    "Sin IA": "No AI", "Modelo": "Model", "Resultado": "Result", "Traducidas": "Translated", "Fallidas": "Failed", "Restante": "Remaining",
    "Reintentos": "Retries", "Frases/s": "Lines/s", "Temperatura": "Temperature", "Acelerador": "Booster", "Descartar": "Discard",
    "Sin cambios": "No changes", "Clásico": "Classic", "Nuevo del diseñador": "Designer's new look", "Diseño de la app": "App design",
    "Fondo animado": "Animated background", "El del estilo": "Style default", "📂 Abrir juego": "📂 Open game", "➕ Agregar juego": "➕ Add game",
    "🎮 Biblioteca": "🎮 Library", "Desde memoria": "From memory", "¿Qué es esto?": "What is this?", "Modo adaptable": "Adaptive mode",
    "▶ Ver la intro": "▶ Watch the intro", "Clave de la API": "API key", "Probar conexión": "Test connection", "Elige un juego…": "Choose a game…",
    "Mods y herramientas": "Mods and tools", "En la página de cada juego puedes poner mods, apagarlos y volver al original. En Herramientas ves por qué un juego no abre.": "On each game's page you can add mods, switch them off and go back to the original. Tools shows you why a game won't open.",
    "¿No sabes qué jugar?": "Not sure what to play?", "La Sala elige por ti con una ruleta y tiene retos, un torneo de portadas y un diario de lo que juegas.": "The Lounge picks for you with a wheel, and has challenges, a cover tournament and a diary of what you play.",
    "Empieza por tus juegos": "Start with your games", "Agrega la carpeta de un juego y REX te dice con qué está hecho y qué puedes hacer con él. Cada juego tiene su propia página.": "Add a game folder and REX tells you what it was made with and what you can do with it. Every game has its own page.", "Traduce tus juegos": "Translate your games", "Abre un juego y entra en Traducir. Funciona en tu PC sin internet o en la nube, y ves cada frase mientras se traduce. Los archivos originales quedan guardados.": "Open a game and go to Translate. It works offline on your PC or in the cloud, and you see each line as it is translated. The original files are kept.", "En la página de cada juego puedes cambiar dinero, objetos o niveles de tus partidas. REX siempre hace una copia antes.": "On each game's page you can change the money, items or levels in your saves. REX always makes a copy first.", "Tus juegos en el celular": "Your games on your phone", "Copia un juego del PC al celular o del celular al PC, o juega en el celular lo que corre en tu PC.": "Copy a game from PC to phone or from phone to PC, or play what runs on your PC on your phone.", "Tus partidas van contigo": "Your saves go with you", "Las partidas pasan del PC al celular y del celular al PC, y sigues donde ibas. En la app del celular, toca el juego y elige «Partidas con el PC».": "Saves move from PC to phone and from phone to PC, and you pick up where you left off. In the phone app, tap the game and choose «Partidas con el PC» (saves with the PC).", "Quitar este aviso": "Remove this notice", "Conectar mi celular": "Connect my phone", "Android y consolas en tu PC": "Android and consoles on your PC", "Abre juegos de Android en el PC, o los que ya tienes en tu celular. Aquí también están los emuladores de consolas.": "Open Android games on your PC, or the ones already on your phone. Console emulators are here too.", "Ver juegos de Android": "See Android games", "Que tu PC rinda más": "Get more from your PC", "Mira cuánto usa tu PC y déjalo listo para jugar con un botón. Todo se puede deshacer.": "See how busy your PC is and get it ready to play with one button. Everything can be undone.", "Tu mascota tiene casa": "Your mascot has a home", "Juega, traduce y cumple misiones para ganar cajas con mascotas, muebles y gorros.": "Play, translate and complete missions to win boxes with mascots, furniture and hats.", "Ver mis cajas": "See my boxes", "Saltar tutorial": "Skip tutorial", "Siguiente": "Next", "Empezar a usar REX": "Start using REX", "Tutorial de REX": "REX tutorial",
    "Elige tu mascota": "Choose your mascot", "Todos a nivel 99": "Everyone to level 99", "Buscando Ollama…": "Looking for Ollama…",
    "↺ Deshacer": "↺ Undo", "↺ Deshacer último": "↺ Undo last", "💾 Guardar cambios": "💾 Save changes", "⚡ Optimizar ahora": "⚡ Optimize now",
    "IA local (Ollama)": "Local AI (Ollama)", "💰 Dinero y objetos": "💰 Money and items", "Guardados y cheats": "Saves and cheats",
    "✓ Aplicar al juego": "✓ Apply to game", "Pega tu clave aquí": "Paste your key here", "🔄 Revisar otra vez": "🔄 Check again",
    "👤 Centro de cuentas": "👤 Account center", "Elegir otra carpeta": "Choose another folder", "Escribe un comando…": "Type a command…",
    "🔁 Cambiar de perfil": "🔁 Switch profile", "Empieza por un juego": "Start with a game", "Ningún juego abierto": "No game open",
    "Descargando el modelo": "Downloading the model", "Perfil, voz y mascota": "Profile, voice and mascot", "Sonidos de la interfaz": "Interface sounds",
    "⚡ Optimizar para mi PC": "⚡ Optimize for my PC", "Suelta aquí la carpeta": "Drop the folder here", "Buscar acción o ajuste…": "Search an action or setting…",
    "Qué hay en esta versión": "What's in this version", "Quitar de la biblioteca": "Remove from library", "📂 Buscar en una carpeta": "📂 Scan a folder",
    "↺ Deshacer optimización": "↺ Undo optimization", "Tu biblioteca está vacía": "Your library is empty", "Buscar por nombre o motor…": "Search by name or engine…",
    "⚙ Todos los ajustes (Ctrl+,)": "⚙ All settings (Ctrl+,)", "🖼 Usar mi imagen, GIF o video": "🖼 Use my image, GIF or video",
    "Todo se guarda solo y se aplica al instante.": "Everything saves itself and applies instantly.",
    "Abre la carpeta de un juego y REX te dice qué se puede hacer con él.": "Open a game folder and REX tells you what it can do with it.",
    "Idioma de REX": "REX language", "¿En qué idioma quieres usar REX?": "Which language do you want to use REX in?",
    "🎨 Apariencia avanzada": "🎨 Advanced appearance", "🎮 Biblioteca y juegos": "🎮 Library and games", "🌐 Traducción": "🌐 Translation",
    "🛠 Cheats y guardados": "🛠 Cheats and saves", "🔔 Inicio y avisos": "🔔 Startup and notifications", "💾 Tus ajustes": "💾 Your settings",
    "Buenos días": "Good morning", "Buenas tardes": "Good afternoon", "Buenas noches": "Good evening", "Seguir jugando": "Continue playing",
    "Seguir traduciendo": "Continue translating", "🧠 Menú externo por memoria": "🧠 External memory menu",
    // v0.36: menú lateral y primera vez (el traductor local aún no está descargado cuando se crea el perfil).
    "¿Quieres actualizar REX?": "Do you want to update REX?", "Hay una nueva versión:": "There is a new version:", "Tienes la": "You have", "Tus juegos, partidas y ajustes se quedan como están.": "Your games, saves and settings stay as they are.",
    "Ahora no": "Not now", "Ocultar": "Hide", "Ver novedades": "What's new", "Ocultar novedades": "Hide what's new", "Actualizar": "Update", "Actualizar REX": "Update REX", "Ver la descarga": "See the download", "Actualización lista:": "Update ready:", "Preparando…": "Getting ready…",
    "Historial": "History", "Actualizaciones": "Updates", "Conectar con Android": "Connect with Android", "Cerrar": "Close", "Ollama no conectado": "Ollama not connected",
    "Hola, soy REX": "Hi, I'm REX", "Nuevo perfil": "New profile", "¿Cómo te llamo? Lo uso para saludarte cada vez que abras la app.": "What should I call you? I use it to greet you every time you open the app.",
    "Nombre": "Name", "Tu nombre o apodo": "Your name or nickname", "¿Cómo te saludo?": "How should I greet you?", "Bienvenido": "Welcome (male)", "Bienvenida": "Welcome (female)",
    "Te damos la bienvenida": "Welcome (neutral)", "Continuar": "Continue", "Atrás": "Back", "Empezar": "Start", "¿De dónde eres?": "Where are you from?",
    "Así te saludo con palabras de tu tierra y elijo una voz con tu acento.": "So I can greet you with local words and pick a voice with your accent.",
    "Otro país": "Another country", "Hablarme como en mi país": "Talk to me like back home", "Elige tu fondo": "Choose your background",
    "Elige tu mascota": "Choose your mascot", "Te acompaña en REX y tiene su propia casita. Escoge también cómo se dibuja.": "It keeps you company in REX and has its own little house. Choose how it is drawn, too.",
    "Pixel clásico": "Classic pixel", "Mostrar la mascota": "Show the mascot", "REX a tu gusto": "REX your way", "Solo lo básico. Todo se puede cambiar después en Ajustes.": "Just the basics. You can change it all later in Settings.",
    "¿Cómo es tu computador?": "What is your computer like?", "Potente: con todos los efectos": "Powerful: all the effects", "Normal": "Average", "Lento: que vaya liviano": "Slow: keep it light", "Diseño": "Design",
    "Traducir mis juegos al": "Translate my games to", "Sonidos de REX": "REX sounds", "Abrir REX al encender el PC": "Open REX when the PC starts", "Listo, REX quedó a tu gusto": "Done, REX is set up your way",
    "Se ve detrás de la app y en tu intro. Puedes cambiarlo cuando quieras.": "It shows behind the app and in your intro. You can change it anytime.",
    "Ojo": "Eye", "Agujero negro": "Black hole", "Neón": "Neon", "Suave": "Soft", "Galaxia": "Galaxy", "Océano": "Ocean", "Voz de bienvenida": "Welcome voice",
    "REX puede decir tu nombre en voz alta al abrir. Usa las voces en español del sistema, sin internet.": "REX can say your name out loud when it opens. It uses the system's Spanish voices, offline.",
    "Tu avance": "Your progress", "Logros de Steam": "Steam achievements", "Misiones": "Quests", "Cofres y tesoros": "Chests and treasure", "Nivel": "Level", "Vas por": "You are at",
    "Tiempo en tu partida": "Time in your save", "Jugado desde REX": "Played from REX", "Última partida guardada": "Last save", "Lo abriste": "You opened it",
    "Este juego no guarda un total que REX pueda leer, así que no hay porcentaje.": "This game doesn't keep a total REX can read, so there is no percentage.", "Todavía no hay nada que contar. Juega y guarda una partida.": "Nothing to show yet. Play and save a game.",
    "Saludarme con voz": "Greet me out loud", "Probar la voz": "Try the voice", "¿Quién va a jugar?": "Who's playing?",
  };
  // El celular usa este mismo archivo (android/movil/rex-idioma.js) con otras opciones y sus propios diccionarios.
  const OP = root.RexIdiomaOpciones || {}, DIC = root.RexIdiomaDic || { en: EN };
  const LS = "rex-idioma", CACHE = l => "rex-idioma-cache-" + l;
  const originales = new WeakMap();   // nodo de texto → texto en español
  const attrOrig = new WeakMap();     // elemento → { placeholder, title, aria-label }
  let actual = localStorage.getItem(LS) || "es", cache = {}, obs = null, cola = new Set(), timer = null;

  const util = t => /[A-Za-zÁÉÍÓÚáéíóúñÑ]{2}/.test(t) && t.length < 400;
  const saltar = el => !el || el.closest?.("input,textarea,script,style,code,pre,[contenteditable],[data-no-traducir],.det-titulo,.juego .pie b,.rxi-cab h1 ~ *[data-nombre]" + (OP.saltar ? "," + OP.saltar : ""));

  function cargarCache() { try { cache = JSON.parse(localStorage.getItem(CACHE(actual)) || "{}"); } catch (e) { cache = {}; } }
  function guardarCache() { try { localStorage.setItem(CACHE(actual), JSON.stringify(cache)); } catch (e) {} }

  // Separa espacios y emoji/símbolos del principio para traducir solo el texto.
  function partir(t) {
    const m = t.match(/^(\s*[^\p{L}\p{N}¿¡«"(]*)([\s\S]*?)(\s*)$/u);
    return m ? [m[1], m[2], m[3]] : ["", t, ""];
  }
  function sinNumeros(t) {
    const nums = [], clave = t.replace(/\d+(?:[.,]\d+)*/g, n => (nums.length < 10 ? `{${nums.push(n) - 1}}` : n));
    return [clave, nums];
  }
  // Deja la traducción de una frase con números lista para otros números; null si alguno cambió o se repite.
  function plantilla(t, nums) {
    if (new Set(nums).size !== nums.length) return null;
    let falta = new Set(nums.map(String));
    const r = t.replace(/\d+(?:[.,]\d+)*/g, n => { const i = nums.indexOf(n); if (i < 0 || !falta.delete(n)) { falta = null; return n; } return `{${i}}`; });
    return falta && !falta.size ? r : null;
  }
  function buscar(es, soloDic) {
    if (actual === "es") return es;
    const d = DIC[actual] || {};
    if (d[es.trim()]) return es.replace(es.trim(), d[es.trim()]);
    const [a, nucleo, z] = partir(es);
    if (d[nucleo]) return a + d[nucleo] + z;
    if (soloDic) return null;
    if (cache[nucleo]) return a + cache[nucleo] + z;
    // «Faltan 12 min» y «Faltan 11 min» son la misma frase: se traduce una vez y se cambian los números.
    const [clave, nums] = sinNumeros(nucleo);
    if (nums.length && (d[clave] || cache[clave])) return a + (d[clave] || cache[clave]).replace(/\{(\d)\}/g, (_, i) => nums[i]) + z;
    if (util(nucleo)) cola.add(nucleo);
    return null;
  }

  function traducirNodo(n) {
    if (n.nodeType === 3) {
      if (saltar(n.parentElement)) return;
      if (!originales.has(n)) { if (!util(n.data)) return; originales.set(n, n.data); }
      const es = originales.get(n), t = actual === "es" ? es : (buscar(es, OP.soloDiccionario && n.parentElement?.closest(OP.soloDiccionario)) ?? es);
      if (t != null && n.data !== t) n.data = t;
      return;
    }
    if (n.nodeType !== 1 || saltar(n)) return;
    for (const at of ["placeholder", "title", "aria-label", "data-rx-tip"]) {
      if (!n.hasAttribute(at)) continue;
      const o = attrOrig.get(n) || {}; if (!(at in o)) { o[at] = n.getAttribute(at); attrOrig.set(n, o); }
      const t = actual === "es" ? o[at] : (buscar(o[at]) ?? o[at]);
      if (t != null && n.getAttribute(at) !== t) n.setAttribute(at, t);
    }
    const w = document.createTreeWalker(n, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    let x; while ((x = w.nextNode())) { if (x.nodeType === 3) traducirNodo(x); else if (x.attributes.length) traducirNodo.attrs(x); }
  }
  traducirNodo.attrs = el => {
    if (saltar(el)) return;
    for (const at of ["placeholder", "title", "aria-label", "data-rx-tip"]) {
      if (!el.hasAttribute(at)) continue;
      const o = attrOrig.get(el) || {}; if (!(at in o)) { o[at] = el.getAttribute(at); attrOrig.set(el, o); }
      const t = actual === "es" ? o[at] : (buscar(o[at]) ?? o[at]);
      if (t != null && el.getAttribute(at) !== t) el.setAttribute(at, t);
    }
  };

  // Lo que no está en el diccionario se manda al traductor local en tandas.
  async function vaciarCola() {
    timer = null;
    if (actual === "es" || !cola.size) return;
    const inv = OP.traducir || (root.__TAURI__?.core ? (textos, destino) => root.__TAURI__.core.invoke("ui_traducir", { textos, destino }) : null); if (!inv) { cola.clear(); return; }
    const lote = [...cola].slice(0, 60); lote.forEach(t => cola.delete(t));
    try {
      const r = await inv(lote, actual);
      lote.forEach((t, i) => { if (!r[i] || r[i] === t) return; const [clave, nums] = sinNumeros(t), p = nums.length ? plantilla(r[i], nums) : null; if (p) cache[clave] = p; else cache[t] = r[i]; });
      guardarCache(); pausar(() => traducirNodo(document.body));
    } catch (e) { console.warn("idioma", e); return; }
    if (cola.size) timer = setTimeout(vaciarCola, 50);
  }
  function programar() { if (cola.size && !timer) timer = setTimeout(vaciarCola, 300); }
  function pausar(fn) { obs?.disconnect(); fn(); observar(); }
  function observar() {
    if (!obs) obs = new MutationObserver(ms => {
      pausar(() => { for (const m of ms) { if (m.type === "characterData") { originales.delete(m.target); traducirNodo(m.target); } else m.addedNodes.forEach(traducirNodo); } });
      programar();
    });
    obs.observe(document.body, { childList: true, subtree: true, characterData: true });
  }

  function poner(l, elegido) {
    if (elegido) localStorage.setItem(LS + "-elegido", "1");
    if (!IDIOMAS.some(x => x[0] === l)) l = "es";
    actual = l; localStorage.setItem(LS, l); document.documentElement.lang = l;
    cargarCache(); pausar(() => traducirNodo(document.body)); programar();
    api.actual = l;
  }

  /* Ventana para elegir idioma (la primera vez y desde Ajustes). */
  function elegir() {
    return new Promise(ok => {
      const c = document.createElement("div");
      c.setAttribute("data-no-traducir", "");
      c.style.cssText = "position:fixed;top:0;right:0;bottom:0;left:0;z-index:90;display:grid;place-items:center;background:rgba(6,4,12,.82);backdrop-filter:blur(14px);font-family:'Segoe UI Variable','Segoe UI',sans-serif;color:#f5f1ff";
      c.innerHTML = `<div style="display:grid;gap:18px;justify-items:center;padding:28px;max-width:560px">
        <img src="logo/icono_128.png" alt="" style="width:76px;border-radius:18px">
        <div style="font-size:24px;font-weight:700;text-align:center">¿En qué idioma quieres usar REX?<div style="font-size:15px;opacity:.65;font-weight:400;margin-top:4px">Which language do you want to use REX in?</div></div>
        <div style="display:grid;grid-template-columns:repeat(3,minmax(140px,1fr));gap:10px">${IDIOMAS.map(([id, n, f]) => `<button data-l="${id}" style="font:inherit;font-weight:600;color:inherit;padding:14px 12px;border-radius:14px;border:1px solid rgba(255,255,255,.18);background:${id === actual ? "linear-gradient(135deg,#c9b6ff,#ff6ad5);color:#1a0f28" : "rgba(255,255,255,.06)"};cursor:pointer">${f} ${n}</button>`).join("")}</div>
        <p style="margin:0;opacity:.6;font-size:13px;text-align:center">Lo puedes cambiar cuando quieras en Ajustes · You can change it anytime in Settings</p></div>`;
      document.body.append(c);
      c.querySelectorAll("[data-l]").forEach(b => b.onclick = () => { localStorage.setItem(LS + "-elegido", "1"); c.remove(); poner(b.dataset.l); ok(b.dataset.l); });
    });
  }

  // Más textos hechos a mano (idiomas/textos.*.js). Lo que ya estaba en el diccionario principal manda.
  const sumar = (l, d) => { DIC[l] = Object.assign({}, d, DIC[l]); if (actual === l && document.body) pausar(() => traducirNodo(document.body)); };
  const api = { sumar, poner, elegir, IDIOMAS, actual, primeraVez: () => !localStorage.getItem(LS + "-elegido"), t: es => (actual === "es" ? es : buscar(es) ?? es) };
  root.RexIdioma = api;
  const arrancar = () => { observar(); if (actual !== "es") poner(actual); };
  if (document.body) arrancar(); else addEventListener("DOMContentLoaded", arrancar);
})(window);
