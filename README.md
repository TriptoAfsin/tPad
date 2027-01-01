# tPad

A very fast notepad for Windows. A new tab is a new note, everything is saved as you type, and nothing leaves your PC.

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
| ![Settings](docs/screens/settings.png) Settings, in Nord | ![Shortcuts](docs/screens/shortcuts.png) Shortcuts (F1) |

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

Measured on one PC (Ryzen 9 9900X, Windows 11). Middle of five launches, after one warm-up.

| | Window appears | Text on screen | Memory | Program |
|---|---|---|---|---|
| **tPad**, 20 notes | 59 ms | 97 ms | 68 MB | 27 MB |
| Winc, 4 files | 90 ms | 129 ms | 54 MB | 25 MB |
| Notepad++, its last session | 256 ms | 525 ms | 69 MB | 8 MB |

Each app opened what it had, so read this as a rough guide. A 9.8 MB log opened in 0.2 s, and typing cost about 4 ms a key.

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

## The Blood build

tPad is being built a second time in [Blood](https://blood-lang.org), to compare the two. It runs, and it keeps the main
promise: a new tab is a note, it saves as you type, and closing it never asks. It is 1.1 MB and uses 44 MB of memory, and
it starts about 16 ms later than the Rust build. Numbers for both are in the scorecard in [SPEC.md](SPEC.md).

It still looks like NotepadBlood, the editor it is based on. History search, the thirteen themes, accent colours, the shelf,
split, compare, spell check and the full right-click menu aren't there yet. Its notes are in `%LOCALAPPDATA%\tPad Blood`,
apart from the Rust build's.

With Blood 0.0.30 and LLVM installed:

```powershell
cd blood
blood test
blood build notepad.main --release -o build/tpad-blood.exe
```

Based on NotepadBlood by culuagrok, under the MIT licence in `blood/LICENSE`.

## Working on it

[SPEC.md](SPEC.md) features · [DESIGN.md](DESIGN.md) look and rules · [VERIFY.md](VERIFY.md) how to check a change ·
[AGENTS.md](AGENTS.md) for coding agents

Built with [Rune](https://github.com/anomalyco/rune).

## Licence

[MIT](LICENSE). The Blood build is based on NotepadBlood, also MIT, with its own notice in [blood/LICENSE](blood/LICENSE).
