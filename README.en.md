<div align="center">

<img src=".github/assets/banner.png" alt="REX" width="100%">

<br>

<a href="https://cristianalexiszabala-code.github.io/REX/"><img src="https://img.shields.io/badge/Download-for%20Windows-a855f7?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows"></a>
<a href="https://github.com/cristianalexiszabala-code/REX/releases"><img src="https://img.shields.io/github/v/release/cristianalexiszabala-code/REX?style=for-the-badge&color=ec4899&include_prereleases" alt="Version"></a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-38bdf8?style=for-the-badge" alt="Windows 10 and 11">
<img src="https://img.shields.io/badge/Made%20in-Colombia%20%E2%9A%A1-facc15?style=for-the-badge" alt="Made in Colombia">

[Español](README.md) · **English**

</div>

---

**REX** is a Windows app that **translates your games**, **edits your save files** and brings **cheats and tweaks for each game engine**. All in one window, with animated backgrounds, a profile for every player and an interface anyone can use.

<div align="center">
<img src=".github/assets/promo.gif" alt="REX video" width="88%">
<br><sub>🎬 <a href=".github/assets/rex_promo.mp4">Watch the full video with sound</a></sub>
</div>

## ✨ Features

| | |
|---|---|
| 🌐 **Translates your games** | Brings game text to your language with local AI on your PC or online providers. Keeps a translation memory and **always makes a backup**. |
| 💾 **Edits saves** | Change money, items, experience and more. A `.bak` is created before anything changes. |
| ⚡ **Cheats per engine** | REX detects the engine (RPG Maker, Unity, Ren'Py, Godot, Unreal, GameMaker, Wolf RPG, KiriKiri…) and loads its cheat pack. |
| 📚 **Your library** | All your games in one place, with covers, "Continue playing" and translation progress. |
| 🎨 **Your style** | Animated backgrounds, three styles (Neon, Pop, Soft), pixel mascots and 140+ settings. |
| 👥 **A profile per person** | Name, background, welcome voice, stats and achievements for each player. |

## 📸 Screenshots

<div align="center">
<img src=".github/assets/inicio.png" alt="Home" width="90%">
<br><br>
<img src=".github/assets/bienvenida.gif" alt="Animated welcome" width="44%">
&nbsp;
<img src=".github/assets/ajustes.png" alt="Settings" width="44%">
<br><br>
<img src=".github/assets/fondos.png" alt="Animated backgrounds" width="90%">
</div>

## 📥 Download

Go to the **[download page](https://cristianalexiszabala-code.github.io/REX/)** (it detects your system) or **[Releases](https://github.com/cristianalexiszabala-code/REX/releases/latest)**:

| System | File | How |
|---|---|---|
| 🪟 **Windows 10 / 11** (64-bit) | `REX_vX.Y.Z.exe` | Open it, done. |
| 🐧 **Linux** (64-bit) | `.AppImage` or `.deb` | AppImage: make it executable and run it. `.deb`: Ubuntu, Mint, Debian. |
| 🤖 **Android 8+** and Android TV | `REX-android.apk` | Install it and allow "unknown sources". Light on RAM. |

**Requirements:** about 200 MB free and internet the first time. No Rust, Python or anything else needed.

### 🧩 Programs REX uses

All free. REX tells you and installs them only when you pick the feature that needs them.

| Program | Where | What for | Required? |
|---|---|---|---|
| [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) | Windows | Shows the REX interface. Built into Windows 11 and most Windows 10. | Yes (the installer adds it) |
| [Ollama](https://ollama.com) | PC | Translate with AI on your own PC, offline. | No: online services work too |
| [Sunshine](https://app.lizardbyte.dev/Sunshine/) (LizardByte, GPL-3.0) | PC | Stream the game from your PC to your phone. | Only to play on your phone |
| [Moonlight](https://moonlight-stream.org) (GPL-3.0) | Android / Android TV | Receive the game on your phone or TV. REX pairs it with Sunshine. | Only to play on your phone |

Sunshine and Moonlight are other people's open source projects: REX only downloads them from their official sites and sets them up for you.

> [!IMPORTANT]
> REX cheats and editors are for **single-player, offline games** only. Don't use them in online games.

## 🗺️ Roadmap

- [x] New animated interface (Tauri: Rust + web)
- [x] Profiles, voice welcome, backgrounds and mascots
- [x] Installer in 5 languages
- [ ] Faster offline translator
- [ ] Live mod menu with <kbd>Insert</kbd>
- [ ] Per-game booster mode and CPU/GPU/temperature monitor
- [ ] Phone app

## 💬 Feedback

Found a bug or have an idea? Open an [issue](https://github.com/cristianalexiszabala-code/REX/issues).

---

<div align="center">
<img src=".github/assets/icono_animado.svg" width="64" alt="">
<br>
<sub>REX · Made in Colombia with ⚡ · Free</sub>
</div>

## Code and license

REX was made by **CAZU**. All the source code is in this repository (`src-tauri/` is the Rust core and `ui/` the interface), so anyone can check it is safe.

License: **GPL-3.0-or-later** (see [LICENSE](LICENSE) and [NOTICE](NOTICE)).

To build it: install Rust and Node.js, then run `npm install` and `npx tauri build` in the repository folder.
