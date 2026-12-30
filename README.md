# Hunt Showdown: Tower Tracker

**English** · [Português: Hunt Showdown: Torres](README.pt-BR.md)

A map companion for **Hunt: Showdown 1896**. It shows every Hunting Tower on the four maps, plus the Christmas event gifts. Press Tab in the game and they appear over the game's own map. You click the ones you have already been to, and you always know what is left. You can also drop your own markers for enemies, traps, ammo and more.

**[⬇ Windows (.exe)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.exe)** · Windows 10 and 11 · one file, nothing to install

**[⬇ Android (.apk)](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/latest/download/Hunt-Showdown-Towers.apk)** · Android 5 or newer · [how to install](#14-android-app)

![Tower Tracker on the DeSalle map, with towers and gifts](docs/prints/en/01-map.jpg)

## Contents

1. [Download and first run](#1-download-and-first-run)
2. [The screen, part by part](#2-the-screen-part-by-part)
3. [The map over the game](#3-the-map-over-the-game)
4. [Marking towers and gifts](#4-marking-towers-and-gifts)
5. [Filters](#5-filters)
6. [Zooming and moving the map](#6-zooming-and-moving-the-map)
7. [Starting a new match](#7-starting-a-new-match)
8. [Languages](#8-languages)
9. [Monitors and window size](#9-monitors-and-window-size)
10. [Updates](#10-updates)
11. [Where your data is stored](#11-where-your-data-is-stored)
12. [Keyboard and mouse](#12-keyboard-and-mouse)
13. [Questions and problems](#13-questions-and-problems)
14. [Android app](#14-android-app)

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
| **This map** (right) | Your progress on the open map, and the reset button. |
| **Legend** (right) | A reminder of what each marker means. |
| **Footer** (bottom) | The author, Gypsy Red Fox, and the Discord icon, to send suggestions. |

What is on each map:

| Map | Towers | Gifts |
|---|---|---|
| Lawson Delta | 21 | 5 |
| Stillwater Bayou | 17 | 5 |
| DeSalle | 18 | 5 |
| Mammon's Gulch | 5 | 5 |

## 3. The map over the game

With the tracker open, press **Tab** in the game, as you always do to open the map. The towers and gifts appear on top of the game's own map, in the right places. Press **Tab** or **Esc** to close it, and they go away with it.

![Towers and gifts over the game map](docs/prints/en/08-overlay.jpg)

- **Right map by itself:** the program recognizes which of the four maps is on screen and selects it. You can also choose another one in the panel in the bottom right corner.
- **Click to mark:** click a tower or gift when you pass by it, and click again to undo. Hover over it to see the photo of the spot. What you mark here also shows in the main window the next time you use it, and the other way around.
- **Zoom and drag:** use the game map as usual. The markers follow it and keep the same size. In a very quick zoom they disappear for an instant and come back in place.
- **Your own markers:** drop as many as you want, anywhere on the map. See [below](#your-own-markers).
- **Reset map:** the button below the map names clears the selected map, including your markers, as explained in [section 7](#7-starting-a-new-match). The key right below **Esc** does the same while the game map is open.
- **Filters and language** are the ones chosen in the main window.

It works in windowed, borderless and fullscreen modes, on ultrawide, 16:9, 16:10 and 4:3 screens. It appears on the monitor where the game is, and only with the game map open: it does not open with Alt+Tab.

Good to know:

- The map key in the game has to be **Tab**, the default.
- If you open the tracker with the game map already open, close the map and open it again.
- If the map was already zoomed in when you opened the tracker, the markers may ask you to zoom all the way out once.

### Your own markers

**The quick way:** right-click the exact spot on the map. The icons open right there; click one and it is placed where you right-clicked. Click anywhere else to close them.

The row of icons above the map names lets you note what you saw in the match:

Enemy hunter · Trap · Explosive barrel · Ammo · Special ammo · Healing · Toolbox · Crate · Trait · Money

1. Click an icon to pick it up. It turns red.
2. Click the map to place it. Click again to place as many as you want.
3. Click the icon once more to put it away, or choose another one.

![Right-click menu and markers placed on the game map](docs/prints/en/09-markers.jpg)

- **Remove one:** click the marker on the map. Hover over it to see what it is.
- **Remove all:** **Reset map** clears the markers of the open map, together with its towers and gifts.
- They follow zoom and drag, stay the same size, and are saved separately for each map.
- Only you see them. They are not pings, and your teammates get nothing.

**Everything is only drawn on the screen, in a separate window.** Nothing is placed inside the game, and nothing in it is changed. See [section 13](#13-questions-and-problems).

## 4. Marking towers and gifts

- **Red circle:** a tower you have not been to.
- **Ice-blue square with a present:** a gift you have not picked up.
- **Green with a check mark:** done. Towers stay round and gifts stay square, so you can still tell them apart.

Click a marker when you pass by it in the game. Clicked by mistake? Click it again and it goes back. Hover over a marker to see a real in-game photo of the spot, its number and whether it is done.

![In-game photo of a gift spot](docs/prints/en/07-photo.jpg)

Three towers don't have a photo yet: Lawson Delta 5 and DeSalle 12 and 18. If you have one, [send it in an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues).

When everything on screen is done, a **Map cleared** stamp appears in the corner.

Everything is saved as you go. You can close the program at any time and continue later.

## 5. Filters

**Towers** shows the Hunting Towers. **Gifts** shows the Christmas event gifts. Turn on one, the other or both.

The numbers under the map tabs follow the filters: with only **Gifts** on, they count only gifts. Turning a filter off hides its markers without erasing anything.

![Only the Gifts filter turned on](docs/prints/en/03-filter.jpg)

## 6. Zooming and moving the map

- **Zoom:** scroll the mouse wheel. The map zooms toward the cursor.
- **Move:** hold the left button and drag. Dragging never marks a tower by accident.
- **Back to the whole map:** double-click an empty spot on the map.

The maps are 2048 × 2048 pixels, and compound names are drawn as text, so they stay sharp at any zoom level.

![Zoomed in on Stillwater Bayou](docs/prints/en/04-zoom.jpg)

## 7. Starting a new match

Click **Reset map**. It clears only the open map, and only what the filters are showing:

- with both filters on, towers and gifts are cleared;
- with only **Gifts** on, only the gifts are cleared, and the towers stay as they are.

The [markers you placed](#your-own-markers) on that map are always cleared.

The other maps are not touched. There is no undo, so check which tab is open first. Over the game, the key right below **Esc** resets the map right away, without asking.

## 8. Languages

The program opens in your Windows language when it is one of the 14 below, and in English otherwise. To change it, click **Language** in the top right corner. Your choice is remembered.

Português (Brasil) · English · Français · Deutsch · Italiano · 日本語 · 한국어 · Polski · Русский · 简体中文 · Español · 繁體中文 · Türkçe · Українська

The program name follows the language too: **Hunt Showdown: Torres** in Portuguese and **Hunt Showdown: Tower Tracker** in the others. Map and compound names stay in English.

![Language menu](docs/prints/en/02-language.jpg)

Did you find a sentence that sounds odd in your language? [Open an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) with the correction.

## 9. Monitors and window size

The window adjusts to the monitor it is on, whatever the size or resolution. On a vertical monitor, the map goes on top and the panel goes below it.

You can resize the window however you like. The program remembers the size for each monitor separately, and reopens where you left it. If that monitor is no longer connected, it opens on the main one.

A few seconds after the game comes to the front, the main window pauses and shows a still picture of itself. Move the mouse over it or click it, and it is back in about a second, with everything you marked over the game. The map over the game keeps working while the window is paused.

<img src="docs/prints/en/05-vertical.jpg" alt="The program on a vertical monitor" width="480">

## 10. Updates

The program looks for a new version when it opens and every 30 minutes while it is open. When there is one, the **Update required** screen shows what changed, and you need to update to keep using it.

Click **Update now**. The program downloads the new version, checks that the file is intact, replaces itself and reopens. Your markers and settings are kept.

With no internet, the program works normally and tries again later. While an update is pending, the map over the game also waits.

![Update screen](docs/prints/en/06-update.jpg)

## 11. Where your data is stored

Everything stays on your computer, in this folder (paste it into the File Explorer address bar):

```
%LOCALAPPDATA%\HuntShowdownTowers
```

| File | Contents |
|---|---|
| `estado.json` | Progress, your own markers, filters and language |
| `janela.json` | Window position and size on each monitor |

To back up your progress or take it to another computer, close the program and copy `estado.json`.

The program has no account, ads or usage tracking. Its only internet access is to GitHub, to look for and download new versions.

## 12. Keyboard and mouse

| Action | How |
|---|---|
| Mark or unmark | Click the marker |
| Zoom | Mouse wheel |
| Move the map | Hold and drag |
| Show the whole map | Double-click an empty spot |
| Show or hide the towers over the game map | Tab, in the game |
| Place your own marker over the game map | Right-click the spot and choose an icon, or click an icon in the panel, then the map |
| Reset the map over the game | The key right below Esc, with the game map open |
| Move through the language list | ↑ and ↓, Enter to choose, Esc to close |

## 13. Questions and problems

**Does it touch the game? Can I be banned for it?**
It only draws on the screen, in its own transparent window. It puts nothing inside the game, does not open its process, does not read its memory or files, and never presses keys or moves the mouse for you. It does not show where players are. This is a fan project, so Crytek has not reviewed or approved it.

**How does it know that the map is open and where to draw?**
Windows tells it when you press Tab, which window is in front and whether the cursor is visible. To line up with the map, it compares a picture of the map area of your screen with its own image of the map. That happens only with the map open, the picture stays in memory and is never saved or sent.

**Does it know where I am or which towers I visited?**
No. It recognizes which map is open, but you do the marking.

**Can I see it over the game?**
Yes. Press Tab in the game with the tracker open: see [section 3](#3-the-map-over-the-game). The main window also works on a second monitor.

**I press Tab and nothing appears.**
Check that the tracker is open and has no pending update, and that Tab is the map key in the game. Then close the game map and open it again. If the map is zoomed in, zoom all the way out.

**Can I open two windows?**
No. Opening it again brings the open window to the front.

**I marked a tower over the game and the main window didn't change.**
The window is paused while you play. Move the mouse over it and it updates: see [section 9](#9-monitors-and-window-size).

**It doesn't open, or the window is blank.**
The program needs Microsoft Edge WebView2. It comes with Windows 11 and is present on most Windows 10 computers. If it is missing, install it from the [Microsoft page](https://developer.microsoft.com/microsoft-edge/webview2/).

**The update failed.**
Check your connection and whether the program is in a folder where you can save files. You can also download the new version from this page and replace the old file. Your progress is not in that file, so nothing is lost.

**A tower is missing or in the wrong place.**
[Open an issue](https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/issues) with the map name and a picture of the spot. Only towers where items can be picked up are included.

## 14. Android app

![The app on a phone: map, photo of a spot and zoom bar](docs/prints/android/en.jpg)

The same maps, towers, gifts, photos and languages as the main window (the map over the game and its markers are only on Windows), with the screen arranged for phones and tablets, upright or sideways. It runs on Android 5 or newer.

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

## Notice

Fan project, not affiliated with Crytek. Hunt: Showdown, its maps, names and images belong to Crytek GmbH. The code is under the [MIT license](LICENSE); third-party material is listed in [TERCEIROS.md](TERCEIROS.md).
