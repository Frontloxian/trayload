<p align="center"><img src="src/assets/trayload-logo.svg" alt="Trayload logo" width="128"></p>

# Trayload

**A free, open-source Windows launcher that installs and updates emulators from their official sources, and keeps your games in one library.** No telemetry, no accounts.

<p align="center">
  <a href="https://github.com/Frontloxian/trayload/releases/latest"><strong>Download</strong></a> ·
  <a href="https://frontloxian.github.io/trayload/">Docs</a> ·
  <a href="https://frontloxian.github.io/trayload/downloads.html">Addons</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="PRIVACY.md">Privacy</a>
</p>

<p align="center"><img src="docs/screenshots/library.png" alt="The Trayload library: a grid of games with covers" width="860"></p>

> Trayload is a launcher. It is not an emulator, and it **does not provide, host or link to game ROMs, BIOS files, firmware or encryption keys**. You need to supply those yourself, from games and consoles you own.

## Why Trayload

- **Official sources only.** Emulators come from each project's own release page, pinned in the app. No mirrors, no installers bundling extras.
- **One-click installs and updates**, with "Update ready" badges and an optional automatic mode.
- **A clean library.** Drag games onto the window: Trayload recognises the console, copies them into a folder per console, finds covers, and tracks play time.
- **A checklist for the awkward bits.** The Setup tab shows which BIOS or firmware files each console needs and whether you have them.
- **Know your games.** Check your collection against the community No-Intro and Redump lists, see release year, developer and genre, and pick covers yourself.
- **Make it yours.** Themes, extra news feeds and emulator addons are plain data files from the community. Nothing in an addon ever runs on your PC.
- **Private by design.** No telemetry and no accounts. See [PRIVACY.md](PRIVACY.md) for every website Trayload can contact and why.

<p align="center">
  <img src="docs/screenshots/game.png" alt="A game page with file check and game info" width="420">
  <img src="docs/screenshots/emulators.png" alt="The Emulators tab with install and update buttons" width="420">
</p>
<p align="center">
  <img src="docs/screenshots/setup.png" alt="The Setup tab, a BIOS and firmware checklist" width="420">
</p>

## Features
- One-click installs and updates for standalone emulators, downloaded only from each project's official pinned source
- Drag-and-drop game import with automatic system detection and cover art
- Setup checklist per system (which BIOS or firmware files you need to supply)
- A games folder with one folder per console: dragged-in games are copied there, and permanent delete cleans up after itself
- Install all, smart collections, and a built-in About and Credits page
- News tab following emulator releases and blogs
- Game checks against No-Intro and Redump, game info, a cover picker, and regions and versions grouped in one tile
- Addons: themes (including light ones), news feeds and emulator addons for older consoles
- USB backup of saves, settings and your library
- Built-in music with support for your own music packs
- Controller navigation and keyboard shortcuts
- No telemetry. See [PRIVACY.md](PRIVACY.md)

## Docs

Getting started, a BIOS checklist for every system, a FAQ and troubleshooting: **https://frontloxian.github.io/trayload/**

## Install

1. Go to **Releases** and download `Trayload_x.y.z_x64-setup.exe`.
2. Run it. Windows may show a "Windows protected your PC" (SmartScreen) warning because Trayload is not code-signed. Choose **More info**, then **Run anyway**. You can read the source and build it yourself if you prefer.
3. Trayload checks for its own updates in **Settings > Trayload updates**.

## Build from source

You need Node.js, Rust and the Tauri 2 prerequisites for Windows.

```powershell
npm install
npm run tauri dev
```

## Contributing

Bug reports and ideas are welcome on the [issues page](https://github.com/Frontloxian/trayload/issues/new/choose). Making a theme, news feed or emulator addon is the easiest way to help: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Legal

- Trayload's source code is released under the [GNU General Public License v3.0](LICENSE). If you distribute a modified version, you must share its source under the same license.
- The original music shipped with Trayload and the Trayload logo are licensed under [CC BY-NC 4.0](LICENSE-MUSIC.md): free to share and adapt with credit, but not for commercial use.
- Emulators that Trayload downloads are separate programs with their own licenses and are not part of Trayload.
- Nintendo, PlayStation, Xbox, Sega and all other console and game names are trademarks of their owners. Trayload is not affiliated with or endorsed by any of them.
- Use emulation only with games and files you legally own.
