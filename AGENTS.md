# Working on tPad

A fast, light notepad for Windows, macOS and Linux, for notes, code and quick thoughts. `SPEC.md` is the feature list, and every feature has an ID.
Read `DESIGN.md` before touching the interface, `VERIFY.md` before saying something works, and `SECURITY.md` before
adding anything that reads files, opens links or talks to another program.

## Layout

| Path | What it is |
|---|---|
| `rune/` | The Rust build, on the [Rune](https://github.com/anomalyco/rune) UI framework. **This is tPad**: all work goes here |
| `blood/` | Parked until Blood has a stable version, so don't add to it unless asked. Also on the `blood` branch. The [Blood](https://blood-lang.org) build, based on NotepadBlood (MIT, see `blood/LICENSE`). Same look, fewer features: see `README.md`. Notes are in `app/notes.blood` and `app/store.blood`, commands in `app/actions.blood`, the window in `native/chrome.h`, `menu.h`, `sheet.h` and `bar.h`. Run `python scripts/skin.py` after changing `shared/themes.json` or `rune/src/icons.rs` |
| `shared/themes.json` | The built-in themes, used by both builds |
| `installer/tpad.iss`, `rune/rune.toml` | The Windows installer, and what goes into the macOS and Linux packages |
| `packaging/`, `scripts/msix.py` | The Homebrew cask, the release page's list of downloads, and the Microsoft Store package and listing |
| `.github/workflows/` | `check.yml` tests on all three systems. `release.yml` builds, tries and publishes the downloads |
| `scripts/screens.py` | Draws every screen to `docs/screens` |

Inside `rune/src`:

| File | Holds |
|---|---|
| `app.rs` | The state and everything that changes it: notes, saving, find, compare, shortcuts (`key`) |
| `ui.rs` | The view, a function of the state. Menus and the F1 list (`KEYS`) are here |
| `settings.rs` | The settings dialog and its sections. A new setting also goes in `PAGES`, so the search box finds it |
| `builder.rs` | What the page's right-click menu can hold (`PARTS`), and the builder for it in settings. A new row goes in `PARTS` and in `MenuSet`'s usual order |
| `os.rs` | Everything that differs between Windows, macOS and Linux. Ask it instead of writing `cfg!` elsewhere |
| `desk.rs` | tPad on the desktop: always on top, keys from anywhere, the taskbar list, printing |
| `menus.rs` | The menu bar, one list for the Mac's own and the one in the window |
| `assoc.rs`, `assoc_windows.rs` | Kinds of file, and adding them to Explorer. Its `KINDS` match the icons in `build.rs` and `scripts/icon.py` by order |
| `store.rs` | Notes on disk, history search, settings |
| `files.rs` | Encodings, line endings, atomic writes |
| `textops.rs` | Pure text functions. No state, all unit tested |
| `themes.rs` | Themes and accent colours, with the contrast rules |
| `icons.rs` | Icons as 16-point paths, and which menu row gets which (`for_menu`) |
| `tests.rs` | Tests that drive the real window tree with clicks and keys |

## Rules

1. **Never lose text.** A change to saving, closing or loading needs a test that restarts the app.
2. **Nothing blocks typing.** Disk work goes through the writer thread (`Job`).
3. **No network.** Ever. Links go to the browser, and only when clicked.
4. Colours come from the theme, never as literals in `ui.rs`.
5. A new menu row needs an icon in `for_menu`. A test fails without one.
6. A new shortcut goes in `App::key` **and** in `KEYS`, and in its menu row if it has one.
7. Rune is pinned to one commit in `Cargo.toml`. It is pre-release, so move the pin on purpose and rerun everything.
8. Notes live in the folder `os::data_dir` gives. When testing, set `TPAD_HOME` to a scratch folder so real notes aren't touched.
9. Write shortcuts the Windows way (`Ctrl+T`) and show them through `os::keys`. Say `os::NAME`, not "Windows", in text people read.
10. Keep Rune's `native-file-dialog` switched on in `Cargo.toml`. Without it Open and Save as fail, and a second launch opens a second tPad on the same notes.
11. Don't add plugins, accounts, AI, sync or a file tree. See "Never" in `SPEC.md`.
