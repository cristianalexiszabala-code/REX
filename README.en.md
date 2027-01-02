<div align="center">

<img src=".github/assets/banner.png" alt="REX" width="100%">

<br>

<a href="https://cristianalexiszabala-code.github.io/REX/"><img src="https://img.shields.io/badge/Download-free-a855f7?style=for-the-badge&logo=github&logoColor=white" alt="Download for free"></a>
<a href="https://github.com/cristianalexiszabala-code/REX/releases"><img src="https://img.shields.io/github/v/release/cristianalexiszabala-code/REX?style=for-the-badge&color=ec4899&include_prereleases" alt="Version"></a>
<img src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20Mac%20%C2%B7%20Android%20%C2%B7%20iPhone-38bdf8?style=for-the-badge" alt="Windows, Linux, Mac, Android and iPhone">
<img src="https://img.shields.io/badge/license-GPL--3.0-22c55e?style=for-the-badge" alt="GPL-3.0 license">
<img src="https://img.shields.io/badge/Made%20in-Colombia%20%E2%9A%A1-facc15?style=for-the-badge" alt="Made in Colombia">

[Español](README.md) · **English**

</div>

---

**REX** is a free, open-source app for **Windows** (also Linux, Mac, Android and iPhone) that **translates your games**, **edits your save files** and brings **cheats and tweaks for each game engine**. All in one window, with animated backgrounds, a profile for every player and an interface anyone can use.

<div align="center">
<img src=".github/assets/promo.gif" alt="REX video" width="88%">
<br><sub>🎬 <a href=".github/assets/rex_promo.mp4">Watch the full video with sound</a></sub>
</div>

## ✨ Features

| | |
|---|---|
| 🌐 **Translates your games** | Brings game text to your language with local AI on your PC or online providers. Keeps a translation memory and **always makes a backup**. |
| 💾 **Edits saves** | Change money, items, experience and more. A `.bak` is created before anything changes. |
| ⚡ **Cheats per engine** | REX detects the engine (RPG Maker, Unity, Ren'Py, Godot, Unreal, GameMaker, Wolf RPG, KiriKiri, TyranoBuilder, AliceSoft…) and loads its cheat pack. Finds values even when you don't know the number (went up / went down). |
| 📚 **Your library** | All your games in one place, with covers, "Continue playing" and translation progress. **Imports your Steam, GOG and Epic games** and recognizes each one. |
| 🎮 **Consoles** | Play console games with emulators REX installs for you (libretro cores, RPCS3 and more). |
| 📱 **On your phone and TV** | The Android app controls REX from the couch, streams your PC games to your phone (Moonlight) and translates there with the same translator as the PC. |
| 🚀 **Game mode** | Frees memory and closes what you choose while you play, with a mini monitor over the game. |
| 🎨 **Your style** | Animated backgrounds, three styles (Neon, Pop, Soft), pixel mascots and 140+ settings. |
| 👥 **A profile per person** | Name, background, welcome voice, stats and achievements for each player. |

## 🆕 What's new in v0.50

- **Simpler in-game menus:** consoles, RPG Maker, Ren'Py and the other engines now share one plain, row-based menu. No setting was removed.
- **Easier phone controls:** pick your controller by looking at a picture, and “Back” and “Exit” are always visible.
- **Ray tracing in PS1, PSP and PS2:** bounced light, sun shadows, lamps, floor reflections and relief. Off by default because it is heavy on graphics; the top levels are for strong devices. If you already had the engines, tap “Update”.
- **Ray tracing in 3D PC games:** shadows, bounced light and floor reflections in DirectX 9 and 11 games, with a button on the game's page and four levels; the last one adds sun shadows to old games that barely have any. Off by default. It only reaches what is on screen, and it is not installed in games with anti-cheat.
- **Better textures in PC games:** REX redraws images at twice the detail without touching the originals. It works in Ren'Py, RPG Maker MV/MZ, Tyrano, Godot and DirectX 9 and 11 games (many from Unity, Unreal and GameMaker). It is not installed in games with anti-cheat. Textures for the 2D engines can also go to your phone.
- **Voice subtitles and dubbing:** Alt+V listens only to the game and shows what they say in Spanish; if you want, an AI voice per character says it too. It understands Japanese and English and runs 1 or 2 seconds late. The sound never leaves your PC; the models are downloaded separately.
- **Translate text drawn inside images:** buttons, signs and menus that are pictures. The originals are backed up.
- **Translation library:** download a translation someone already made or publish yours. Publishing needs a GitHub account; downloading doesn't.
- **No more endless repetitions in the translator**, and it no longer gets stuck at a percentage because of them.
- **Minecraft:** one-click mods, resource packs and shaders from Modrinth (Java), and cheats for your own Java and Bedrock worlds, with backup and “Undo”.
- **Games in .rar, .zip and .7z on PC**, with a password or in parts. The phone also opens split .rar files.
- **PS2REX on PC at full speed:** fixed the choppy sound and slow game, and the arrow keys also move the stick.
- **Smoother phone games:** RPG Maker MV and MZ ask less of the graphics chip, and Ren'Py lowers sharpness only if the phone can't keep up.

## What's new in v0.49

- **Controls your way on PC:** choose keyboard, keyboard and mouse, or gamepad, start from a ready-made style (WASD, attack with clicks…) and change every key. It works in the emulators and in the games in your library; there, F9 pauses your keys so you can type.
- **Cover, background and logo by themselves on PC:** REX takes them from Steam, the game itself or the internet, and you can set your own. The internet search can be turned off in Settings.
- **PS2REX, REX's PS2 without a BIOS:** our own engine based on Play!. On the phone you choose between PS2REX and Play!. On PC you play PS2 inside REX if you don't have PCSX2; if you do, PCSX2 still opens and you can change it on the game's page.
- **PS1 with a fixed REX engine:** the same PCSX ReARMed as before, now built and tested by REX so it doesn't change on its own.
- **Better picture in PS1, PSP and PS2:** smooth edges and “REX upscaling”, in the picture settings. On PC, NES, SNES and other pixel consoles look cleaner; F6 brings back the original pixels.
- **Ray-traced style lights and shadows in PSP:** only with PSREX and in 3D games. Off by default because they use the graphics chip. The rays only reach what is on screen. If you already had PSREX, tap “Update PSREX”.
- **HD textures in PSP:** add a pack's .zip from the game's page, on phone and PC. REX doesn't download or recommend packs.

## What's new in v0.48

- **Better phone controller for PC games:** one pad moves you and the other handles menus and everything else. REX switches to the keyboard arrows on its own for RPG Maker and Wolf, which did not understand the controller. If your character doesn't walk, the 🚶 button tries another way and remembers it for that game.
- **Two pads in the games you open on your phone:** move, resize or remove them as you like. Touching the buttons no longer makes your character walk towards your finger.
- **Full screen, centered or stretched on PC:** choose it under “Rendimiento” on the game's page, or for every game in Settings. Ctrl+Alt+Enter turns it off and on while you play.
- **Power and cooling:** under “Mi PC”, one button sets fans, processor and graphics to maximum on supported machines, ASUS Vivobook included. Everything goes back to how it was when you ask, when you close REX or when you unplug the charger.
- **Watch your files travel:** moving games between phone and PC now shows an animation with progress and sounds on both devices. You can turn the sounds off.
- **Fixes:** “Unity a 1600×900” and “Unity a 1280×720” can be selected again, and the Windows uninstaller waits if your antivirus is checking REX.

## What's new in v0.47

- **Saves sync on their own:** when you get home to your Wi-Fi, your phone and PC share what you played, both ways. Works with RPG Maker, Ren'Py, Kirikiri, AliceSoft, Tyrano and the PS1, PSP and PS2 games you play inside REX. If a save changed on both sides, REX asks which one to keep, and it always makes a backup.
- **Smoother RPG Maker MV and MZ on your phone:** nearby things load first, faraway ones are released, and image memory adapts to your free RAM. In our test, entering a large map went from about 3.6 to 2.1 seconds.
- **Smoother Ren'Py on your phone:** images open without stopping the game. In our test, long pauses went from 15 to 1. Each Ren'Py game is prepared again the first time you open it.
- **FPS and temperature in phone games:** turn it on from the game's page and drag it wherever you like.
- **Controls for each game on PS1, PSP and PS2:** every game remembers its buttons, you can make one-tap combos and share the settings in a file.
- **REX tells you why a console game is slow** (heat, processor, graphics or other apps) and fixes it with one button.
- **REX recovers by itself on PC** if the Windows component that draws its window crashes.

## What's new in v0.46

- **Fixed in v0.46.1, no more stutter on large RPG Maker MV and MZ maps (phone):** images are prepared without stopping the game, and anything off screen is not drawn.
- **Fixed in v0.46.1, PSP on a hot phone:** REX no longer drops half the frames when Android warns about heat, and lowers quality less. The FPS counter no longer covers L1 and shows ❄️ while REX is cooling.
- **Emulators on PC, just like on your phone:** the Emulators section shows your games by console, with cover, page and synopsis, and gathers the games and emulators you already have. PS1 and PSP run inside REX; PS2, PS3, PS4 and PS5 open with their emulator (PCSX2, RPCS3, shadPS4 and Kyty). You provide the games.
- **In-game panel on PC:** live cheats, saved moments and settings on PS1, PSP, PS2 and PS3. You can also edit saved games and open games in .zip, .7z and .rar, with or without a password.
- **PSREX, REX's own PSP on your phone:** another engine for your PSP games, based on PPSSPP, with Vulkan or OpenGL. Pick it below the console bar; PPSSPP is still there, and PSREX also works on PC. On your phone it finds the best settings for each game and has a cool mode, rewind and widescreen.
- **PSP with friends and your PC:** play over Wi-Fi with another phone that has PSREX, and move your saves from phone to PC and back.
- **Heavy games on PC:** with integrated graphics, REX tests how to split power between processor and graphics, and keeps only what gives more FPS in that game. With a dedicated card, it warns you if the game uses the wrong one or fills its memory. When you close the game, it tells you what held it back.
- **REX uses almost no RAM while you play:** when a game covers the screen, REX's own memory went from 260 to 25 MB in our test.
- **More memory for the game on your phone:** if your phone is short on memory, “Modo liviano” closes the rest of REX while you play and brings it back when you leave. If a console game runs slowly, REX tries the processor's fast cores.
- **Big, sharp banner on the phone's game page:** tap it to see the whole picture. Settings lets you blur the background.
- **Synopsis in your language:** if it only exists in another one, REX translates it through the connected PC or with your translator, and says so.

## What's new in v0.45

- **PlayStation on your phone:** PS1, PSP and PS2 run inside REX, no BIOS needed. PS3 opens with ARMSX3, a free app you install separately that needs a powerful phone. The PS2 engine is new: if a game runs badly, you can open it with ARMSX2. You provide the games.
- **REX tunes itself to your phone** and you pick up where you left off when you return to a game. You can also choose the quality by hand.
- **Live cheats on PS1, PSP and PS2:** tap the ⚡ bolt inside the game to set health, money or whatever you look for. In PES on PSP and PS2 you can find a player by last name and change their skills.
- **Steadier Ren'Py games on your phone:** they use far less memory, open faster from the second time on, take less space and save on their own when you leave.
- **True full screen on your phone:** Android's bars hide while you play and don't come back by themselves; to leave, tap ⋯ or press back twice.
- **See the game being prepared:** percentage, time left and current file while unpacking, and what is happening while a Ren'Py game opens.
- **Safe saves:** REX keeps copies, and you can recover the ones the game deleted.
- **Open your games as they are:** .iso, .zip, .7z or .rar (also split into parts), no need to unpack them first. Also from your downloads, with "Open with REX".
- **Unity games on your phone:** Windows ones open with GameNative, a free app you install separately. REX leaves the game ready for it and warns you if your phone isn't powerful enough. It asks for "all files access" to do this; it's optional, and without it you add the game by hand. Unity Web games run inside REX.
- **PSP on PC** with PPSSPP, installed by REX.
- **Holidays from your country:** REX decorates itself for New Year and other world holidays, plus those of Colombia, the United States, Venezuela, Peru and Argentina. Change it or turn it off in Settings; on PC you can keep any holiday on.
- **A gift on every holiday (on PC):** a hat for your mascot, an ornament for its little house and a box.
- **Score for your phone:** REX looks at the processor, graphics and memory, gives it a score from 0 to 100 and tells you which consoles it can handle. The score is approximate. If a PS1, PSP or PS2 game runs well, REX corrects that console's rating with the real speed.
- **Sharper PSP and PS2 games:** “Que se vea más detallado” tries higher resolution, HD textures and sharpness, and keeps what your phone can handle. “Más de 60 FPS” (in-between frames) is off by default: it is experimental and does nothing yet on some phones.
- **More football cheats:** in PES you can boost several players at once and, on PSP, change the score.
- **Password-protected files:** if a .rar, .zip or .7z has a password, REX asks for it and opens it. It never stores it.
- **A nicer library on your phone:** your games with big covers and “Keep playing”, and PlayStation ones as boxes in the colour of their console. REX adds a cover and background taken from the game itself. The app always opens on the Phone tab, even when linked to the PC.
- **A page for each game on your phone:** cover, engine, size, saves and what it is about. The synopsis comes from the game itself or, if you allow it, from Steam, Wikipedia or VNDB; you can also write your own.
- **If a game closes by itself, REX tells you why** when Android reports it, and offers a safe mode. The FPS counter can be dragged anywhere.
- **Back no longer throws you out of the app:** your phone's back button goes back one step. You can also disconnect the phone from the PC with one button, and the “PC not connected” notice appears once a day.
- **Delete and tidy up games from your phone:** REX shows how much space you free, lets you rename a game or hide it without deleting it and, if you add an RPG again, gives you back its saves.
- **Achievements on your phone:** 20 medals for playing, saving and translating.

## What's new in v0.44

- **Translation in more engines:** translates Godot 3 and 4 games without changing their files, opens games stored in a single package (encrypted RPG Maker, NW.js and Enigma) and reads Wolf RPG 3.5. In RPG Maker it finds more text: names, menus, scripts and plugins.
- **Cheats in many more games:** REX opens and edits saves from RPG Maker XP, VX, VX Ace, 2000 and 2003, Ren'Py, Unreal, Godot and .NET games, always with a backup. Live search also finds bars without a number and checks that the change stuck.
- **Christmas decoration on PC and phone:** lights, snow, little hats and colors from December 1 to January 6. You can turn it off or change it in Settings.
- **Better in-game Insert menu (RPG Maker MV/MZ, Ren'Py and Tyrano):** it shows the most common values and what just changed, and you can type a number, freeze it, undo and save. In RPG Maker you can also edit level, stats and skills. In Ren'Py, changes are no longer lost on load. Press Insert and choose which one to use: "Live" or "Saved game", each with a short explanation.
- **Translate what's on screen:** REX reads the text of almost any game and puts the translation on top. **Alt+T** translates, **Alt+Y** does it by itself and **Alt+Z** picks the area. The game must be windowed or borderless.
- **Fix the translation while playing:** press **F8** and correct the line right there (RPG Maker MV/MZ, Ren'Py and TyranoScript).
- **Search by typing:** in Ctrl+K write "more money" or "it's slow" and REX takes you there.
- **Settings in modules:** everything in view, plus a new colors module.
- **3-step start** and one main button for each game.
- **Phone controller:** new D-pad, a button to close it, and you choose which buttons show and where.
- **Important fix in RPG Maker MV:** some saves edited with REX could not be loaded by the game. They load now. If you have one like that, edit it again with REX and it's repaired.
- **Fix:** some changes in Settings were not being saved.

## What's new in v0.43

- **Easier cheats:** in Unity games you search by name (money, health, level…), and you can change the saved game without closing it.
- **Cheat menu your way:** key, size, position, opacity, pause and favorites.
- **Save vault:** if you delete a game by accident, REX gives your progress back when you reinstall it.
- **GTA V money:** story mode only. New, and not yet tested with real saves.
- **New installer in 5 languages:** when uninstalling it asks first and keeps your saves.
- **On the phone:** settings for language, text size, vibration, battery and buttons, plus the pet and "Same as on the PC".
- **Fix:** the cheat menu list no longer shows up blank in some Ren'Py games.

## What's new in v0.42

- **Sharp backgrounds:** drawn at your screen's real resolution, with larger photos of the Crab Nebula and Jupiter.
- **See only the background:** press F9 and the interface hides. Come back with F9 or Esc.
- **Background on the Windows desktop:** a small separate program keeps it there even with REX closed. You choose how it looks and for how long.
- **Your saves go with you:** the welcome tour and Home explain how to move them between PC and phone.
- **Saves and cheats:** the level you set in RPG Maker stays, and REX warns you before losing changes.
- **Consoles:** the Nintendo DS can be touched with the mouse and games save by themselves.
- **Power plan:** when a game closes, the PC really goes back to yours.
- **Games from the phone:** you have 90 seconds to accept them on the PC, instead of 20.
- **Many fixes** in the Lounge, Mods, Tools, My PC, the Soft style and the phone app.

## What's new in v0.41

- **Faster translation without AI:** on Windows, up to 10 times more lines per second than v0.40.
- **With cloud AI:** REX sends several requests at once and slows down by itself if the service asks for it.
- **Translate in 4 steps:** a single button tells you what comes next.
- **Patches to share:** save your translation with your name as an `.exe` or `.rexparche`. Whoever gets it doesn't need REX.
- **More text:** RPG Maker plugins and more parts of Ren'Py.
- **Warning on close** if something is running, and each game's version on its page.
- **Update notice:** when you open REX it asks if you want to update when there is a new version, and it stays visible on Home and in the menu. The phone app tells you too.
- **Fixed:** the wheels in the boxes and the Lounge now spin, and activities are animated.
- **Tutorials** are bigger and clearer, on PC and phone.
- **Phone:** with the gamepad over Moonlight you can go back to touching the screen and choose your buttons. The screen also rotates by itself when you play.
- **Fixed:** updating an emulator keeps its saves and settings.

## What's new in v0.40

- **Mascot house:** every mascot has its own home, plus 8 new mascots, boxes you earn by using REX, missions and 36 achievements.
- **Mods for every game:** add them, sort them, switch them off and go back to the original whenever you like.
- **Rockstar:** REX recognises its Launcher and its games.
- **Lounge:** a wheel to pick what to play, a cover tournament, a diary and quick games.
- **Tools for every game:** why won't it open?, named saves, split timer, Japanese mode and moving to another drive.
- **Easier Unity cheats:** REX finds money, health and level by itself.
- **Android games on your PC** with automatic keys and mouse.
- **Phone:** Kirikiri visual novels and AliceSoft games, and more engines translated on the phone itself.

All versions on [Releases](https://github.com/cristianalexiszabala-code/REX/releases).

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
| 🪟 **Windows 10 / 11** (64-bit) | `REX_X.Y.Z_x64-setup.exe` | Open it, done. |
| 🐧 **Linux** (64-bit) | `.AppImage` or `.deb` | AppImage: make it executable and run it. `.deb`: Ubuntu, Mint, Debian. |
| 🤖 **Android 8+** and Android TV | `REX-android.apk` | Install it and allow "unknown sources". Light on RAM. |
| 🍎 **Mac** (preview) | `.dmg` | Unsigned: right-click › **Open**. Some features are Windows-only. |
| 📱 **iPhone / iPad** (preview) | `REX-iphone-sinfirma.ipa` | Unsigned: install with [Sideloadly](https://sideloadly.io) or AltStore. |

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
- [x] In-game monitor and game mode
- [x] Android, Android TV and iPhone app
- [x] Linux and Mac
- [x] Library with Steam, GOG and Epic
- [ ] Per-game booster mode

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
