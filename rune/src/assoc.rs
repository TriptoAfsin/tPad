//! The kinds of file tPad opens. On Windows it can add itself to Explorer's "Open with" (assoc_windows.rs).
//! On macOS and Linux the package says the same to the system (rune.toml), so there is nothing to set up.
/// A kind of file: its class name, what Explorer calls it, its endings, and its icon in tpad.exe.
pub struct Kind { pub class: &'static str, pub name: &'static str, pub ends: &'static [&'static str], pub icon: u32 }
pub const KINDS: [Kind; 7] = [
    Kind { class: "tPad.Text", name: "Text file", ends: &["txt", "text"], icon: 101 },
    Kind { class: "tPad.Markdown", name: "Markdown document", ends: &["md", "markdown", "mdown", "mkd"], icon: 102 },
    Kind { class: "tPad.Json", name: "JSON file", ends: &["json", "jsonc", "jsonl", "webmanifest"], icon: 103 },
    Kind { class: "tPad.Config", name: "Settings file", ends: &["yaml", "yml", "toml", "ini", "cfg", "conf", "env", "properties", "editorconfig", "gitconfig", "gitignore", "gitattributes", "npmrc"], icon: 104 },
    Kind { class: "tPad.Log", name: "Log file", ends: &["log"], icon: 105 },
    Kind { class: "tPad.Table", name: "Table of values", ends: &["csv", "tsv"], icon: 106 },
    Kind { class: "tPad.Code", name: "Source code", ends: &["js", "mjs", "cjs", "ts", "jsx", "tsx", "css", "scss", "xml", "svg", "html", "sql", "py", "rs", "go", "java", "c", "h", "cpp", "sh", "ps1"], icon: 107 },
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Off, On, /// Set up by a tPad in another folder.
    Elsewhere }
/// A kind's icon, 48 pixels wide, from the strip `scripts/icon.py` draws.
pub fn picture(i: usize) -> rune::Pixels {
    const ONE: usize = 48 * 48 * 4;
    rune::Pixels::from_rgba(48, 48, include_bytes!("../../assets/types-48.rgba")[i * ONE..(i + 1) * ONE].to_vec())
}
#[cfg(windows)] #[path = "assoc_windows.rs"] mod sys;
#[cfg(windows)] pub use sys::*;
#[cfg(not(windows))] mod sys {
    pub fn state() -> super::State { super::State::On }
    pub fn from_args(_: impl Iterator<Item = String>) -> bool { false }
}
#[cfg(not(windows))] pub use sys::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_ending_has_one_kind_and_every_kind_an_icon() {
        let mut all: Vec<_> = KINDS.iter().flat_map(|k| k.ends).collect();
        let n = all.len();
        all.sort(); all.dedup();
        assert_eq!(all.len(), n);
        for (i, k) in KINDS.iter().enumerate() { assert_eq!(k.icon as usize, 101 + i); let _ = picture(i); }
    }
}
