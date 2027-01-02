<div align="center">

<img src="assets/tpad-128.png" width="112" alt="tPad icon">

# tPad

**Room for every thought.**

A fast, light notepad for notes, code and quick thoughts, on Windows, macOS and Linux.<br>Nothing leaves your computer.

</div>

![tPad with tabs in the Light theme](docs/screens/tabs.png)

**[Download tPad](https://github.com/TriptoAfsin/tPad/releases/latest)** · [how to install](#install)

**Status:** the first version. It is made and used on Windows. On macOS and Linux it is tested by machines, and nobody has lived in
it there yet, so please [say what is off](https://github.com/TriptoAfsin/tPad/issues).

## Why

Press Ctrl+T, paste, carry on. There's no file name to think of, and closing it keeps it in history. Later, search
every note you ever dumped, open or closed.

## What it does

| | |
|---|---|
| **Notes** | Saved within a second, kept in history when closed, back where you left them after a restart. Pin, rename, drag into order, or choose "Don't remember this note" |
| **Files** | Opens and saves normal text files, keeps their encoding and line endings, warns when another program changed them. Recent files, print, and a click on the status bar to change the encoding or line endings. A dot marks unsaved edits |
| **Find** | Find and replace with a list of matches, patterns (regex), and only in the selection. Search across every note |
| **Split and compare** | Two notes side by side. Compare notes, a file with its saved copy, or a note with the clipboard |
| **Always there** | Keep the window above the others from the ⋯ menu, or give it its own button in the tab bar. Pick keys that show or hide tPad from any program |
| **Right-click** | Change case, sort and clean lines, format JSON, Base64, Markdown, copy as code, search Google. Choose what's in the menu |
| **Code and config** | Colours for JSON, YAML, TOML, INI, .env, XML, Markdown, shell, PowerShell, SQL, JS/TS, Python, Rust, HTML and CSS. Several cursors, comment lines, tabs or spaces |
| **Looks** | Thirteen themes, your own as JSON files, any accent colour, any installed font, any interface size from 80% to 200%, compact spacing, a status bar with only the parts you want, a menu bar if you like one, tabs or a side shelf |
| **Languages** | Unicode throughout, including Bangla and emoji. Spell check uses the dictionaries on your computer |

## Screens

| | |
|---|---|
| ![Shelf view](docs/screens/shelf.png) Shelf, in Charcoal | ![Right-click menu](docs/screens/menu.png) Right-click, in Carbon |
| ![Split window](docs/screens/split.png) Split window | ![Comparing two versions](docs/screens/diff.png) Compare |
| ![Find and replace](docs/screens/find.png) Find and replace, in Latte | ![History search](docs/screens/history.png) Search every note, in Mocha |
| ![Find with a pattern](docs/screens/find-pattern.png) Find with a pattern, in the selection | ![Always on top](docs/screens/on-top.png) Always on top, in tFiles |
| ![About](docs/screens/about.png) About, in tFiles | ![Numbers](docs/screens/numbers.png) Code with line numbers |
| ![Settings](docs/screens/settings.png) Settings, in tFiles | ![Shortcuts](docs/screens/shortcuts.png) Shortcuts (F1) |

## Your own theme

Settings > **New theme (JSON)** writes the theme on screen to a file and opens it in a tab. Change a colour, press Ctrl+S
and tPad wears it. If something is wrong, it says which line or colour and keeps the theme you had.

![Editing a theme file in Grey](docs/screens/grey.png)

Files live in `themes`, inside the [notes folder](#your-notes). List only what you want to change, and the rest comes from `base`:

```json
{
  "name": "Grey, but orange",
  "base": "Grey",
  "accent": "#FF8A3D"
}
```

| Key | Colours |
|---|---|
| `name`, `mode`, `base` | The name shown in settings, `"light"` or `"dark"`, and the built-in theme to start from |
| `bg` `panel` `raised` `hover` `line` | The page, the frame around it, menus and dialogs, the row under the mouse, borders |
| `text` `muted` `faint` | Text, labels, line numbers |
| `accent` `on_accent` `sel` | The accent, text on top of it, selected text |
| `key` `str` `num` `com` `head` | Code: keywords, strings, numbers, comments. Headings |

## Speed

Measured on one PC (Ryzen 9 9900X, Windows 11, 160 Hz screen) on 2 January 2027. Middle of four to nine launches, taking the
apps in turn after one warm-up.

| | Window appears | Text on screen | Memory | Program | Scrolling, steps a second |
|---|---|---|---|---|---|
| **tPad**, 20 notes | 55 ms | 96 ms | 68 MB | 30 MB | 157 |
| Windows Notepad, its last 70 tabs | 198 ms | 234 ms | 145 MB | 18 MB | not measured |
| Notepad from Windows 10, empty | 34 ms | 106 ms | 19 MB | 0.3 MB | 19 |
| Winc, 4 files | 85 ms | 121 ms | 54 MB | 25 MB | 155 |
| Notepad++, its last session | 259 ms | 532 ms | 67 MB | 8 MB | 19 |
| tPad, a 9.8 MB note | 180 ms | 210 ms | 121 MB | | |

Each app opened what it had, so read this as a rough guide. Scrolling counts how often the page moved on the screen while the
wheel turned: 160 is every refresh, 19 is one jump for each notch.

### With a lot of notes open

Made-up notes: lists, JSON, logs, Bangla, long paragraphs. The large set is 34 MB. Processor time is for the whole window.

| | 30 tabs, 120 closed | 55 tabs, 400 closed |
|---|---|---|
| Text on screen | 90 ms | 88 ms |
| Memory when opened, and after visiting every tab | 66, 83 MB | 53, 94 MB |
| Switching to the next tab | 14 ms | 19 ms |
| A typed letter | 5.5 ms | 5.1 ms |
| Searching every note, six letters typed | 125 ms | 94 ms |
| The longest the window didn't answer | 1 ms | 4 ms |

## Install

| System | |
|---|---|
| Windows 10 or 11, x64 and ARM | The setup program installs to Program Files, after one approval. The portable zip needs no installing |
| macOS, Apple silicon and Intel | `brew install --cask triptoafsin/tap/tpad`, or the disk image |
| Linux, x64 and ARM | `.deb`, `.AppImage` or `.tar.gz` |

All of them are on the [releases page](https://github.com/TriptoAfsin/tPad/releases/latest). They aren't signed by a company yet, so
Windows may warn you: choose **More info**, then **Run anyway**. On a Mac, Homebrew takes care of it. With the disk image, open tPad
once and then allow it in System Settings > Privacy & Security.

## Build it

You need [Rust](https://rustup.rs). On Debian or Ubuntu also `sudo apt install libxkbcommon-dev libwayland-dev fontconfig`.

```sh
git clone https://github.com/TriptoAfsin/tPad
cd tPad/rune
cargo run --release
```

## Shortcuts to know

On a Mac, Ctrl is ⌘ and Replace is ⇧⌘H.

| | | | |
|---|---|---|---|
| Ctrl+T | New note | Ctrl+Shift+F | Search every note |
| Ctrl+Shift+T | Bring back a closed note | Ctrl+H | Find and replace |
| Ctrl+\\ | Split the window | F8 | Compare |
| Ctrl+J | Select the next match | Ctrl+/ | Comment lines |
| Ctrl+Shift+A | Always on top | Ctrl+P | All notes |
| Shift+F10 | Right-click menu | F1 | All shortcuts |

## Known issues

- A joined emoji, such as 👩‍💻, shows as two pictures when Bangla or Hindi text comes before it on the line. The text itself is fine.
- With line numbers on, one word longer than the line runs past the edge instead of wrapping.
- Some Wayland desktops on Linux don't let a program stay on top or take keys from anywhere. Printing isn't there on Linux yet.
- The program is 32 MB, which is more than a notepad should need. Most of it is the UI framework.

## Your notes

They're plain text files, and they are **not encrypted**. Don't keep passwords in them. See
[PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md).

| Windows | `%LOCALAPPDATA%\tPad` |
|---|---|
| macOS | `~/Library/Application Support/tPad` |
| Linux | `~/.local/share/tPad` |

Typing saves after a quarter-second pause, and at least every 0.7 seconds while you keep going. Each save writes a new file
and swaps it in, so a crash can't leave half a note. A note over 1 MB waits for a 0.6 second pause, and a 10 MB one is saved
about every 4 seconds while you type without stopping.

A long history costs almost nothing. Measured while typing 150 letters, before and after the closed notes got their own file
and big notes their own schedule:

| | Written to disk | Processor per key |
|---|---|---|
| 20 notes | 71 → 64 KB | 4.7 → 2.8 ms |
| 5,000 closed notes | 7.9 → 0.85 MB, most of it the one-time move | 5.2 → 4.0 ms |
| A 9.8 MB note | 100 → 20 MB | 43.5 → 11.4 ms |

## The Blood version

tPad was also built in [Blood](https://blood-lang.org), to compare the two. It is smaller (1.4 MB) and lighter on memory (43 MB), with
the same look and fewer features. The Rust one is tPad. The Blood one is parked until the language has a stable version, and then
tPad may move to it. It is on the [`blood` branch](https://github.com/TriptoAfsin/tPad/tree/blood), with how to build it.

## Working on it

[SPEC.md](SPEC.md) features · [DESIGN.md](DESIGN.md) look and rules · [VERIFY.md](VERIFY.md) how to check a change ·
[AGENTS.md](AGENTS.md) for coding agents

Built with [Rune](https://github.com/anomalyco/rune).

## Licence

[MIT](LICENSE). The Blood build is based on NotepadBlood, also MIT, with its own notice in [blood/LICENSE](blood/LICENSE).
