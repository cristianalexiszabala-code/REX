<div align="center">

<img src=".github/assets/banner.png" alt="REX · Tus juegos, en tu idioma y a tu manera" width="100%">

<br>

<a href="https://cristianalexiszabala-code.github.io/REX/"><img src="https://img.shields.io/badge/Descargar-para%20Windows-a855f7?style=for-the-badge&logo=windows&logoColor=white" alt="Descargar para Windows"></a>
<a href="https://github.com/cristianalexiszabala-code/REX/releases"><img src="https://img.shields.io/github/v/release/cristianalexiszabala-code/REX?style=for-the-badge&color=ec4899&label=versi%C3%B3n&include_prereleases" alt="Versión"></a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-38bdf8?style=for-the-badge" alt="Windows 10 y 11">
<img src="https://img.shields.io/badge/Hecho%20en-Colombia%20%E2%9A%A1-facc15?style=for-the-badge" alt="Hecho en Colombia">

**Español** · [English](README.en.md)

</div>

---

**REX** es una app para Windows que **traduce tus juegos**, **edita tus partidas guardadas** y trae **cheats y mejoras según el motor** de cada juego. Todo en una sola ventana, con fondos animados, perfiles para cada jugador y una interfaz pensada para que cualquiera la use sin saber de computadores.

<div align="center">
<img src=".github/assets/promo.gif" alt="Video de REX" width="88%">
<br><sub>🎬 <a href=".github/assets/rex_promo.mp4">Ver el video completo con sonido</a></sub>
</div>

## ✨ Qué hace REX

| | |
|---|---|
| 🌐 **Traduce tus juegos** | Pasa los textos de tus juegos al español (o a tu idioma) con IA local en tu PC o con proveedores en línea. Guarda una memoria de traducción y **siempre hace copia de seguridad**. |
| 💾 **Edita partidas** | Cambia dinero, objetos, experiencia y más en tus guardados. Antes de tocar nada crea un `.bak`, así que puedes volver atrás cuando quieras. |
| ⚡ **Cheats por motor** | REX detecta el motor del juego (RPG Maker, Unity, Ren'Py, Godot, Unreal, GameMaker, Wolf RPG, KiriKiri…) y carga el paquete de trucos de ese motor. |
| 📚 **Tu biblioteca** | Todos tus juegos en un lugar, traducidos o no, con portadas, "Seguir jugando" y el progreso de cada traducción. |
| 🎨 **A tu gusto** | Fondos animados, tres estilos (Neón, Pop y Suave), mascotas pixel que caminan por la ventana y más de 140 ajustes. |
| 👥 **Un perfil por persona** | Cada jugador tiene su nombre, su fondo, su voz de bienvenida, sus estadísticas y sus logros. |
| 🌍 **En tu idioma** | La app viene en español e inglés, y el instalador te deja elegir el idioma desde el primer paso. |

## 📸 Así se ve

<div align="center">
<img src=".github/assets/inicio.png" alt="Pantalla de inicio de REX" width="90%">
<br><sub>Inicio: tu último juego, el progreso de la traducción y tus recientes.</sub>
<br><br>
<img src=".github/assets/bienvenida.gif" alt="Bienvenida animada" width="44%">
&nbsp;
<img src=".github/assets/ajustes.png" alt="Ajustes de REX" width="44%">
<br><sub>La bienvenida con tu nombre y la pantalla de ajustes.</sub>
</div>

### 🌌 Fondos animados

<div align="center">
<img src=".github/assets/fondos.png" alt="Fondos animados de REX" width="90%">
<br><sub>Ojo, Agujero negro, Neón, Pop, Suave, Galaxia, Quasar, Aurora, Retro y más. Se ajustan solos a la potencia de tu PC.</sub>
</div>

## 📥 Descargar

Entra a la **[página de descarga](https://cristianalexiszabala-code.github.io/REX/)** (detecta tu sistema) o a **[Releases](https://github.com/cristianalexiszabala-code/REX/releases/latest)**:

| Sistema | Archivo | Cómo se usa |
|---|---|---|
| 🪟 **Windows 10 / 11** (64 bits) | `REX_vX.Y.Z.exe` | Ábrelo y listo. |
| 🐧 **Linux** (64 bits) | `.AppImage` o `.deb` | AppImage: dale permiso de ejecución y ábrelo. `.deb`: Ubuntu, Mint, Debian. |
| 🤖 **Android 8+** y Android TV | `REX-android.apk` | Instálalo y permite "orígenes desconocidos". Gasta poca RAM. |

Al abrirlo por primera vez, REX te pregunta tu nombre y te da la bienvenida.

### ¿Qué necesito?

- Unos 200 MB libres e internet la primera vez.
- **No necesitas Rust, Python ni nada más**: eso solo lo usa quien construye REX.

### 🧩 Programas que usa REX

Todos son gratis. REX te avisa y los instala solo cuando eliges la función que los necesita.

| Programa | Dónde | Para qué | ¿Obligatorio? |
|---|---|---|---|
| [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) | Windows | Muestra la interfaz de REX. Ya viene en Windows 11 y casi todos los Windows 10. | Sí (el instalador lo pone) |
| [Ollama](https://ollama.com) | PC | Traducir con IA en tu propio PC, sin internet. | No: también puedes traducir con servicios en línea |
| [Sunshine](https://app.lizardbyte.dev/Sunshine/) (LizardByte, GPL-3.0) | PC | Transmitir el juego de tu PC al celular. | Solo para jugar en el celular |
| [Moonlight](https://moonlight-stream.org) (GPL-3.0) | Android / Android TV | Recibir el juego en el celular o la tele. REX lo conecta con Sunshine. | Solo para jugar en el celular |

Sunshine y Moonlight son proyectos libres de otras personas: REX solo los descarga de sus páginas oficiales y los configura por ti.

## ❓ Preguntas frecuentes

<details>
<summary><b>Windows dice "Windows protegió tu PC". ¿Es peligroso?</b></summary>

Es normal en programas nuevos que aún no tienen firma digital. Pulsa **Más información** y luego **Ejecutar de todas formas**. Algunos antivirus también avisan con programas que editan partidas o memoria de juegos (pasa con herramientas parecidas); REX no envía tus archivos a ningún lado.
</details>

<details>
<summary><b>¿REX toca mis juegos?</b></summary>

Solo cuando tú se lo pides, y siempre hace una copia `.bak` antes de cambiar cualquier archivo. Puedes deshacerlo cuando quieras.
</details>

<details>
<summary><b>¿Sirve para juegos en línea?</b></summary>

No. Los cheats y editores de REX son para juegos de **un jugador y sin conexión**. No lo uses en juegos en línea: va contra sus reglas y te pueden banear.
</details>

<details>
<summary><b>¿Puedo cambiar el idioma después?</b></summary>

Sí, en **Ajustes → Idioma y región**.
</details>

<details>
<summary><b>¿Cómo lo actualizo o lo desinstalo?</b></summary>

REX te avisa cuando hay versión nueva. Para quitarlo, ve a **Configuración de Windows → Aplicaciones** o usa "Desinstalar REX" en el menú Inicio. Tus juegos no se tocan.
</details>

## 🗺️ Lo que viene

- [x] Nueva interfaz animada (Tauri: Rust + web)
- [x] Perfiles, bienvenida con voz, fondos y mascotas
- [x] Instalador en 5 idiomas
- [ ] Traductor local sin internet más rápido
- [ ] Mod menu en vivo con la tecla <kbd>Insert</kbd>
- [ ] Modo acelerador por juego y monitor de CPU, GPU y temperaturas
- [ ] App para el teléfono

## 💬 Ideas y errores

¿Encontraste un error o tienes una idea? Abre un [issue](https://github.com/cristianalexiszabala-code/REX/issues). Si es un error, cuenta qué juego era, qué hiciste y qué pasó.

---

<div align="center">
<img src=".github/assets/icono_animado.svg" width="64" alt="">
<br>
<sub>REX · Hecho en Colombia con ⚡ · Gratis</sub>
</div>

## Código y licencia

REX lo hizo **CAZU**. Todo el código está en este repositorio (`src-tauri/` es el núcleo en Rust y `ui/` la interfaz), para que cualquiera pueda revisarlo y comprobar que no tiene virus.

Licencia: **GPL-3.0-or-later** (ver [LICENSE](LICENSE) y [NOTICE](NOTICE)).

Para compilarlo: instala Rust y Node.js, y en la carpeta del repositorio ejecuta `npm install` y luego `npx tauri build`.
