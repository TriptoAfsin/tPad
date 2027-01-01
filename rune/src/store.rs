//! Notes on disk. Each note is a plain text file, plus one index with tabs and settings.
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
}
#[derive(Clone, Copy, Serialize, Deserialize, Default, PartialEq, Debug)]
pub enum Mode { #[default] System, Light, Dark }
/// Where the window was: outer corner and content size in pixels, and the display's scale.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Frame { pub at: (i32, i32), pub size: (u32, u32), pub scale: f64, pub max: bool }
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings { pub mode: Mode, pub light: String, pub dark: String, pub accent: String,
    /// The note shown beside the active one, whether it is on the left, and the left pane's share.
    pub beside: Option<u64>, pub beside_left: bool, pub split: f32,
    pub wrap: bool, pub numbers: bool, pub spell: bool, pub shelf: bool, pub zoom: f32, pub font: String, pub font_size: f32, pub frame: Option<Frame> }
impl Default for Settings {
    fn default() -> Self { Settings { mode: Mode::System, light: "Light".into(), dark: "Dark".into(), accent: String::new(), beside: None, beside_left: false, split: 0.5, wrap: true, numbers: false, spell: true, shelf: false, zoom: 1.0, font: "Cascadia Mono".into(), font_size: 14.0, frame: None } }
}
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Index { pub next: u64, pub active: u64, pub notes: Vec<Meta>, pub settings: Settings }

pub struct Store { pub dir: PathBuf }
impl Store {
    pub fn open() -> Self {
        let dir = std::env::var_os("TPAD_HOME").map(PathBuf::from)
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("tPad")))
            .unwrap_or_else(|| ".tpad".into());
        Self::at(&dir)
    }
    pub fn at(dir: &Path) -> Self { let _ = fs::create_dir_all(dir.join("notes")); Store { dir: dir.into() } }
    pub fn note_path(&self, id: u64) -> PathBuf { self.dir.join("notes").join(format!("{id}.txt")) }
    /// Reads the index. If it is damaged, falls back to the last good copy, then rebuilds from the notes themselves.
    pub fn load(&self) -> Index {
        let read = |n: &str| serde_json::from_slice::<Index>(&fs::read(self.dir.join(n)).ok()?).ok();
        let mut ix = read("index.json").or_else(|| read("index.bak")).unwrap_or_default();
        let known: std::collections::HashSet<u64> = ix.notes.iter().map(|m| m.id).collect();
        for e in fs::read_dir(self.dir.join("notes")).into_iter().flatten().flatten() {
            let Some(id) = e.file_name().to_str().and_then(|n| n.strip_suffix(".txt")).and_then(|n| n.parse::<u64>().ok()) else { continue };
            if !known.contains(&id) {
                let title = self.text(id).map(|t| first_line(&t)).unwrap_or_default();
                ix.notes.push(Meta { id, title, edited: now(), ..Meta::default() });
            }
        }
        ix.next = ix.next.max(ix.notes.iter().map(|m| m.id + 1).max().unwrap_or(1));
        ix
    }
    pub fn text(&self, id: u64) -> io::Result<String> { fs::read_to_string(self.note_path(id)) }
    pub fn save_text(&self, id: u64, text: &str) -> io::Result<()> { files::write_atomic(&self.note_path(id), text.as_bytes()) }
    pub fn save_index(&self, ix: &Index) -> io::Result<()> {
        let p = self.dir.join("index.json");
        if p.exists() { let _ = fs::copy(&p, self.dir.join("index.bak")); }
        files::write_atomic(&p, &serde_json::to_vec(ix).map_err(io::Error::other)?)
    }
    pub fn forget(&self, id: u64) { let _ = fs::remove_file(self.note_path(id)); }
}
pub fn first_line(s: &str) -> String {
    // A line such as `{` says nothing, so take the first one with a letter or digit, if there is one.
    let all = || s.lines().map(|l| l.trim().trim_start_matches(['#', '>', '-', '*', ' ']).trim());
    let l = all().find(|l| l.chars().any(char::is_alphanumeric)).or_else(|| all().find(|l| !l.is_empty())).unwrap_or("");
    l.chars().take(60).collect()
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
        // Start a long line near the match, so the match is in view.
        let skip = line[..r.start - l.start].char_indices().rev().nth(30).map_or(0, |(i, _)| i);
        let skip = if skip == 0 { line.len() - line.trim_start().len() } else { skip }.min(r.start - l.start);
        Some(Hit { id: m.id, line: line[skip..].chars().take(200).collect(), at: r.start - l.start - skip, len: r.end.min(l.end) - r.start })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> Store { let d = std::env::temp_dir().join(format!("tpad-test-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); Store::at(&d) }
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
    #[test] fn names_notes_without_leaking() {
        let m = Meta { title: "KEY=topsecret".into(), lang: Some("env".into()), ..Meta::default() };
        assert_eq!((m.label().as_str(), first_line("{\n  \"a\": 1").as_str(), first_line("---\n").as_str()), ("KEY", "\"a\": 1", ""));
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
