# tPad: locked feature set (v1)

The fastest place to dump text and find it again. Windows 10 and 11, macOS and Linux.

tPad was built twice from this one spec, in **Rust + Rune** (`rune/`) and in **Blood** (`blood/`), and compared with the scorecard at
the end. **The Rust one is tPad** (decided 2 January 2027). Blood is parked until the language has a stable version: no new features go into it.

## Promises

1. **Instant.** You can type within 100 ms of launch.
2. **Never loses text.** Everything typed is on disk within 1 second, also after a crash. Closing a tab asks first, but only so nothing closes by accident: the note is saved either way.
3. **Quiet.** No AI, no account, no telemetry, no network access at all. "Search Google" hands the text to your browser, only when you click it.

## Features

Every item has an ID so each build can be checked against it.

### Notes (the product)
| ID | Feature |
|---|---|
| N1 | Ctrl+T or Ctrl+N opens a new tab, which is a new note. No name, no dialog |
| N2 | Notes save themselves. The title is the first non-empty line until you rename it |
| N3 | Closing a tab keeps the note in history. Ctrl+Shift+T brings the last one back |
| N10 | Closing a tab with text asks first. A note: Close, Save as, or Don't ask again. A file with unsaved changes: Save or Don't save, and its edits stay in history. A private note: Keep in history or Close. Settings > Notes picks Notes, Files or Never |
| N4 | History searches the full text of every open and closed note |
| N5 | On start, the tabs, the active tab and the caret position come back |
| N6 | "Don't remember this note": kept in memory only, never written to disk, gone when closed |
| N7 | Pin a note so it stays first and survives "Close others" |
| N8 | Closing several notes at once says how many and offers Undo, which puts them back in their places |
| N9 | One closed note can be deleted for good, from history (Shift+Delete) or the shelf. A file it came from is never touched |

### Files
| ID | Feature |
|---|---|
| F1 | Open and save ordinary files. Encoding (UTF-8, UTF-8 BOM, UTF-16) and line endings are kept as they were |
| F2 | Saving is atomic: write beside the file, then rename. A failed save leaves the old file whole |
| F3 | A file changed by another program is never overwritten silently |
| F4 | Files can be opened from the command line |
| F5 | The last ten files are in File > Open recent and in the right-click menu. The list can be cleared |
| F6 | Encoding and line endings can be changed from the status bar, and apply on the next save |
| F7 | Print, on Windows and macOS |

### Writing
| ID | Feature |
|---|---|
| W1 | Undo and redo per note, word wrap toggle, line numbers, zoom (Ctrl+wheel, Ctrl+0) |
| W2 | Find and replace with match count, match case, whole word, patterns (regular expressions, with `$1` in the replacement), and only in the selection |
| W3 | Lists continue on Enter (`-`, `1.`, `- [ ]`). Enter on an empty item ends the list |
| W4 | Ctrl+B, Ctrl+I, Ctrl+K and Ctrl+Enter (tick a checkbox) in Markdown |
| W5 | Move lines (Alt+Up/Down), duplicate line (Shift+Alt+Down), smart indent, Tab and Shift+Tab on a selection |
| W9 | Several cursors: Ctrl+click, Ctrl+J for the next match, Ctrl+Alt+Up/Down for the line above or below. Esc goes back to one |
| W10 | Ctrl+/ comments lines or takes the marks off, in every language that has comments |
| W11 | Tab goes 2, 4 or 8 wide, and types spaces or a tab |
| W6 | Live count of words, characters and the selection |
| W7 | Unicode throughout: Bangla, Arabic, Chinese, combining marks and emoji show, type (IME), search and save correctly. The caret and Backspace never split a character |
| W8 | Spell check with Windows' own dictionaries, so nothing is sent anywhere. On in plain text and Markdown, off in code. One switch turns it off |

### Compare
| ID | Feature |
|---|---|
| D1 | Compare two notes, a file with its saved copy, or a note with the clipboard. Side by side or in one column, changed words marked |
| D2 | F7 and Shift+F7 step through the changes. The comparison can be copied as a patch |

### Code and config
| ID | Feature |
|---|---|
| C1 | Highlighting: JSON, YAML, TOML, INI, .env, XML, Markdown, shell, PowerShell, SQL, JS/TS, Python, Rust, HTML, CSS |
| C2 | Language comes from the file name, or is guessed from the content when text is pasted into an empty note |
| C3 | `.env` values are masked when history shows them |

### Themes
| ID | Feature |
|---|---|
| T1 | Four light themes: Light, Paper, Latte, Solarized. Nine dark themes: Dark, Carbon, Charcoal, Grey, Notepad (Windows Notepad), tFiles, Ink, Nord, Mocha |
| T2 | You pick one light and one dark theme. Mode is System, Light or Dark, and System follows Windows live |
| T3 | A JSON file in the `themes` folder becomes a theme. It lists only the colours it changes. "New theme (JSON)" in settings makes one from the theme on screen, and saving it in tPad applies it at once, or says what is wrong |
| T4 | Body text is at least 7:1 against the background in every built-in theme, other text at least 4.5:1 |
| T6 | Accent colour: the theme's own, the one Windows uses, eight presets or any hex code. It is lightened or darkened until it reads at 4.5:1 on the theme |
| T5 | Settings picks the editor's font from the fonts installed in Windows, shown in their own typeface, and its size from 9 to 32. Zoom works on top of that size |
| T7 | Interface size makes the whole window larger or smaller, from 80% to 200% |
| T10 | Spacing is Normal or Compact. Compact makes the tabs, shelf, menu bar, status bar and margins slimmer |
| T8 | Settings pick what the status bar shows: line and column, words and characters, file size, file path (off at first), language, encoding, zoom. With nothing picked the bar goes. Its parts can be clicked: go to a line, language, encoding, line endings, zoom back to 100% |
| T9 | Menu bar with File, Edit, View and Help. macOS has it at the top of the screen with About, Settings, Hide and Quit. On Windows and Linux it is a setting, off at first |

### Right-click

One menu that changes with what you clicked. Actions that can't work are left out, not greyed out. Every row has an icon,
and the whole menu works from the keyboard: Shift+F10 or the Menu key opens it, arrows or a row's first letter pick.

| ID | Where | Items |
|---|---|---|
| R1 | Always, top row | Cut, Copy, Paste, Select all |
| R2 | On a selection | **Copy as**: code block, one line, JSON string |
| R3 | On a selection | **Change case**: UPPER, lower, Title, camelCase, snake_case, kebab-case |
| R4 | On a selection or the whole note | **Lines**: sort, reverse, remove duplicates, remove blank lines, trim ends, join |
| R5 | On a selection or the whole note | **Convert**: format JSON, minify JSON, Base64 encode/decode, URL encode/decode |
| R6 | On a selection | **Markdown**: bold, italic, code, link, quote, checklist |
| R7 | On a selection | New note from selection |
| R8 | On a web link | Open link, Copy link. Only `http`, `https` and `mailto` ever open |
| R9 | No selection | Insert date and time, Language, Comment lines, Open recent, Print, Pin, Don't remember this note |
| R11 | On a misspelled word | Up to five suggestions, Add to dictionary |
| R12 | On a selection | Search Google for the text, opened in the default browser |
| R10 | On a tab | Rename, Pin, Duplicate, Copy path, Show in Explorer, Open beside, Compare with current note, Compare with saved file, Close, Close others, Close to the right, Close to the left, Close all (pinned ones stay), New note, Reopen closed note |
| R14 | On a closed note in the shelf | Reopen, Delete for good |
| R13 | On the page | Compare with clipboard, Compare with saved file |
| R15 | Settings > Right-click menu | The menu drawn as it looks and edited in place. Drag a row to move it, into the strip at the top to make it an icon (up to 7), or out to remove it. Click one for its buttons. Alt+arrows move it and Delete removes it. Dividers can be added, and one button brings the usual menu back |

Convert never replaces text when the input is invalid. It says what is wrong and where.

## Layout

| ID | Feature |
|---|---|
| L1 | Two views of the same notes: **Tabs** in the title bar, or **Shelf**, a list down the left side. An icon button and Ctrl+Shift+E switch, and the choice is remembered |
| L2 | Every tab has the same width. When the row is full all tabs shrink together to a minimum, then the row scrolls |
| L15 | Tabs and shelf rows are dragged into another order, or moved with Ctrl+Shift+PageUp/PageDown. Pinned ones keep to their own end |
| L20 | The tab bar ends in History and three dots, which open a menu with Always on top, History, Settings, Customise the tab bar and About. Settings > Window picks which of Always on top, History and Settings get a button of their own |
| L21 | Opacity, from 50% to 100% (solid, the usual), with a slider in Settings > Window. The whole window changes as the slider moves. Windows and macOS |
| L22 | The mouse wheel moves along the tabs from anywhere in the tab bar. The middle button closes the tab or shelf note under it, asking first as the × does |
| L16 | Always on top: the three dots, a button in the tab bar if you want one, Ctrl+Shift+A, the View menu or Settings. Remembered |
| L17 | Keys that show or hide tPad from any program, while it is running. Off at first, three to pick from |
| L18 | The taskbar button's right-click list has New note and the eight latest open notes (Windows) |
| L3 | Actions are icon buttons with a tooltip that names the action and its shortcut |
| L4 | Opening a tab grows it in, closing shrinks it out and its neighbours slide over, all on one 200 ms curve, as in Chrome. After a click on a close button the tabs keep their width until the pointer leaves, so the next close button is under it. Right-click menus fade in. Menus, dialogs and the view switch have short transitions |
| L6 | A file tab with edits that Ctrl+S hasn't written shows a dot. So does a note for the moment before it is autosaved |
| L7 | The page is a rounded card on the window's frame. The frame carries the tabs, the shelf and the status bar |
| L8 | Settings is one dialog with a list of sections (Appearance, Editor, Window, Right-click menu, Notes, File types, Shortcuts, About) and a search box. Find and replace is a floating dialog that lists the matches and leaves the page lit |
| L9 | Split window: two notes side by side, both editable, with a divider that drags. Ctrl+\\ or "Open beside" on a tab. Kept over a restart |
| L10 | Every action has a key or can be reached with keys alone. F1 lists the shortcuts |
| L11 | The icon is a notepad with the "t" from tFiles. About shows it with the version and links to the source, the issue list and the licence |
| L12 | Settings > File types adds tPad to "Open with" and to Windows' default apps for 7 kinds of file, each with its own icon, for this user only. It takes only its own entries out again |
| L14 | Hover fades on tabs, the shelf, toolbar and status bar buttons, settings, history, find and the scroll bar. A setting's whole card switches it |
| L13 | The page scrolls in step with the screen. Keep the wheel turning and each notch goes further, up to four times (a switch in Settings). The middle button scrolls: click and move, or hold and drag |
| L5 | Motion never delays typing, lasts 200 ms at most, and is off when Windows has animations turned off |
| L19 | The window opens where it was left: the same screen, place, size and maximised state, also after a crash. If that screen is gone, it opens on the nearest one |

History opens from the clock icon, and a status bar sits below. Reference: `docs/design/mockups.html` (Tabs and Shelf).

## Later, not v1

Tray icon, Markdown preview, auto-update.

## Never

Plugins, LSP, terminal, git, file tree, sync, AI.

## Scorecard

Both builds are release builds on the same PC, run in turn.

Made before the move to Rust alone. Measured 2 January 2027, the apps in turn after one warm-up, four to nine launches each, middle value. Each app opened what it had: 20 notes for tPad, 70 tabs for Windows Notepad, four files for Winc, its last session for Notepad++.

| Measure | Target | Rust | Blood | Windows Notepad | Winc | Notepad++ |
|---|---|---|---|---|---|---|
| Launch to text on screen | 100 ms | **96 ms** | 106 ms | 234 ms | 121 ms | 532 ms |
| Working set | 60 MB | 68 MB | **43 MB** | 145 MB | 54 MB | 67 MB |
| Program size | 10 MB | 28 MB | **1.4 MB** | 18 MB | 25 MB | 8 MB |
| Processor time while idle, over 2 to 3 s | 0 | **0 ms** | **0 ms** | **0 ms** | **0 ms** | 16 ms |
| Scrolling, steps a second at 160 Hz | every refresh | **157** | **155** | not measured | **155** | 19 |
| Longest gap while scrolling | 25 ms | 13 ms | 13 ms | not measured | 13 ms | 63 ms |
| Open a 9.8 MB note | 500 ms | 210 ms | **105 ms** | not measured | not measured | not measured |
| Processor time for a typed key | 5 ms | 4.4 ms | **2.1 ms** | not measured | not measured | not measured |
| Exact text on disk when killed 1 s after typing | always | 16 of 16 | 16 of 16 | not measured | not measured | not measured |
| Features | all IDs above | built, some still to be tried by hand | no spell check, split, compare, own theme files or file types | not scored | not scored | not scored |

Windows Notepad was only opened and closed: it held real tabs, so nothing was typed or opened in it.
