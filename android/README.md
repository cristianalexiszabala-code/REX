# REX para Android (teléfono y tele) · Partes 1, 2 y 3

*16 de diciembre de 2026 · Firmado: CAZU*

## Cómo funciona

- **El PC hace el trabajo pesado** (trucos, partidas, traducciones, abrir juegos). El teléfono es un **control remoto ligero**: casi no gasta batería ni RAM.
- **El teléfono habla con REX por el Wi-Fi de tu casa.** Nada sale a internet.
- **Para ver el juego en el teléfono o la tele** se usan **Sunshine** (en el PC) y **Moonlight** (en el teléfono/tele). Son gratis, de código abierto y con muy poco retraso. Hacer un sistema propio de transmisión tomaría meses y quedaría peor.
- **Truco ideal:** el juego en la tele con Moonlight y el teléfono en la pestaña **Trucos**. En el teléfono solo, se divide la pantalla (Moonlight arriba, REX abajo).

| Pestaña | Qué hace |
|---|---|
| Jugar | Juego abierto, "Seguir jugando", botón para ver el juego aquí, CPU/RAM/GPU/temperatura del PC en vivo |
| Trucos | Buscar y cambiar valores del juego abierto (oro, vida…), congelarlos y tus trucos guardados |
| Juegos | Tu biblioteca con portadas; abrir un juego en el PC, favoritos |
| Partidas | Editar guardados (oro, nivel, vida, magia, objetos, relaciones). Siempre con copia y botón Deshacer |
| Traducir | Ver cómo va una traducción del PC, pausar o cancelar |

## Seguridad (REX avisa, tú decides)

- El puente viene **apagado**. Se enciende en REX del PC › Ajustes › Teléfono.
- Solo acepta equipos de la **red de casa**.
- Cada teléfono se empareja **una vez** con un **PIN de 6 cifras** que ves en el PC (o el QR). 5 fallos = 1 minuto bloqueado. El PIN cambia después de usarlo.
- Cada teléfono tiene su propia llave; el PC solo guarda su huella, y desde Ajustes puedes **Olvidar** un teléfono.
- El teléfono solo puede pedir una lista fija de cosas (no puede, por ejemplo, tocar ajustes ni claves de traductores).

## Rendimiento

- App del teléfono: **~35 KB** sin librerías. Abre al instante.
- Sin "preguntar cada segundo": el PC **avisa** cuando algo cambia (menos batería).
- Al salir de la app se corta la conexión en vivo; el PC deja de medir el monitor si nadie lo mira.
- La lista de juegos va sin portadas; cada portada se pide aparte y se guarda en caché.
- Animaciones solo con la GPU (transform/opacity); respeta "reducir movimiento".
- En la tele: menú a la izquierda, se maneja con las flechas del control.

## Carpetas

| Carpeta | Qué es |
|---|---|
| `movil/` | La app del teléfono (HTML/CSS/JS). La misma sirve para el navegador y para el APK |
| `pc/puente.rs` | El puente en el PC (Rust): PIN, red de casa, avisos en vivo |
| `pc/puente_rex.rs` | Une el puente con los comandos de REX + botones de Ajustes |
| `pc/rex-telefono.js` | Panel de Ajustes › Teléfono (QR, PIN, teléfonos emparejados) |
| `pc/INTEGRAR.md` | Pasos para meterlo en REX (para el hilo de la app) |
| `rex-movil/` | El proyecto Tauri que genera el **APK** |
| `simulador/` | Un "PC de mentira" para probar la app en el teléfono **sin tocar REX** |
| `capturas/` | Cómo se ve |

## Cómo probarlo (sin tocar REX)

**Prueba 1: el simulador (5 minutos).** Necesitas Rust (ya lo tienes por REX).

1. Copia la carpeta `android` a tu PC.
2. Abre una terminal en `android\simulador` y escribe: `cargo run --release`
3. La terminal muestra un **QR** y un **PIN**. Si Windows pregunta por el firewall, marca **Redes privadas** y acepta.
4. Escanea el QR con la cámara del teléfono (mismo Wi-Fi). Se abre REX y se conecta solo.
5. Prueba: Trucos › Usar › escribe 1200 › Buscar › Bajó. Juegos › toca un juego › Editar partidas › cambia el oro › Guardar. Traducir › la barra se mueve sola.
6. Para tenerlo como app: en Chrome del teléfono, menú ⋮ › **Añadir a pantalla de inicio**.

**Prueba 2: el APK (cuando quieras).** Necesita Android Studio (SDK + NDK). Te guío paso a paso cuando llegue el momento: `npm install`, `npm run iniciar`, `npm run apk`.

## Parte 2: jugar, traducir y parchar juegos RPG en el teléfono (sin PC)

Pestaña **Teléfono** de la app Android:

1. **＋ Agregar juego (.zip)**: comprime la carpeta del juego en el PC (clic derecho › Comprimir) y pásala al teléfono. REX la descomprime archivo por archivo y **se salta lo de Windows** (Game.exe, .dll, .pak, locales…), que en Android no sirve y pesa unos 100 MB por juego.
2. **▶ Jugar**: el juego abre a pantalla completa. Botones flotantes: ⚡ menú de trucos de REX (el mismo de la tecla Insert del PC), ↩ atrás/menú del juego y ✕ salir. El botón atrás de Android cancela en el juego; dos veces seguidas sale.
3. **Partidas**: se guardan en la carpeta `save/` del juego con el **mismo nombre y formato que en el PC** (`file1.rpgsave` / `file1.rmmzsave`), con copia `.bak` de la anterior. Se pueden pasar del PC al teléfono y al revés.
4. **🌐 Traducir**: el mismo traductor de REX del PC (protege los códigos `\C[2]`, `\N[1]`…, memoria de traducción, reintentos). Proveedores: Gemini, Groq, OpenRouter, Mistral, Cerebras, DeepL, Azure y **la IA de tu PC (Ollama)** por el Wi-Fi de casa, sin abrir Ollama a la red. Las claves solo viven mientras la app está abierta.
5. **✓ Poner en el juego / ↶ Volver al original**: guarda una copia del original la primera vez y siempre traduce desde el original.

| Motor | En el teléfono |
|---|---|
| RPG Maker MV / MZ | ✅ Jugar, guardar, traducir y trucos |
| TyranoBuilder y juegos HTML | ✅ Jugar (traducción: después) |
| RPG Maker 2000/2003 | Con la app gratis EasyRPG Player (REX lo dice al importar) |
| RPG Maker XP/VX/VX Ace, Ren'Py | Llegarán como módulos aparte (ver investigacion/) |
| Wolf RPG, Unity | Solo jugando desde el PC con Moonlight |

**RAM baja:** un solo juego abierto a la vez; al salir se descarga del todo; el fondo animado y la conexión con el PC se apagan mientras juegas; el traductor sin internet (que pesa) no va en el teléfono; el APK se compila optimizado por tamaño.

**Probar un juego tuyo en el PC sin APK (guardados y mayúsculas):**
`cd android\rex-movil\src-tauri` → `cargo run --example visor -- "C:\ruta\del\juego\www" rpgmaker-mv` (en MZ, la carpeta del juego y `rpgmaker-mz`) → abre `http://127.0.0.1:47900/prueba/index.html` en Chrome. Usa **una copia** del juego: las partidas se escriben en su carpeta `save/`.

**Probado aquí:** 19 pruebas automáticas (importar un .zip de PC con archivos de Windows, nombres con mayúsculas, rutas peligrosas en el zip, traducir/aplicar/deshacer, proveedores) y los guardados con el código real de `StorageManager` de RPG Maker MV.

## Parte 3: jugar CUALQUIER juego del PC en el teléfono o la tele

- **El PC muestra un QR** (Ajustes › Teléfono). El teléfono lo lee con la cámara (app) o con la cámara normal (navegador) y queda conectado.
- **Imagen y sonido en vivo con Sunshine + Moonlight**: los mismos que usa mucha gente para jugar en la tele; usan la GPU para comprimir y dan muy poco retraso por Wi-Fi. **Bluetooth no sirve para video** (es unas 50 veces más lento).
- REX lo deja listo con botones: **Preparar el PC** (instala Sunshine), **Conectar REX con Sunshine** (cuenta guardada en el Administrador de credenciales de Windows, nunca en archivos) y **Poner mis juegos en Moonlight** (con portada).
- En el teléfono: **Jugar › Ver el juego aquí** › escribe el PIN de 4 números que muestra Moonlight y listo. La próxima vez solo «Abrir Moonlight».
- Consejo para la mejor conexión: PC por cable al router y teléfono en el Wi-Fi de **5 GHz**.
- Desde fuera de casa (por internet) es posible después con una red privada como Tailscale; por ahora REX solo usa la red de casa por seguridad.

## Armar el APK (sin Android Studio)

El APK se arma **en GitHub** al subir la versión, igual que el .exe: no hay que instalar nada pesado en tu PC.

1. **Una sola vez**, en tu PC: clic derecho en `rex-movil\crear_llave_apk.ps1` › *Ejecutar con PowerShell*. Crea la llave de firma con el propio Windows, sin Java. Luego copia sola dos cosas para pegarlas en GitHub › Settings › Secrets and variables › Actions. La contraseña no se muestra ni se guarda en texto. Hay una copia cifrada en `Documentos\REX_llave_android`: **guárdala en una USB**, porque sin esa llave el REX del teléfono no se puede actualizar.
2. Al subir la etiqueta `v0.33.0`, GitHub arma `REX-android.apk` y lo pone en la misma Release que Windows y Linux (`github/workflows/android.yml`).
3. Instalar en el teléfono: descargar `REX-android.apk` › abrir › permitir "instalar apps de esta fuente".

Detalles para quien sube todo: `SUBIR.md`.

## Lo que sigue

- Traducir TyranoBuilder en el teléfono; RPG Maker XP/VX Ace y Ren'Py como módulos aparte.
- Que el hilo de la app meta el puente en REX del PC (pasos en `pc/INTEGRAR.md`).
