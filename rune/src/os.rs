//! What differs between Windows, macOS and Linux. The rest of tPad asks here instead of checking the system itself.
use std::path::PathBuf;

pub const MAC: bool = cfg!(target_os = "macos");
pub const WINDOWS: bool = cfg!(windows);
pub const NAME: &str = if WINDOWS { "Windows" } else if MAC { "macOS" } else { "Linux" };
/// The app's name to the system: the bundle on macOS, the desktop entry on Linux. `rune.toml` has the same one.
pub const ID: &str = "io.github.triptoafsin.tpad";
/// The window's own text.
pub const SANS: &str = if WINDOWS { "Segoe UI Variable Text, Segoe UI" } else if MAC { "system-ui, Helvetica Neue" } else { "system-ui, Cantarell, Ubuntu, Noto Sans, DejaVu Sans, sans-serif" };
/// What notes are written in until the user picks something else, and what stands in for a font that isn't here.
pub const FONT: &str = if WINDOWS { "Cascadia Mono" } else if MAC { "Menlo" } else { "DejaVu Sans Mono" };
pub const MONO: &str = if WINDOWS { "Cascadia Mono, Consolas" } else if MAC { "Menlo, Monaco, ui-monospace" } else { "DejaVu Sans Mono, Noto Sans Mono, Liberation Mono, ui-monospace" };
/// Where tPad can print. Linux has no print window for plain text that tPad can use yet.
/// Whether a window can be made see-through. Rune can't on Linux yet.
pub const SEE_THROUGH: bool = WINDOWS || MAC;
pub const PRINTS: bool = WINDOWS || MAC;
pub const SHOW_FILE: &str = if WINDOWS { "Show in Explorer" } else if MAC { "Show in Finder" } else { "Show in folder" };

/// Where notes and settings are kept.
pub fn data_dir() -> Option<PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    if WINDOWS {
        let local = var("LOCALAPPDATA")?;
        // Windows gives an app from the Store a private copy of that folder, which Explorer can't find. This one it can.
        return Some(match package() { Some(p) => local.join("Packages").join(p).join("LocalState").join("tPad"), None => local.join("tPad") });
    }
    let home = var("HOME")?;
    if MAC { return Some(home.join("Library/Application Support/tPad")); }
    // The rule for XDG_DATA_HOME says a relative path is to be ignored.
    Some(var("XDG_DATA_HOME").filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".local/share")).join("tPad"))
}

/// The name of the Store package this tPad runs from, if it came from there.
pub fn package() -> Option<&'static str> {
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| {
        #[cfg(windows)] {
            #[link(name = "kernel32")]
            unsafe extern "system" { fn GetCurrentPackageFamilyName(len: *mut u32, name: *mut u16) -> i32; }
            let (mut name, mut len) = ([0u16; 256], 256u32);
            // SAFETY: `len` is the room in `name`, and comes back as the length with its ending zero.
            if unsafe { GetCurrentPackageFamilyName(&mut len, name.as_mut_ptr()) } == 0 && len > 1 { return Some(String::from_utf16_lossy(&name[..len as usize - 1])); }
        }
        None
    }).as_deref()
}

/// A shortcut as this system writes it, key by key. They are all given the Windows way, like `Ctrl+Shift+T`.
pub fn caps(keys: &str) -> Vec<&str> { caps_for(keys, MAC) }
/// The same in one piece: `Ctrl+Shift+T`, or `⇧⌘T` on a Mac.
pub fn keys(keys: &str) -> String { caps(keys).join(if MAC { "" } else { "+" }) }
fn caps_for(keys: &str, mac: bool) -> Vec<&str> {
    if !mac { return keys.split('+').collect(); }
    // Command+H hides the app on a Mac, and Command+Tab switches apps.
    let keys = match keys { "Ctrl+H" => "Ctrl+Shift+H", "Ctrl+Y" => "Ctrl+Shift+Z", "Ctrl+Tab" => return vec!["\u{2303}", "Tab"], k => k };
    let mut v: Vec<&str> = keys.split('+').map(|k| match k { "Ctrl" => "\u{2318}", "Shift" => "\u{21e7}", "Alt" => "\u{2325}", "Enter" => "\u{21a9}", k => k }).collect();
    if v.starts_with(&["\u{2318}", "\u{21e7}"]) { v.swap(0, 1); }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn shortcuts_read_as_each_system_writes_them() {
        assert_eq!(caps_for("Ctrl+Shift+T", false), ["Ctrl", "Shift", "T"]);
        assert_eq!(caps_for("Ctrl+Shift+T", true).concat(), "\u{21e7}\u{2318}T");
        assert_eq!(caps_for("Ctrl+H", true).concat(), "\u{21e7}\u{2318}H");
        assert_eq!(caps_for("Ctrl+Tab", true).concat(), "\u{2303}Tab");
        assert_eq!(caps_for("Shift+F10", true).concat(), "\u{21e7}F10");
    }
    #[test] fn notes_have_a_place() { assert!(data_dir().is_some_and(|d| d.is_absolute() && d.ends_with("tPad"))); }
    /// Without it Rune builds, but Open and Save as only say they can't, and a second launch opens a second tPad on the same notes.
    #[test] fn the_build_has_dialogs_and_one_window() { assert!(include_str!("../Cargo.toml").contains("\"native-file-dialog\"")); }
    /// The downloads claim the kinds of file that tPad's own list has, and the same name.
    #[test] fn packages_match_the_app() {
        let file: &str = include_str!("../rune.toml");
        assert!(file.contains(&format!("id = \"{ID}\"")));
        for e in crate::assoc::KINDS.iter().flat_map(|k| k.ends) { assert!(file.contains(&format!("\"{e}:")), "{e} is missing from rune.toml"); }
    }
}
