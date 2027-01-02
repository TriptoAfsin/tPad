# Security

## What tPad does

- **No network.** There is no HTTP client, telemetry, account or update check in the program. "Search Google" and "Open
  link" hand an address to your default browser, only when you choose them. Google then sees the text you searched for.
- **Only `http`, `https` and `mailto` links open.** A note can't start a program with `file:` or another scheme.
- **Runs as you.** It never needs administrator rights and installs no service. Only the installer asks for approval, to write to Program Files.
- **Keys from anywhere are off until you pick them.** Then tPad asks the system for that one combination, and sees no other keys outside its window.
- **The taskbar's list shows note names.** Windows keeps the names of your eight latest open notes for the right-click list of tPad's button. "Don't remember this note" keeps a note out of it, and `.env` notes show no values.
- **Printing** goes through the system's own print window.
- **Spelling is checked by the system** on your computer.

## Where your text is

`%LOCALAPPDATA%\tPad`, `~/Library/Application Support/tPad` on macOS or `~/.local/share/tPad` on Linux: one text file per note in `notes`. `index.json` lists the open tabs, the last ten files you opened and your settings,
`history.json` the closed notes, and each has a `.bak` copy. Closed notes stay there until you delete one or choose Clear history.

**They are not encrypted.** Any program running as you can read them, and so can a backup of your profile. So:

- Don't keep passwords or keys in notes. Use a password manager.
- For something you must paste briefly, choose **Don't remember this note**. Its text is never written to disk by tPad.
  Windows itself may still page memory to disk.
- Values from `.env` notes are hidden in history and in tab names, so they don't show on a shared screen. The file on disk
  still has them.

## Files

Saving writes a new file next to the old one and swaps them, so a crash leaves one whole file. tPad warns before
overwriting a file that another program changed. Files that aren't valid text are refused, not damaged.

Themes in the `themes` folder are data: colours, a name, a mode and a base. A file with anything else is refused, and settings says why.

## Dependencies

The Rust build uses Rune, pinned to one commit, `serde`, and `regex` for patterns in Find, which takes time in step with the length of the text whatever the pattern. Rune is pre-release and has not had a public security review
that we know of. Run `cargo audit` in `rune/` before a release.

## Reporting a problem

Please don't open a public issue for a vulnerability. Use **Security › Report a vulnerability** on the GitHub page. Say
what you did, what happened and which version. Only the newest version gets fixes.

## File types

Settings > File types writes to `HKEY_CURRENT_USER\Software` only, and only when you press the button or tick the box in the installer.
Removing it, or uninstalling, deletes tPad's own entries and no one else's. tPad never makes itself the default: Windows asks you.

## Releases

Downloads are built by `.github/workflows/release.yml` on GitHub, which also signs a record of where they came from. Check one with
`gh attestation verify <file> --repo TriptoAfsin/tPad`. The files have no Windows code signature yet, and aren't notarised by Apple.
