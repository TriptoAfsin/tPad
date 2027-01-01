
## Downloads

| System | File |
|---|---|
| Windows 10 (1809) or newer | `tPad_VERSION_x64_setup.exe` installs to Program Files, and Windows asks for your approval once. `tPad_VERSION_x64_portable.zip` needs no installing |
| Windows on ARM | The same two with `arm64` in the name |
| macOS, Apple silicon | `tPad_VERSION_aarch64.dmg`, or `brew install --cask triptoafsin/tap/tpad` |
| macOS, Intel | `tPad_VERSION_x86_64.dmg`, or the same brew command |
| Debian, Ubuntu | `tPad_VERSION_x86_64.deb`, or `aarch64` for ARM |
| Other Linux | `tPad_VERSION_x86_64.AppImage` or `.tar.gz`, or `aarch64` for ARM |

The files aren't signed by a company yet. On Windows choose **More info**, then **Run anyway**. On a Mac, Homebrew takes care of it; with the disk image, open tPad once, then allow it under System Settings > Privacy & Security. Check a download with `gh attestation verify <file> --repo TriptoAfsin/tPad`.
