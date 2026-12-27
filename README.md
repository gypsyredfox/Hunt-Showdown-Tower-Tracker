# Hunt Showdown: Tower Tracker

**English** · [Português: Hunt Showdown: Torres](README.pt-BR.md)

A map companion for **Hunt: Showdown 1896**. It shows every Hunting Tower on the four maps, plus the Christmas event gifts. You click the ones you have already been to, and you always know what is left.

**[⬇ Windows (.exe)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.exe)** · Windows 10 and 11 · one file, nothing to install

**[⬇ Android (.apk)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.apk)** · Android 5 or newer · [how to install](#14-android-app)

![Tower Tracker on the DeSalle map, with towers and gifts](docs/prints/en/01-map.jpg)

## Contents

1. [Download and first run](#1-download-and-first-run)
2. [The screen, part by part](#2-the-screen-part-by-part)
3. [Marking towers and gifts](#3-marking-towers-and-gifts)
4. [Filters](#4-filters)
5. [Item counter](#5-item-counter)
6. [Zooming and moving the map](#6-zooming-and-moving-the-map)
7. [Starting a new match](#7-starting-a-new-match)
8. [Languages](#8-languages)
9. [Monitors and window size](#9-monitors-and-window-size)
10. [Updates](#10-updates)
11. [Where your data is stored](#11-where-your-data-is-stored)
12. [Keyboard and mouse](#12-keyboard-and-mouse)
13. [Questions and problems](#13-questions-and-problems)
14. [Android app](#14-android-app)
15. [For developers](#15-for-developers)

## 1. Download and first run

1. Open the [latest version page](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest).
2. Under **Assets**, click **`Hunt-Showdown-Towers.exe`**. You don't need the other files: the program itself uses them to check updates.
3. Move the file to a folder of your choice, such as Documents or the Desktop. Avoid `Program Files`: the program has to be able to replace its own file when it updates.
4. Double-click it. It opens straight on the map.

Windows may show **"Windows protected your PC"** the first time, because the file has no paid digital signature. If you downloaded it from this page, click **More info**, then **Run anyway**.

You can check that the download is intact: the `.sha256` file on the same page holds the expected code. In PowerShell, in the folder with the file, run this and compare:

```powershell
Get-FileHash .\Hunt-Showdown-Towers.exe
```

To remove the program, delete the file and the data folder described in [section 11](#11-where-your-data-is-stored).

## 2. The screen, part by part

| Part | What it does |
|---|---|
| **Map tabs** (top) | Switch between Lawson Delta, Stillwater Bayou, DeSalle and Mammon's Gulch. The small number below each name is how many markers you have done out of the total on that map. |
| **Language** (top right) | Opens the list of languages. |
| **Filters** (left) | Choose what appears on the map: towers, gifts or both. |
| **Map** (center) | The map with its compounds named and a marker on each tower and gift. |
| **Counter** (right) | A counter for items you collected, one for each map. |
| **This map** (right) | Your progress on the open map, and the reset button. |
| **Legend** (right) | A reminder of what each marker means. |

What is on each map:

| Map | Towers | Gifts |
|---|---|---|
| Lawson Delta | 21 | 5 |
| Stillwater Bayou | 17 | 5 |
| DeSalle | 18 | 5 |
| Mammon's Gulch | 5 | 5 |

## 3. Marking towers and gifts

- **Red circle:** a tower you have not been to.
- **Ice-blue square with a present:** a gift you have not picked up.
- **Green with a check mark:** done. Towers stay round and gifts stay square, so you can still tell them apart.

Click a marker when you pass by it in the game. Clicked by mistake? Click it again and it goes back. Hover over a marker to see a real in-game photo of the spot, its number and whether it is done.

![In-game photo of a gift spot](docs/prints/en/07-photo.jpg)

Three towers don't have a photo yet: Lawson Delta 5 and DeSalle 12 and 18. If you have one, [send it in an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues).

When everything on screen is done, a **Map cleared** stamp appears in the corner.

Everything is saved as you go. You can close the program at any time and continue later.

## 4. Filters

**Main** shows the towers. **Event** shows the Christmas gifts. Turn on one, the other or both.

The numbers under the map tabs follow the filters: with only **Event** on, they count only gifts. Turning a filter off hides its markers without erasing anything.

![Only the event filter turned on](docs/prints/en/03-filter.jpg)

## 5. Item counter

Press **SPACE** to add one to the counter. It is handy for counting what you found in the towers during a match. Each map has its own counter, and it goes back to zero with **Reset map**.

The key works while the tracker window is selected. The program does not listen to your keyboard while you are in the game.

In a narrow window, a **+1** button appears as well.

## 6. Zooming and moving the map

- **Zoom:** scroll the mouse wheel. The map zooms toward the cursor.
- **Move:** hold the left button and drag. Dragging never marks a tower by accident.
- **Back to the whole map:** double-click an empty spot on the map.

The maps are 2048 × 2048 pixels, and compound names are drawn as text, so they stay sharp at any zoom level.

![Zoomed in on Stillwater Bayou](docs/prints/en/04-zoom.jpg)

## 7. Starting a new match

Click **Reset map**. It clears only the open map, and only what the filters are showing:

- with both filters on, towers, gifts and the counter are cleared;
- with only **Event** on, only the gifts are cleared, and towers and counter stay as they are.

The other maps are not touched. There is no undo, so check which tab is open first.

## 8. Languages

The program opens in your Windows language when it is one of the 14 below, and in English otherwise. To change it, click **Language** in the top right corner. Your choice is remembered.

Português (Brasil) · English · Français · Deutsch · Italiano · 日本語 · 한국어 · Polski · Русский · 简体中文 · Español · 繁體中文 · Türkçe · Українська

The program name follows the language too: **Hunt Showdown: Torres** in Portuguese and **Hunt Showdown: Tower Tracker** in the others. Map and compound names stay in English.

![Language menu](docs/prints/en/02-language.jpg)

Did you find a sentence that sounds odd in your language? [Open an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) with the correction.

## 9. Monitors and window size

The window adjusts to the monitor it is on, whatever the size or resolution. On a vertical monitor, the map goes on top and the panel goes below it.

You can resize the window however you like. The program remembers the size for each monitor separately, and reopens where you left it. If that monitor is no longer connected, it opens on the main one.

<img src="docs/prints/en/05-vertical.jpg" alt="The program on a vertical monitor" width="480">

## 10. Updates

The program looks for a new version when it opens and every 30 minutes while it is open. When there is one, the **Update required** screen shows what changed, and you need to update to keep using it.

Click **Update now**. The program downloads the new version, checks that the file is intact, replaces itself and reopens. Your markers and settings are kept.

With no internet, the program works normally and tries again later.

![Update screen](docs/prints/en/06-update.jpg)

## 11. Where your data is stored

Everything stays on your computer, in this folder (paste it into the File Explorer address bar):

```
%LOCALAPPDATA%\HuntShowdownTowers
```

| File | Contents |
|---|---|
| `estado.json` | Markers, counters, filters and language |
| `janela.json` | Window position and size on each monitor |

To back up your progress or take it to another computer, close the program and copy `estado.json`.

The program has no account, ads or usage tracking. Its only internet access is to GitHub, to look for and download new versions.

## 12. Keyboard and mouse

| Action | How |
|---|---|
| Mark or unmark | Click the marker |
| Add one to the counter | SPACE |
| Zoom | Mouse wheel |
| Move the map | Hold and drag |
| Show the whole map | Double-click an empty spot |
| Move through the language list | ↑ and ↓, Enter to choose, Esc to close |

## 13. Questions and problems

**Does it touch the game? Can I be banned for it?**
It is a separate window with a map that you mark by hand. It does not read the game's memory or files, does not change anything in the game and does not show where players are. This is a fan project, so Crytek has not reviewed or approved it.

**Does it know where I am or which towers I visited?**
No. You do the marking.

**Can I see it over the game?**
It is a normal window, not an overlay. It is most comfortable on a second monitor. With a single one, switch with Alt+Tab, preferably with the game in borderless window mode.

**Can I open two windows?**
No. Opening it again brings the open window to the front.

**It doesn't open, or the window is blank.**
The program needs Microsoft Edge WebView2. It comes with Windows 11 and is present on most Windows 10 computers. If it is missing, install it from the [Microsoft page](https://developer.microsoft.com/microsoft-edge/webview2/).

**The update failed.**
Check your connection and whether the program is in a folder where you can save files. You can also download the new version from this page and replace the old file. Your progress is not in that file, so nothing is lost.

**A tower is missing or in the wrong place.**
[Open an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) with the map name and a picture of the spot. Only towers where items can be picked up are included.

## 14. Android app

![The app on a phone: map, photo of a spot and zoom bar](docs/prints/android/en.jpg)

The same maps, towers, gifts, photos and languages, with the screen arranged for phones and tablets, upright or sideways. It runs on Android 5 or newer.

**To install:**

1. On your phone, open the [latest version page](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest) and tap **`Hunt-Showdown-Towers.apk`** under **Assets**.
2. Open the downloaded file. The first time, Android asks you to allow your browser or file manager to install apps: allow it and go back.
3. Tap **Install**.

**How to use it:**

- **Tap** a tower or gift to mark it. Tap again to unmark it.
- **Press and hold** to see the photo of the spot without marking it.
- **Zoom** with the bar below the map, with two fingers or with a double tap. Drag to move around.

**Updates** work like on Windows. When there is a new version, the app shows what changed and you tap **Update now**. The first time, Android asks you to allow the app to install updates; then confirm the installation. If the app closes, open it again. Your progress is kept.

Progress is stored only on the phone and is not shared with the Windows program. The app uses the internet only to look for and download new versions.

## 15. For developers

The program is made with [Tauri 2](https://tauri.app/) (Rust) and plain HTML, CSS and JavaScript.

| Path | Contents |
|---|---|
| `src/main.rs` | Startup, saved data and Windows language |
| `src/janela.rs` | Window size and position on each monitor |
| `src/atualizacao.rs` | Search, download and installation of new versions |
| `ui/js/dados.js` | Position of every tower, gift and compound name |
| `ui/js/idiomas.js` | Text in all 14 languages |
| `ui/js/app.js` | Map, markers, zoom, filters and menus |
| `android/` | Android app: a small Java shell around the same `ui/`, plus the touch additions in `android/www` |
| `tools/release.py` | Builds and publishes a version (Windows and Android) |

To build it, you need [Rust](https://rustup.rs/) and the Microsoft C++ build tools:

```powershell
cargo build --release
```

The Android app needs a JDK 17 or newer and the Android SDK (build-tools 34, platform 34), and is built without Gradle:

```bash
bash android/build.sh
```

The signing key is not in this repository. The script creates a new one for your build, so your build cannot update the published app.

The game images (maps, logo, background and photos of the spots) belong to Crytek and are not in this repository, so a build made from it opens without them. The released file has everything.

**To add or fix a language,** edit `ui/js/idiomas.js`. Each language is one block with the same keys.

## Notice

Fan project, not affiliated with Crytek. Hunt: Showdown, its maps, names and images belong to Crytek GmbH. The code is under the [MIT license](LICENSE); third-party material is listed in [TERCEIROS.md](TERCEIROS.md).
