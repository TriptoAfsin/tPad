//! Notes on disk. Each note is a plain text file. `index.json` holds the open tabs and the settings and is written as
//! you type. `history.json` lists the closed notes and is written only when that list changes, so a long history costs nothing.
//! `TPAD_HOME` moves the folder (tests and benchmarks use it).
use crate::files;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

impl Meta {
    /// What tabs and lists call this note. An `.env` note shows its first key, never the value.
    pub fn label(&self) -> String {
        if let Some(n) = &self.name { return n.clone(); }
        if let Some(p) = &self.path { return p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()); }
        if self.title.is_empty() { return "New note".into(); }
        if self.lang.as_deref() == Some("env") { self.title.split('=').next().unwrap_or("").trim().into() } else { self.title.clone() }
    }
}

pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Meta {
    pub id: u64,
    /// The name the user gave it. Without one the first line is the title.
    pub name: Option<String>,
    /// The first line, kept here so tabs can be drawn at launch without reading every note.
    pub title: String,
    pub lang: Option<String>,
    pub pinned: bool,
    pub caret: usize,
    /// When it was closed. None while it is an open tab.
    pub closed: Option<u64>,
    pub edited: u64,
    /// The file on disk this tab edits, and the hash of what we last read or wrote there.
    pub path: Option<PathBuf>,
    pub disk: u64,
    /// The file has edits that Ctrl+S hasn't written yet.
    pub dirty: bool,
    /// The encoding and line endings (true for CRLF) picked for the next save, until it is made.
    pub wants: Option<(files::Enc, bool)>,
}
#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Debug)]
pub enum Mode { #[default] System, Light, Dark }
/// Where the window was: outer corner and content size in pixels, and the display's scale.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Frame { pub at: (i32, i32), pub size: (u32, u32), pub scale: f64, pub max: bool }
impl Frame {
    /// A maximised window keeps the place and size it goes back to: the system's record of it, or the last one seen where the system has none (Mac, Linux).
    pub fn or_restored(self, restore: Option<((i32, i32), (u32, u32))>, last: Option<Frame>) -> Frame {
        if !self.max { return self; }
        match (restore, last) { (Some((at, size)), _) => Frame { at, size, ..self }, (None, Some(f)) => Frame { max: true, ..f }, _ => self }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings { pub mode: Mode, pub light: String, pub dark: String, pub accent: String,
    /// The note shown beside the active one, whether it is on the left, and the left pane's share.
    pub beside: Option<u64>, pub beside_left: bool, pub split: f32,
    pub wrap: bool, pub numbers: bool, pub spell: bool, pub speed_up: bool, pub shelf: bool, /// File, Edit and View above the tabs. Macs have theirs at the top of the screen.
    pub menu_bar: bool, /// Slimmer tabs, lists and bars.
    pub compact: bool, pub status: StatusBar, pub bar: TabBar, pub zoom: f32, /// The size of the whole window's contents.
    pub ui: f32, pub font: String, pub font_size: f32, pub frame: Option<Frame>,
    /// How many spaces Tab makes, or whether it types a tab character.
    pub tab: usize, pub tabs: bool,
    /// Above every other window. And the keys that show or hide tPad from anywhere, empty for none.
    pub on_top: bool, pub hotkey: String,
    /// How solid the window is, in percent: 50 to 100.
    pub opacity: u8,
    /// Files opened or saved, the latest first.
    pub recent: Vec<PathBuf>,
    /// When closing a tab asks first, and what the right-click menu holds.
    pub ask: Ask, pub menu: MenuSet }
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub enum Ask { /// For every note with text that isn't saved as a file.
    #[default] Notes, /// Only when edits to a file, or a private note, would be left behind.
    Files, Never }
/// The right-click menu: the icons at its top, then its rows in order, where "-" is a line.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MenuSet { pub top: Vec<String>, pub rows: Vec<String> }
impl Default for MenuSet { fn default() -> Self {
    let all = |v: &[&str]| v.iter().filter(|x| **x != "Print" || crate::os::PRINTS).map(|x| x.to_string()).collect();
    MenuSet { top: all(&["Cut", "Copy", "Paste", "Select all"]), rows: all(&["Search Google", "New note from selection", "Copy as", "Change case", "Lines", "Convert", "Markdown", "Comment lines", "Open recent", "Print", "Compare", "Insert date and time", "Language", "-", "Pin note", "Don't remember this note", "-", "Customise this menu"]) }
} }
/// The buttons at the end of the tab bar, before the three dots, which are always there and hold all of them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TabBar { pub history: bool, pub on_top: bool, pub settings: bool }
impl Default for TabBar { fn default() -> Self { TabBar { history: true, on_top: false, settings: false } } }
impl TabBar {
    pub const PARTS: [(&str, fn(&mut TabBar) -> &mut bool); 3] = [("History", |b| &mut b.history), ("Always on top", |b| &mut b.on_top), ("Settings", |b| &mut b.settings)];
}
/// What the bar at the bottom shows. With nothing picked there is no bar.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct StatusBar { pub position: bool, pub counts: bool, pub size: bool, pub path: bool, pub language: bool, pub encoding: bool, pub zoom: bool }
impl Default for StatusBar { fn default() -> Self { StatusBar { position: true, counts: true, size: true, path: false, language: true, encoding: true, zoom: true } } }
impl StatusBar {
    /// Each part, as settings names it.
    pub const PARTS: [(&str, fn(&mut StatusBar) -> &mut bool); 7] = [("Line and column", |s| &mut s.position), ("Words and characters", |s| &mut s.counts), ("File size", |s| &mut s.size), ("File path", |s| &mut s.path),
        ("Language", |s| &mut s.language), ("Encoding", |s| &mut s.encoding), ("Zoom", |s| &mut s.zoom)];
    pub fn any(&self) -> bool { let mut s = self.clone(); Self::PARTS.iter().any(|p| *p.1(&mut s)) }
}
impl Default for Settings {
    fn default() -> Self { Settings { mode: Mode::System, light: "Light".into(), dark: "tFiles".into(), accent: String::new(), beside: None, beside_left: false, split: 0.5, wrap: true, numbers: false, spell: true, speed_up: true, shelf: false, menu_bar: false, compact: false, tab: 4, tabs: false, on_top: false, opacity: 100, hotkey: String::new(), recent: vec![], ask: Ask::Notes, menu: MenuSet::default(), status: StatusBar::default(), bar: TabBar::default(), zoom: 1.0, ui: 1.0, font: crate::os::FONT.into(), font_size: 14.0, frame: None } }
}
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Index { pub next: u64, pub active: u64, pub notes: Vec<Meta>, pub settings: Settings,
    /// The closed notes came from the index, where tPad kept them at first, and need moving to `history.json`.
    #[serde(skip)] pub move_history: bool }

pub struct Store { pub dir: PathBuf }
/// Copies another tPad's notes here when this one has none yet. The list of notes goes last, so a copy cut short starts over.
fn bring(old: &Path, new: &Path) {
    if new.join("index.json").exists() || !old.join("index.json").exists() { return; }
    for folder in ["notes", "themes"] {
        let _ = fs::create_dir_all(new.join(folder));
        for f in fs::read_dir(old.join(folder)).into_iter().flatten().flatten() { if fs::copy(f.path(), new.join(folder).join(f.file_name())).is_err() { return; } }
    }
    for list in ["history.json", "index.json"] { if old.join(list).exists() && fs::copy(old.join(list), new.join(list)).is_err() { return; } }
}
#[cfg(test)]
mod moving {
    use super::*;
    #[test] fn notes_come_along_once_and_the_old_ones_stay() {
        let d = std::env::temp_dir().join(format!("tpad-bring-{}", std::process::id()));
        let (old, new) = (d.join("old"), d.join("new"));
        fs::create_dir_all(old.join("notes")).unwrap();
        fs::write(old.join("notes/1.txt"), "kept").unwrap(); fs::write(old.join("history.json"), "[]").unwrap(); fs::write(old.join("index.json"), "{}").unwrap();
        bring(&old, &new);
        assert_eq!(fs::read_to_string(new.join("notes/1.txt")).unwrap(), "kept");
        assert!(new.join("index.json").exists() && new.join("history.json").exists() && old.join("notes/1.txt").exists());
        fs::write(new.join("notes/1.txt"), "newer").unwrap();
        bring(&old, &new);
        assert_eq!(fs::read_to_string(new.join("notes/1.txt")).unwrap(), "newer", "a second start must not bring old text back");
        fs::remove_dir_all(&d).unwrap();
    }
}
impl Store {
    pub fn open() -> Self {
        let dir = std::env::var_os("TPAD_HOME").map(PathBuf::from)
            .or_else(|| crate::os::data_dir())
            .unwrap_or_else(|| ".tpad".into());
        // The first start of the Store's tPad: bring the notes of one installed with the setup program.
        if crate::os::package().is_some() && let Some(old) = std::env::var_os("LOCALAPPDATA") { bring(&Path::new(&old).join("tPad"), &dir); }
        Self::at(&dir)
    }
    pub fn at(dir: &Path) -> Self {
        let _ = fs::create_dir_all(dir.join("notes"));
        // Notes are nobody else's business on a shared computer. Windows keeps its folder private already.
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700)); }
        Store { dir: dir.into() }
    }
    pub fn note_path(&self, id: u64) -> PathBuf { self.dir.join("notes").join(format!("{id}.txt")) }
    /// Every note, open and closed. A damaged list falls back to its last good copy, then to the notes themselves.
    pub fn load(&self) -> Index {
        fn read<T: serde::de::DeserializeOwned>(p: PathBuf) -> Option<T> { serde_json::from_slice(&fs::read(p).ok()?).ok() }
        let mut ix: Index = read(self.dir.join("index.json")).or_else(|| read(self.dir.join("index.bak"))).unwrap_or_default();
        ix.move_history = ix.notes.iter().any(|m| m.closed.is_some());
        let mut known: std::collections::HashSet<u64> = ix.notes.iter().map(|m| m.id).collect();
        let history: Option<Vec<Meta>> = read(self.dir.join("history.json")).or_else(|| read(self.dir.join("history.bak")));
        // Without a readable history its notes still turn up below. They stay closed, or every one would become a tab.
        let lost = history.is_none() && self.dir.join("history.json").exists();
        // A note in both lists was being closed or reopened when tPad stopped. The index wins, so it is an open tab.
        ix.notes.extend(history.unwrap_or_default().into_iter().filter(|m| known.insert(m.id)));
        for e in fs::read_dir(self.dir.join("notes")).into_iter().flatten().flatten() {
            let Some(id) = e.file_name().to_str().and_then(|n| n.strip_suffix(".txt")).and_then(|n| n.parse::<u64>().ok()) else { continue };
            if !known.contains(&id) {
                let title = self.text(id).map(|t| first_line(&t)).unwrap_or_default();
                ix.notes.push(Meta { id, title, edited: now(), closed: lost.then(now), ..Meta::default() });
            }
        }
        ix.move_history |= lost;
        ix.next = ix.next.max(ix.notes.iter().map(|m| m.id + 1).max().unwrap_or(1));
        ix
    }
    pub fn text(&self, id: u64) -> io::Result<String> { fs::read_to_string(self.note_path(id)) }
    pub fn save_text(&self, id: u64, text: &str) -> io::Result<()> { files::write_atomic(&self.note_path(id), text.as_bytes()) }
    pub fn save_index(&self, ix: &Index) -> io::Result<()> { self.save_list("index", ix) }
    pub fn save_history(&self, closed: &[Meta]) -> io::Result<()> { self.save_list("history", &closed) }
    fn save_list(&self, name: &str, list: &impl Serialize) -> io::Result<()> {
        let p = self.dir.join(format!("{name}.json"));
        if p.exists() { let _ = fs::copy(&p, self.dir.join(format!("{name}.bak"))); }
        files::write_atomic(&p, &serde_json::to_vec(list).map_err(io::Error::other)?)
    }
    /// The text of many notes at once. Small files wait on the disk more than on the processor, so a few threads share them.
    pub fn read_all(&self, ids: &[u64]) -> Vec<(u64, String)> {
        let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
        std::thread::scope(|s| {
            let parts: Vec<_> = ids.chunks(ids.len().div_ceil(n).max(32)).map(|c| s.spawn(move || c.iter().filter_map(|&id| Some((id, self.text(id).ok()?))).collect::<Vec<_>>())).collect();
            parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
        })
    }
    pub fn forget(&self, id: u64) { let _ = fs::remove_file(self.note_path(id)); }
}
/// A name for a note: the first line that says something, without the marks around it. Not `{`, and not `#!/bin/bash`.
pub fn first_line(s: &str) -> String {
    let all = || s.lines().map(str::trim).filter(|l| !l.starts_with("#!")).map(|l| l.trim_start_matches(['#', '>', '-', '*', ' ']).trim());
    let l = all().find(|l| l.chars().any(char::is_alphanumeric)).or_else(|| all().find(|l| !l.is_empty())).unwrap_or("");
    // `"items": [` in a JSON file reads as `items`.
    let l = if l.starts_with('"') { l.replace('"', "") } else { l.to_string() };
    let short = l.trim_end_matches(['{', '[', ':', ',', ' ']);
    (if short.is_empty() { l.as_str() } else { short }).chars().take(60).collect()
}
/// `KEY=value` lines with the value hidden, for showing `.env` text in lists.
pub fn mask_env(line: &str) -> String {
    match line.split_once('=') { Some((k, v)) if !v.trim().is_empty() && !line.trim_start().starts_with('#') => format!("{k}=••••••"), _ => line.into() }
}

pub struct Hit { pub id: u64, pub line: String, pub at: usize, pub len: usize }
/// Notes whose title or text holds `q`, newest first, with the line it was found on.
pub fn search(notes: &[Meta], texts: &HashMap<u64, String>, q: &str) -> Vec<Hit> {
    let mut order: Vec<&Meta> = notes.iter().collect();
    order.sort_by_key(|m| (m.closed.is_some(), std::cmp::Reverse(m.edited)));
    order.into_iter().filter_map(|m| {
        let t = texts.get(&m.id).map_or("", String::as_str);
        let env = m.lang.as_deref() == Some("env");
        if q.is_empty() {
            let line = t.lines().map(str::trim).filter(|l| !l.is_empty()).nth(1).unwrap_or("");
            return Some(Hit { id: m.id, line: if env { mask_env(line) } else { line.chars().take(200).collect() }, at: 0, len: 0 });
        }
        let Some(r) = crate::textops::find(t, q, false, false).into_iter().next() else {
            let name = m.name.as_deref().unwrap_or(&m.title);
            return (!crate::textops::find(name, q, false, false).is_empty()).then(|| Hit { id: m.id, line: String::new(), at: 0, len: 0 });
        };
        let l = crate::textops::line_range(t, r.start);
        let line = t[l.clone()].to_string();
        if env { return Some(Hit { id: m.id, line: mask_env(&line), at: 0, len: 0 }); }
        let (line, at) = crate::textops::snippet(t, l, r);
        Some(Hit { id: m.id, line, at: at.start, len: at.len() })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> Store { let d = std::env::temp_dir().join(format!("tpad-test-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); Store::at(&d) }
    #[test] fn names_say_something() {
        for (text, name) in [("{\n  \"items\": [\n", "items"), ("#!/bin/bash\n# clean up\nrm x", "clean up"), ("## Plan:\n", "Plan"), ("web:\n  port: 80", "web"), ("{\n}", "{"), ("He said \"hi\"", "He said \"hi\"")] { assert_eq!(first_line(text), name); }
    }
    #[test] fn survives_a_damaged_index() {
        let s = tmp("idx");
        s.save_text(7, "# Keep me\nbody").unwrap();
        fs::write(s.dir.join("index.json"), b"{broken").unwrap();
        let ix = s.load();
        assert_eq!((ix.notes[0].id, ix.notes[0].title.as_str(), ix.next), (7, "Keep me", 8));
        s.save_index(&ix).unwrap(); s.save_index(&ix).unwrap();
        fs::write(s.dir.join("index.json"), b"").unwrap();
        assert_eq!(s.load().notes, ix.notes);
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test] fn history_has_its_own_file() {
        let s = tmp("hist");
        let (open, shut) = (Meta { id: 1, ..Meta::default() }, Meta { id: 2, closed: Some(5), ..Meta::default() });
        for id in [1, 2] { s.save_text(id, "x").unwrap(); }
        // The first layout kept both in the index.
        s.save_index(&Index { notes: vec![open.clone(), shut.clone()], ..Index::default() }).unwrap();
        let ix = s.load();
        assert!(ix.move_history && ix.notes == [open.clone(), shut.clone()]);
        s.save_history(std::slice::from_ref(&shut)).unwrap();
        s.save_index(&Index { notes: vec![open.clone()], ..Index::default() }).unwrap();
        let ix = s.load();
        assert!(!ix.move_history && ix.notes == [open.clone(), shut.clone()]);
        // Stopped between the two writes of a close: still an open tab, and only once.
        s.save_history(&[shut, Meta { closed: Some(6), ..open }]).unwrap();
        assert_eq!(s.load().notes.iter().map(|m| (m.id, m.closed)).collect::<Vec<_>>(), [(1, None), (2, Some(5))]);
        // A history nobody can read comes back from the notes, closed rather than as tabs.
        for f in ["history.json", "history.bak"] { fs::write(s.dir.join(f), b"{").unwrap(); }
        let ix = s.load();
        assert!(ix.move_history && ix.notes.len() == 2 && ix.notes[1].closed.is_some());
        assert_eq!(s.read_all(&[1, 2, 9]).len(), 2);
        fs::remove_dir_all(&s.dir).unwrap();
    }
    #[test] fn names_notes_without_leaking() {
        let m = Meta { title: "KEY=topsecret".into(), lang: Some("env".into()), ..Meta::default() };
        assert_eq!((m.label().as_str(), first_line("{\n  \"a\": 1").as_str(), first_line("---\n").as_str()), ("KEY", "a: 1", ""));
    }
    #[test] fn finds_closed_notes_and_hides_secrets() {
        let n = vec![Meta { id: 1, closed: Some(1), ..Meta::default() }, Meta { id: 2, lang: Some("env".into()), ..Meta::default() }];
        let t = HashMap::from([(1, "x\n  the region is আ".into()), (2, "REGION=topsecret".into())]);
        let h = search(&n, &t, "region");
        assert_eq!(h.len(), 2);
        assert_eq!((h[0].id, h[0].line.as_str()), (2, "REGION=••••••"));
        assert_eq!(&h[1].line[h[1].at..h[1].at + h[1].len], "region");
        assert!(!search(&n, &t, "topsecret")[0].line.contains("topsecret"));
    }
}
