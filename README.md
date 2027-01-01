# tPad

**Write it down. It's already saved.**

A fast, light notepad for notes, code and quick thoughts, on Windows. Nothing leaves your PC.

<img src="assets/tpad-128.png" width="72" alt="tPad icon">

![tPad with tabs in the Light theme](docs/screens/tabs.png)

**Status:** early. The Rust build works and has no release yet, so you build it yourself.

## Why

Press Ctrl+T, paste, carry on. There's no file name to think of and no "Save changes?" when you close it. Later, search
every note you ever dumped, open or closed.

## What it does

| | |
|---|---|
| **Notes** | Saved within a second, kept in history when closed, back where you left them after a restart. Pin, rename, or choose "Don't remember this note" |
| **Files** | Opens and saves normal text files, keeps their encoding and line endings, warns when another program changed them. A dot marks unsaved edits |
| **Find** | Find and replace with a list of matches. Search across every note |
| **Split and compare** | Two notes side by side. Compare notes, a file with its saved copy, or a note with the clipboard |
| **Right-click** | Change case, sort and clean lines, format JSON, Base64, Markdown, copy as code, search Google |
| **Code and config** | Colours for JSON, YAML, TOML, INI, .env, XML, Markdown, shell, PowerShell, SQL, JS/TS, Python, Rust, HTML and CSS |
| **Looks** | Thirteen themes, your own as JSON files, any accent colour, any installed font, tabs or a side shelf |
| **Languages** | Unicode throughout, including Bangla and emoji. Spell check uses Windows' own dictionaries |

## Screens

| | |
|---|---|
| ![Shelf view](docs/screens/shelf.png) Shelf, in Charcoal | ![Right-click menu](docs/screens/menu.png) Right-click, in Carbon |
| ![Split window](docs/screens/split.png) Split window | ![Comparing two versions](docs/screens/diff.png) Compare |
| ![Find and replace](docs/screens/find.png) Find and replace, in Latte | ![History search](docs/screens/history.png) Search every note, in Mocha |
| ![About](docs/screens/about.png) About, in tFiles | ![Numbers](docs/screens/numbers.png) Code with line numbers |
| ![Settings](docs/screens/settings.png) Settings, in tFiles | ![Shortcuts](docs/screens/shortcuts.png) Shortcuts (F1) |

## Your own theme

Settings > **New theme (JSON)** writes the theme on screen to a file and opens it in a tab. Change a colour, press Ctrl+S
and tPad wears it. If something is wrong, it says which line or colour and keeps the theme you had.

![Editing a theme file in Grey](docs/screens/grey.png)

Files live in `%LOCALAPPDATA%\tPad\themes`. List only what you want to change, and the rest comes from `base`:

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

Measured on one PC (Ryzen 9 9900X, Windows 11) on 2 January 2027. Middle of nine launches, five for Notepad++ and the big
file, taking the apps in turn after one warm-up. The two 20-note rows average four such rounds.

| | Window appears | Text on screen | Memory | Program |
|---|---|---|---|---|
| **tPad**, 20 notes | 63 ms | 98 ms | 68 MB | 27 MB |
| **tPad, Blood build**, 20 notes | 57 ms | 109 ms | 43 MB | 1.2 MB |
| Winc, 4 files | 85 ms | 120 ms | 54 MB | 25 MB |
| Notepad++, its last session | 258 ms | 528 ms | 69 MB | 8 MB |
| tPad, a 9.8 MB note | 178 ms | 221 ms | 132 MB | |
| tPad, Blood build, a 9.8 MB note | 64 ms | 105 ms | 48 MB | |

Each app opened what it had, so read this as a rough guide. Typing costs the Rust build about 3 ms a key.

## Build it

You need Windows 10 or 11 and [Rust](https://rustup.rs).

```powershell
git clone https://github.com/TriptoAfsin/tPad
cd tPad\rune
cargo build --release
.\target\release\tpad.exe
```

## Shortcuts to know

| | | | |
|---|---|---|---|
| Ctrl+T | New note | Ctrl+Shift+F | Search every note |
| Ctrl+Shift+T | Bring back a closed note | Ctrl+H | Find and replace |
| Ctrl+\\ | Split the window | F8 | Compare |
| Shift+F10 | Right-click menu | F1 | All shortcuts |

## Known issues

- A joined emoji, such as 👩‍💻, shows as two pictures when Bangla or Hindi text comes before it on the line. The text itself is fine.
- With line numbers on, one word longer than the line runs past the edge instead of wrapping.
- The program is 27 MB, which is more than a notepad should need. Most of it is the UI framework.

## Your notes

They're plain text files in `%LOCALAPPDATA%\tPad`, and they are **not encrypted**. Don't keep passwords in them. See
[SECURITY.md](SECURITY.md).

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

## The Blood build

tPad is being built a second time in [Blood](https://blood-lang.org), to compare the two. It runs, and it keeps the main
promise: a new tab is a note, it saves as you type, and closing it never asks. It is 1.2 MB and uses 43 MB of memory. Its
text appears about 11 ms later than the Rust build's, but a 9.8 MB note opens in half the time. Numbers for both are in the scorecard in [SPEC.md](SPEC.md).

It still looks like NotepadBlood, the editor it is based on. History search, the thirteen themes, accent colours, the shelf,
split, compare, spell check and the full right-click menu aren't there yet. Its notes are in `%LOCALAPPDATA%\tPad Blood`,
apart from the Rust build's.

With Blood 0.0.30 and LLVM installed:

```powershell
cd blood
blood test
python ..\scripts\blood.py   # builds build\tpad-blood.exe and adds its icon
```

Based on NotepadBlood by culuagrok, under the MIT licence in `blood/LICENSE`.

## Working on it

[SPEC.md](SPEC.md) features · [DESIGN.md](DESIGN.md) look and rules · [VERIFY.md](VERIFY.md) how to check a change ·
[AGENTS.md](AGENTS.md) for coding agents

Built with [Rune](https://github.com/anomalyco/rune).

## Licence

[MIT](LICENSE). The Blood build is based on NotepadBlood, also MIT, with its own notice in [blood/LICENSE](blood/LICENSE).
