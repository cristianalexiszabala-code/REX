/*! REX Ajustes · English. Format: key: [label, description, option labels, button text]. Missing keys fall back to Spanish. */
(function (root) {
const I = (root.RexAjustesIdiomas = root.RexAjustesIdiomas || {});
I.en = {
  _ui: { bdAbrir: "Open REX", bdSalir: "Quit REX", bdJugar: "Play {j}", bdModo: "REX mode", bdCelular: "Phone connection", titulo: 'Settings', buscar: 'Search a setting…', restablecerSeccion: 'Reset section', nada: "I couldn't find any setting with that name.", porDefecto: 'Back to default', pulsaCambiar: 'Click to change', pulsaCombinacion: 'Press the key combination…', cerrar: 'Close settings', cerrarEsc: 'Close (Esc)', seccionRestablecida: 'Section reset', exportados: 'Settings exported', importados: 'Settings imported', noEsArchivo: "That file isn't a REX settings file", seguro: 'Sure? Click again', todoRestablecido: 'Everything is back to default', yaSeUsa: '{t} is already used by "{e}"', automatico: 'Automatic', otroColor: 'Other color', version: 'Settings' },
  _cats: { idioma: 'Language & region', apariencia: 'Appearance', fondo: 'Animated background', animaciones: 'Animations', inicio: 'Home screen', botones: 'Buttons', rendimiento: 'Performance', monitor: 'PC monitoring', notif: 'Notifications', sonido: 'Sound & voice', juegos: 'Games & covers', traduccion: 'Translation', cheats: 'Cheats & mod menu', mascota: 'Mascot', atajos: 'Shortcuts', acces: 'Accessibility', datos: 'Privacy & data', avanzado: 'Advanced', acerca: 'About REX' },
  'ui.acento': ['Accent color', 'Automatic uses the color of your current background.'],
  'ui.tema': ['Panels', 'How dark panels look over the background.', ['Light', 'Dark', 'Very dark']],
  'ui.transparencia': ['Panel transparency', 'How much of the background shows through panels.'],
  'ui.desenfoque': ['Glass blur'], 'ui.esquinas': ['Rounded corners'], 'ui.texto': ['Text size'],
  'ui.densidad': ['Density', 'Space between elements.', ['Compact', 'Normal', 'Spacious']],
  'ui.fuente': ['Font', '', ['Segoe UI (Windows)', 'Rounded', 'Monospace', 'Serif']],
  'ui.barraTitulo': ['Custom window bar', 'The top bar with minimize, maximize and close in REX style.'],
  'ui.contraste': ['High contrast', 'Whiter text and stronger borders.'],
  'fondo.id': ['Background'],
  "fondo.escritorio": ["Put it on the Windows desktop", "Behind your icons, even with REX closed. You choose how and for how long.", null, "Choose how…"], 'fondo.imagen': ['Use my own image', 'Set your own picture as background, with soft parallax.', null, 'Choose image…'],
  'fondo.soloEste': ['Settings only for this background', 'When on, the changes below are saved only for the current background.'],
  'fondo.velocidad': ['Motion speed'], 'fondo.cursor': ['Cursor reaction', 'How much the background follows the mouse.'],
  'fondo.deriva': ['Motion when idle', 'The camera sways slowly so the background stays alive.'],
  'fondo.ondaClic': ['Light wave on click'], 'fondo.luzCursor': ['Light under the cursor'], 'fondo.brillo': ['Brightness'], 'fondo.contraste': ['Contrast'],
  'fondo.saturacion': ['Saturation', '0% makes it black and white.'], 'fondo.tono': ['Hue', 'Rotates all the background colors.'],
  'fondo.vineta': ['Vignette (dark edges)'], 'fondo.grano': ['Film grain'], 'fondo.fundido': ['Crossfade when switching'],
  'fondo.porJuego': ['Background per game', 'When you pick a game, REX sets a matching background.'],
  'fondo.oscurecer': ['Darken behind menus', 'Easier to read over very bright backgrounds.'],
 
  'fondo.porPantalla': ['A different background on each screen', 'Home, library, cheats and translations each with their own.'],
  'fondo.desenfoqueMenus': ['Blur background when menus open'],
  'anim.activas': ['Animations', 'Turn them off so everything changes instantly.'], 'anim.velocidad': ['Animation speed'],
  'anim.fisica': ['Motion physics', 'Soft floats more; Lively bounces more.', ['Soft', 'Normal', 'Lively']],
  'anim.transicion': ['Screen transition', '', ['Slide', 'Fade', 'Zoom', 'None']],
  'anim.entrada': ['Cascade entrance', 'Elements appear one after another.'], 'anim.inclinacion': ['3D tilt on covers'],
  'anim.reflejo': ['Light glare on cards'], 'anim.magnetico': ['Magnetic buttons', 'How much the main button follows the cursor.'],
  'anim.onda': ['Ripple when clicking buttons'], 'anim.chispas': ['Sparks on the loading screen'],
  'anim.introSalida': ["How the welcome leaves", "The black screen sinks, dissolves or opens like a portal onto Home.", ["Sinks", "Dissolves", "Portal"]],
  'anim.intro': ['Welcome intro', '', ['Full', 'Short', "Don't show"]],
  'anim.reducir': ['Reduce motion', 'System follows your Windows setting.', ['System', 'Yes', 'No']],
  'anim.hover': ['Hover effect', '', ['Lift', 'Glow', 'Grow', 'None']], 'anim.cursorEstela': ['Light trail behind the cursor'],
  'anim.confeti': ['Confetti when a translation or achievement finishes'], 'anim.parallax': ['Interface depth (parallax)', 'Panels move a little with the cursor, above the background.'],
  'ini.abrirEn': ['When REX opens, go to', '', ['Home', 'Library', 'Last game']], 'ini.saludo': ['Greeting by time of day', '"Good morning", "Good afternoon"…'],
  'ini.seguir': ['"Continue playing" card'], 'ini.recientes': ['Recent games shown'], 'ini.consejos': ['Tip of the day'],
  'ini.estadisticas': ['Weekly summary', 'Hours played, lines translated and achievements.'], 'ini.banner': ['Game banner behind "Continue playing"'],
  'bt.estilo': ['Button style', 'Try them in the preview below.', ['Shine', 'Glass', 'Neon', 'Flat']], 'bt.borde': ['Spinning light border', 'On the main button.'],
  'bt.destello': ['Shine on hover'], 'bt.resplandor': ['Glow'], 'bt.forma': ['Shape', '', ['Square', 'Rounded', 'Pill']], 'bt.vista': ['Preview'],
  'rend.calidad': ['Background quality', 'Auto adjusts itself to stay smooth.', ['Auto', 'Low', 'Medium', 'High', '4K']],
  'rend.fps': ['Max FPS'], 'rend.fpsSinFoco': ['FPS with REX in the background', '', ['Pause', '15', '30', '60']],
  'rend.modoJuego': ['While you play', 'Frees the GPU for the game.', ['Pause background', 'Slow background', "Don't change"]],
  'rend.verFps': ['Show FPS counter'], 'rend.aceleracion': ['GPU acceleration in menus', 'Blur and shadows on the graphics card.'],
  'mon.activo': ['Show PC usage in REX', 'CPU, RAM, GPU and temperatures.'], 'mon.intervalo': ['Refresh every', '', ['0.5 s', '1 s', '2 s', '5 s']],
  'mon.overlay': ['Mini panel over the game', 'FPS, CPU, GPU and more while you play, like Steam. A tiny native window (no browser): almost no cost. Not visible in exclusive fullscreen: use borderless window.'], 'mon.posicion': ['Where the mini panel goes', 'Corners, top or bottom center, or on a side (as a column).'],
  'mon.tamano': ['Mini panel size', '', ['Small', 'Normal', 'Large']], 'mon.opacidad': ['Mini panel opacity'],
  'mon.verFps': ['Show FPS', 'Real frames per second, with Intel PresentMon (free, 1 MB). Downloaded from GitHub the first time and its fingerprint is checked.'],
  'mon.verGen': ['Show generated frames (frame generation)', 'AMD AFMF and Intel XeSS-FG. With DLSS-FG or Lossless Scaling they are already included in FPS.'],
  'mon.verBajo': ['Show "1% low"', 'FPS of the slowest moments: if much lower than FPS, the game stutters.'], 'mon.verMs': ['Show frame time (ms)'],
  'mon.verCpu': ['Show CPU usage'], 'mon.verGpu': ['Show GPU usage'], 'mon.verTemp': ['Show temperatures', 'GPU temperature comes from Windows. CPU only if the PC shares it without admin; many laptops do not.'],
  'mon.verRam': ['Show RAM'], 'mon.verVram': ['Show GPU memory (VRAM)'], 'mon.verBat': ['Show battery'],
  'mon.fpsPermiso': ['Permission to measure FPS', 'Windows only lets admins or the "Performance Log Users" group measure FPS. This adds you to that group: asks once, then sign out and back in. Use it if the panel says "no permission".', null, 'Grant…'], 'mon.alertaTemp': ['Warn if temperature goes above'],
  'not.windows': ['Windows notifications', 'Corner alerts even when REX is minimized.'], 'not.sonido': ['Sound with each alert'],
  'not.noMolestar': ["Don't disturb while playing", 'Keeps alerts and shows them when the game closes.'], 'not.duracion': ['How long alerts stay'],
  'not.posicion': ['Where alerts appear', '', ['Top', 'Bottom right', 'Bottom center']], 'not.actualizaciones': ['Tell me about new REX versions'],
  'son.activos': ['Interface sounds'], 'son.volumen': ['Sound volume'], 'son.hover': ['Sound on hover'], 'voz.activa': ['REX voice'],
  'voz.motor': ['Voice engine', '', ['Kokoro (official, offline)', 'Windows voices', 'Piper (offline)', 'Your country accent (online)']],
  'voz.volumen': ['Voice volume'], 'voz.velocidad': ['Voice speed'], 'voz.avisos': ['Spoken alerts', 'REX says out loud when a translation or patch finishes.'], 'voz.pais': ['Talk like in my country'],
  'jg.portadaAuto': ['Automatic covers', "Uses the game's logo or its Steam cover when online."],
 
  'jg.forma': ['Cover shape', '', ['Portrait', 'Landscape', 'Square']], 'jg.tamano': ['Cover size'],
  'jg.orden': ['Sort library by', '', ['Recently played', 'Name', 'Engine', 'Most played']], 'jg.verMotor': ['Show the engine on the cover'],
 
  'tr.idioma': ['Translate to', '', ['Spanish', 'English', 'Portuguese']], 'tr.motor': ['Translator', '', ['Local, offline', 'Local AI', 'Online']],
  'tr.copia': ['Back up before translating', 'A .bak of the original files is always kept.'], 'tr.avisar': ['Notify when done'],
  'ch.confirmar': ['Confirm before applying a cheat'], 'ch.copia': ['.bak copy before editing a save', 'Always recommended.'], 'ch.opacidad': ["Mod menu opacity", "Lower shows the game behind it."],
  'ch.tamano': ['Mod menu size'], 'ch.posicion': ['Mod menu position', '', ['Left', 'Center', 'Right']], 'ch.pausa': ["Pause the game when the mod menu opens", "In RPG Maker MV and MZ. Visual novels already wait on their own."], 'ch.favoritos': ["Show my favorite cheats first", "The ones you mark with ★ inside the mod menu."],
  "masc.reacciones": ["React to what happens", "Celebrates, worries when something fails and greets you after a game."],
  "masc.apartarse": ["Stay out of the way", "If it covers a button, it walks away or turns see-through."],
  "ini.paraTi": ["\"For you\" row", "What you can do now with your games."],
  "rend.autoBajar": ["Lower effects if REX is slow", "Removes blur and shadows until you close REX, and lets you know."],
  "ui.modo": ["REX mode", "Changes background, animations, blur and pet in one tap. Light is for slow PCs.", ["Pretty", "Balanced", "Light"]],
  "av.inicioOculto": ["Start hidden next to the clock", "When the PC turns on, REX doesn't open its window: click its icon when you want it."],
  "anim.arranque": ["When REX opens", "Direct skips the loading screen, greeting and sound.", ["Normal", "Direct"]],
  "av.arranque": ["How long it takes to open", "The last times you opened REX on this PC."],
  "jg.ventana": ["Game windows", "How they look when they open. Each game can have its own under Performance. While you play, Ctrl+Alt+Enter turns full screen on and off.", ["As is", "Centered", "Full screen", "Stretched"]],
  "jg.acelerador": ["Maximum boost for new games", "Games you add start with the Maximum profile."],
  "dt.estadisticas": ["Count achievements and totals", "Only on this PC. Nothing leaves your computer."],
  "fondo.horario": ["Change the background by time of day", "Ocean by day and Galaxy at night."],
  "av.cache": ["REX cleanup", "See how much space REX uses and choose what to delete.", null, "View"],
  "jg.portadaPropia": ["Your own image for a game", "", null, null, "<p class=\"rxa-nota\">Open a game in the Library and press “🖼 Images” to change its cover, background and logo.</p>"],
  "jg.arteInternet": ["Search images online", "If the game doesn't include them, REX searches Steam and VNDB. Only the game's name is sent."],
  'masc.activa': ['Show mascot'], 'masc.personaje': ['Character', '', ['Mochi (cat)', 'Rexi', 'Nubi', 'Chad', 'Panic', 'Melon', 'Doggo', 'Poppo', 'Nanners', 'Capy', 'Moai', 'Quack', 'Sharky', 'Bones', 'Mr. Up', 'Little Rex']], 'masc.estilo': ['Mascot style', '2D or pixel art. It also changes its little house. Classic is the original pixel drawing of the first 6.', ['2D', 'Pixel art', 'Classic pixel']], 'ini.tutorial': ['REX tutorial', 'One minute to see the best of REX.', null, 'Watch the tutorial'], 'ini.preguntas': ['Setup questions', 'Mascot, 2D or pixel art, design, game language and sounds, all at once.', null, 'Answer the questions'], 'masc.tamano': ['Size'], 'masc.consejos': ['Tips every'], 'masc.fisica': ['Physics when dragging'],
  'at.paleta': ['Search commands'], 'at.modMenu': ["Open in-game mod menu", "F7 always opens it too."], 'at.fondo': ['Show only the background'], 'at.ajustes': ['Open settings'], 'at.perfil': ['Switch profile'], 'at.captura': ["Translate what's on screen"],
  'acc.daltonismo': ['Color blindness aid', '', ['Off', 'Protanopia (red)', 'Deuteranopia (green)', 'Tritanopia (blue)', 'Grayscale']],
  'acc.cursor': ['Cursor size', '', ['Normal', 'Large', 'Huge']], 'acc.foco': ['Strongly highlight the selected item', 'Useful with keyboard or gamepad.'],
  'acc.subtitulos': ['Subtitles when REX speaks'], 'acc.enlaces': ['Underline links'], 'acc.tooltips': ['Delay before showing tips'], "acc.mando": ["Use REX with a gamepad", "D-pad to move, A confirms, B goes back and LB/RB switch screens."],
  'dt.exportar': ['Export settings', 'Saves your settings to a file to move them to another PC.', null, 'Export'], 'dt.importar': ['Import settings', '', null, 'Import…'],
  'dt.restablecer': ['Reset all settings', "Doesn't delete your profile, games or translations.", null, 'Reset…'],
  'av.canal': ['Update channel', '', ['Stable', 'Beta']], 'av.registro': ['Error log', 'Helps find bugs. Stored only on your PC.', ['Off', 'Normal', 'Detailed']],
  'av.carpeta': ['REX data folder', '', null, 'Open folder'],
  'av.desarrollador': ['Developer mode', 'Shows tools and technical details.'], 'av.inicioWindows': ['Open REX when the PC starts'], 'av.preguntarCerrar': ["Ask before closing REX", "If something is running (a translation, a download, a game), it always asks."], 'av.bandeja': ['On close, keep REX next to the clock', 'Keeps running in the background.'],
  'idioma.app': ['REX language', 'Menus, alerts and app texts.'], 'idioma.preguntar': ['Ask each new profile for their language', 'When creating a profile, REX asks "What language do you speak?".'],
  'idioma.voz': ['Voice language', '', ['Same as REX', 'Español', 'English', 'Português']], 'idioma.traducirA': ['Language I translate your games to', '', ['Same as REX', 'Español', 'English', 'Português', 'Français', 'Deutsch']],
  'idioma.hora': ['Time format', '', ['3:45 PM', '15:45']], 'idioma.fecha': ['Date format'], 'idioma.temperatura': ['Temperature'], 'idioma.numeros': ['Thousands separator'],
  'ui.sombras': ['Shadows', 'Depth of cards and windows.'], 'ui.bordes': ['Panel borders'], 'ui.iconos': ['Icon style', '', ['Line', 'Filled', 'Duotone']],
  'ui.reloj': ['Clock in the top bar'], 'ui.avatar': ['Avatar shape', '', ['Circle', 'Square', 'Hexagon']], 'ui.desplazamiento': ['Smooth scrolling'],
  'ui.barraDesplazamiento': ['Scrollbars', '', ['Thin', 'Normal', 'Hidden']],
  'ac.opinar': ["Tell us how it goes", "Opens the REX website to share a bug, an idea, a tip or your opinion. Everyone can see what you post there.", null, "Tell us"],
  'ac.version': ['Version'], 'ac.actualizar': ['Check for updates on start'], 'ac.novedades': ["What's new in this version", '', null, "See what's new"]
};
})(typeof window !== 'undefined' ? window : this);
/* Módulos de Ajustes y Colores */
(function (A) {
  const x = A.en;
  Object.assign(x._cats, {"colores": "Colors", "perfil": "Profile"});
  x._frases = {"colores": "Palettes, main color and text", "apariencia": "Text, panels, icons and layout", "fondo": "What you see behind and how it moves", "animaciones": "Motion, entrances and effects", "botones": "Style, shape and glow", "inicio": "What shows up when REX opens", "juegos": "Covers, sorting and play time", "traduccion": "Language, service and notices", "cheats": "Mod menu and save copies", "mascota": "Who keeps you company, and how", "sonido": "Sounds and the REX voice", "notif": "When and where notices appear", "rendimiento": "Smoothness while you browse and play", "monitor": "Mini panel with FPS and temperatures", "perfil": "Your account, profiles and intro", "idioma": "Language, time and temperature", "atajos": "Keyboard shortcuts", "acces": "See, hear and move more easily", "datos": "Export, import and clean up", "avanzado": "Windows, tray and folders", "acerca": "Version, news and help"};
  Object.assign(x._ui, {"todos": "All modules", "nAjustes": "{n} settings", "aMano": "Custom", "g_ver": "Looks", "g_juegos": "Games", "g_comp": "Company & sound", "g_pc": "Your PC", "g_rex": "REX"});
  Object.assign(x, {"col.paleta": ["Palette", "Ready-made color sets. Change one on its own and it becomes “Custom”.", ["Automatic", "Neon violet", "Fire", "Ocean", "Forest", "Pink", "Gold", "Ice", "Grays", "Custom"]], "col.vista": ["Preview", null, null, null, "<div class=\"rxa-prev\"><div><h3>Title</h3><p>This is how the app text looks.</p></div><button class=\"boton\">Primary</button><button class=\"boton sec\">Secondary</button><button class=\"switch on\" tabindex=\"-1\" aria-hidden=\"true\"></button><div class=\"barra\"><i></i></div></div>"], "col.acento2": ["Second color", "The other end of gradients."], "col.panel": ["Panel color", "Cards, menu and windows."], "col.texto": ["Text color", "If it is hard to read on the panels, REX lightens or darkens it."], "ui.acento": ["Main color", "Buttons, menu and bars. Automatic uses the color of the style."], "jg.verTiempo": ["Show play time"], "jg.minimizar": ["Minimize REX when playing", "Leaves more memory and screen for the game."], "ini.reloj": ["Show clock on Home"], "tr.proveedor": ["Translation service", "The same one as on the Translate screen."], "tr.lote": ["Lines per batch", "More is faster, but the AI makes more mistakes."]});
  Object.assign(x, {"nav.modo": ["Christmas decoration", "Lights, snow and little hats. “In season” runs from December 1 to January 6.", ["In season", "Always", "Never"]], "nav.nieve": ["Falling things", "Snow, confetti and more on holidays, behind the menus."], "nav.colores": ["Holiday colors", "Each holiday's own, unless you picked your colors."], "nav.luces": ["Lights", "How the holiday decorations light up.", ["Gentle", "Still"]], "fie.modo": ["Holidays", "REX dresses up on worldwide holidays and on your country's. You can also keep one on.", ["By date", "None", "Christmas", "New Year", "Velitas", "Barranquilla Carnival", "20 de julio", "Amor y Amistad", "Valentine's Day", "Halloween", "4th of July", "Thanksgiving", "Carnival", "5 de julio", "Inti Raymi", "Fiestas Patrias", "25 de Mayo", "9 de Julio"]], "fie.pais": ["Holiday country", "Whose holidays REX celebrates.", ["My profile's", "Worldwide only", "Colombia", "United States", "Venezuela", "Peru", "Argentina"]]});
  if (x['idioma.app']) x['idioma.app'][1] = "Menus, notices and app text. The first time in each language REX downloads its local translator (no keys); after that it works offline.";
  const mas = (k, i, t) => { const x = A.en[k]; if (x && x[2]) x[2][i] = t; };
  mas('ini.abrirEn', 3, 'Where I left off'); mas('not.posicion', 3, 'Bottom left'); mas('ui.fuente', 4, 'Pixel (retro)');
  ['French', 'German', 'Italian', 'Russian', 'Ukrainian', 'Polish', 'Dutch', 'Turkish', 'Arabic', 'Indonesian', 'Vietnamese', 'Thai', 'Japanese', 'Korean', 'Chinese (simplified)', 'Chinese (traditional)'].forEach((t, i) => mas('tr.idioma', i + 3, t));
})(window.RexAjustesIdiomas);
