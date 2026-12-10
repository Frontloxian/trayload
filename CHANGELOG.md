# Changelog

Each release's notes are shown inside Trayload (after updating, and under Settings > Trayload updates > What's new) and on the GitHub release page. The newest version goes at the top, under its own `## x.y.z` heading.

## 1.5.0

### New
- **Addons:** a new Addons section in Settings. Addons are small data files that change how Trayload looks or add things to read. Nothing in an addon ever runs on your PC, and Trayload shows what is inside before anything is added.
- **Addons come from the community:** Trayload ships with no addons. Ours (themes Graphite, Forest, Ember, Violet, High contrast and Daylight, plus emulator addons) are optional downloads on the docs site, and anyone can share their own. Settings groups them into Themes, Emulators and News feeds.
- **Themes:** make your own from a list of colors. A theme is a list of hex colors; it only needs a background and a text color, and the rest is worked out. Light themes are supported, and the whole app follows the theme's colors. Only one theme is on at a time.
- **News addons:** add extra RSS or Atom feeds to the News tab. Before an addon is added, Trayload lists the websites it will read, and they are only used while the addon is on.
- **Emulator addons:** bring back PC Engine, Atari 2600, Lynx, WonderSwan, Neo Geo Pocket and Virtual Boy (more can be made as addons) by choosing your own copy of Mednafen or Stella in the Emulators tab. Trayload downloads nothing for these, and an addon can only add a console that has no built-in emulator.
- **Saves tab:** a new tab (Ctrl + 6) showing what each installed emulator keeps (saves, save states and settings), with Open folder and "Snapshot now". Snapshots are copies on this PC that you can restore later. Before a restore, Trayload makes a safety copy of the files it replaces, and a restore never deletes anything. The newest 10 snapshots and 5 safety copies are kept for each emulator.
- **Screenshots tab:** a gallery of the screenshots your installed emulators have taken (Ctrl + 7), newest first, with a larger view and "Show in folder". It only looks inside each emulator's own Screenshots folder and only reads the pictures: nothing is copied, changed or deleted.
- **Docs:** an Addon downloads page and a guide to making a theme, news or emulator addon at https://frontloxian.github.io/trayload/addons.html

## 1.4.0

### New
- **Easier Settings:** the page is split into sections (Games, Artwork and music, Updates, Backup, Advanced) in a list on the left, with a search box that finds a setting by name. Messages stay visible at the top while you scroll. Rarely used items are under Advanced. No setting changed or was removed.
- **Check your games (cartridge consoles):** a "Check my games" button in Settings > Games, and a "File check" box on each game's page, compare your NES, SNES, Game Boy, Game Boy Advance, Nintendo 64, DS and Sega cartridge games with the community No-Intro lists. A game shows as "Verified" with its official name, or "Not in the list" (a hack, translation, homebrew game or bad dump). The list for each console is downloaded from GitHub only when you run a check and is kept for 30 days. Your files are read on your PC and nothing about them is sent anywhere.
- **Game info:** for verified games the page also shows release year, developer, publisher and genre, from the same libretro-database project. Not every game has every item.
- **Find covers online:** a button on the game page shows the box art, title screen and in-game pictures from libretro-thumbnails (including other regions) so you can pick the right one.
- **Official names:** verified games can take their official name, one at a time or all at once from Settings. Only the name shown in Trayload changes, never your files. Covers that were missing are looked for again under the new name.
- **Disc checks:** the same check now works for PlayStation, PS2, PSP, GameCube, Wii, Dreamcast, Saturn, Sega CD and Xbox discs, against the community Redump lists. It reads `.iso` files and `.cue` or `.gdi` sheets with their track files. Compressed formats (`.chd`, `.rvz`, `.pbp`, `.cso`) can't be checked.
- **Regions and versions in one tile:** "Tetris (USA)" and "Tetris (Japan)" show as one tile in the Library, with the other versions listed on the game's page. It can be turned off in Settings > Games.

## 1.3.0

### New
- **Online updates for the emulator list:** if an emulator's download name changes, Trayload can pick up the fix from its GitHub page without a new app release. It is a plain download of a public file, there is an off switch in Settings > Online updates, and a downloaded list can never point an emulator at a different project or an unlisted host.
- **Compatibility notes:** short per-game tips (for example "needs the Vulkan renderer") show on the game page, from a small community-editable list with a source link for every note.
- **Desktop notifications** (off by default): a Windows notification when an emulator update is ready. Only while Trayload is open. Trayload also re-checks for updates every few hours while it stays open.
- **Docs site** at https://frontloxian.github.io/trayload/ : getting started, a BIOS and firmware checklist for every system, a FAQ and troubleshooting.

## 1.2.0

### New
- **Install all:** one button on the Emulators tab installs everything that is not installed yet. A list shows each emulator with its download size, and you can untick any. Experimental emulators start unticked. Installs run one after another ("3 of 20"), keep going if one fails, can be cancelled, and end with a summary.
- **Bring existing games into the games folder:** Settings > Games folder lists the games you added before the games folder existed, and you pick which to include. The default is copy (your originals stay). Switch to move if you want the originals removed after the copy is checked. If you permanently delete a moved game later, its files go back to where they came from, and the folders are recreated if they are gone. With Move selected, "Remove originals of copied games…" sends leftover originals of earlier copies to the Recycle Bin once their copies check out.
- **Smart collections:** Never played and Recently added join Recently played and Most played, under their own heading in the Library.
- **Music:** a shuffle button in the mini player, and a short "Now playing" note when a new track starts.
- **About and Credits** page: version, licenses, and links to every emulator project Trayload downloads from.

## 1.1.5

### New
- **Games folder:** games you drag onto Trayload are now copied into `Documents\Trayload\Games`, in one folder per console (for example `Nintendo 64`). Your originals are never changed. Change the folder, or open it, from Settings. Games with several files (.cue and .bin, and so on) and several discs are kept together. Nothing is overwritten, identical files are skipped, a progress bar shows the copy, and you can cancel it.
- **Delete permanently:** in Settings > Removed games, remove a game from Trayload for good: its cover, play time, favorite and collections go too. Files in Trayload's games folder move to the Recycle Bin. Files anywhere else are never touched.
- **Multi-disc games** show up as one entry.
- **Sega on its own emulators:** Master System, Game Gear, SG-1000, Genesis, Sega CD and 32X now use ares. Saturn uses Ymir.

### Changed
- **RetroArch is gone.** Trayload no longer installs or uses it. If an older version left a RetroArch folder behind, Trayload offers to back up its saves and BIOS files and asks before deleting it.
- PC Engine, Atari, Neo Geo Pocket, WonderSwan, Virtual Boy, Pokemon Mini, ColecoVision, Intellivision, Vectrex, MSX, 3DO and PC-FX have no emulator in Trayload for now (community addons will cover them later). Games you already added stay in your library and are marked "no emulator installed". Nothing is deleted.
- Folders you add with "Add folder" are still scanned in place, without copying.

## 1.1.0

### New
- **Built-in soundtrack:** five original tracks. Mute, pause and volume stay in the mini player.
- **Update notice:** Trayload now tells you when a new version is out, with the release notes and one-click install. You can turn the startup check off in Settings.
- **What's new:** release notes appear once after an update, and any time from Settings.
- **New logo and app icon** in the taskbar, window, installer and sidebar.
- **Installer artwork:** the Windows installer now has Trayload branding.

### Improved
- **A more detailed look:** sidebar icons, clearer page headers, softer panels and glow, smoother hover effects, better progress bars and dialogs.
- Page titles now explain what each screen is for.

### Licensing
- Trayload's code is now released under the GNU General Public License v3.0. The music and logo are under CC BY-NC 4.0.

## 1.0.0

First public release.

- One-click installs and updates for standalone emulators, only from each project's official source
- Drag-and-drop game import with automatic system detection and cover art
- Setup checklist for BIOS and firmware files you provide yourself
- Long-tail consoles through RetroArch cores
- News tab, USB backup, quick settings, shortcuts and controller navigation
- No telemetry
