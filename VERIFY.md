# Checking a change

Rust stable, on any of the three systems. Run from `rune/`. `check.yml` runs the tests on all of them after a push.

## Every change

```powershell
cargo test
```

It covers saving, restarting, files, encodings, text tools, contrast in every theme and accent, and drives the window
with clicks and keys.

## Interface changes

```powershell
cargo build --features snap
python ../scripts/screens.py
```

Look at every picture in `docs/screens`. Check the smallest window (`small.png`), one light and one dark theme, and the
state you changed. Something cut off, overlapping or unreadable is a failure.

## By hand, in a real window

Use a scratch profile so your own notes aren't touched:

```powershell
$env:TPAD_HOME = "$env:TEMP\tpad-try"; cargo run --release
```

| Do | Expect |
|---|---|
| Type, wait a second, end the task in Task Manager, start again | The text is there |
| Open a file, edit it | A dot on the tab. Ctrl+S clears it |
| Change that file in another program, come back | New text loads, or a question if you had edits |
| Type Bangla, use Backspace and the arrows | Whole characters, never half of one |
| Shift+F10, then a letter | The menu opens at the caret and the row runs |
| Ctrl+\\, type on both sides, F8 | Both notes change separately, then the comparison shows |
| Drag the window to another screen, close, start | It comes back where it was |
| Turn on dark mode in Windows | tPad follows at once in System mode |

## Speed

Build with `--release`, and measure with 20 notes in the profile. Close other heavy programs, run it eight times, drop the
first and take the middle. Targets are in `SPEC.md`. Don't claim a speedup without both numbers from the same PC.

## Before a release

- [ ] Everything above
- [ ] `cargo audit`
- [ ] README numbers and screenshots match this build

## Releasing

1. Set `version` in `rune/Cargo.toml` and describe it in `CHANGELOG.md` under the same number.
2. Run the **Release** workflow by hand: `gh workflow run release.yml`. It tests, builds, installs, uninstalls and keeps the files as artifacts.
3. When that is green, push the tag: `git tag v0.1.0 && git push origin v0.1.0`. The workflow publishes the release.
