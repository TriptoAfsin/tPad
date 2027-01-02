//! What tPad knows and does. No drawing here: the view is in `ui.rs`.
use crate::{files::{self, Enc}, lang, store::{self, Hit, Index, Meta, Mode, Settings, Store}, textops as t, themes::{self, Theme}};
use rune_kit::diff::{DiffMode, DiffState, FileDiff};
use rune::{FileDialogOptions, Key, KeyEvent, LaunchArgs, TextEdit, Tx};
use std::{collections::{HashMap, HashSet}, ops::Range, path::{Path, PathBuf}, sync::mpsc, time::Duration};

/// How long a tab takes to open or close, as in Chrome.
pub const ANIM: f64 = 0.2;

pub struct Note {
    pub meta: Meta,
    pub doc: TextEdit,
    pub loaded: bool,
    /// Kept in memory only.
    pub temp: bool,
    pub enc: Enc,
    pub crlf: bool,
    /// When it opened or started closing, while that is being animated.
    pub born: Option<f64>,
    pub dying: Option<f64>,
}
impl Note {
    /// A file name for the language of this note, for colouring its comparison.
    fn file_name(&self) -> String { match &self.meta.path { Some(p) => p.file_name().unwrap_or_default().to_string_lossy().into(), None => format!("note.{}", lang::ending(self.lang())) } }
    pub fn title(&self) -> String { self.meta.label() }
    pub fn lang(&self) -> &str { self.meta.lang.as_deref().unwrap_or("text") }
    pub fn prose(&self) -> bool { matches!(self.lang(), "text" | "markdown") }
}

/// Texts on their way to the disk, kept until they are there.
type Flying = std::sync::Arc<std::sync::Mutex<HashMap<u64, std::sync::Arc<str>>>>;
enum Job { Text(u64, std::sync::Arc<str>), History(Vec<Meta>), Index(Box<Index>), Forget(u64), Done(mpsc::Sender<()>) }

#[derive(Clone, PartialEq)]
pub enum MenuKind { Editor, Tab(u64), Closed(u64), Language, Encoding, Ends, More }
/// A tab being dragged, and how far the pointer has gone, in tabs.
#[derive(Clone, Copy, PartialEq)]
pub struct Dragging { pub id: u64, pub by: f32 }
pub struct Spelling { pub range: Range<usize>, pub word: String, pub fixes: Vec<String> }
pub struct OpenMenu { pub at: (f32, f32), pub kind: MenuKind, pub sub: Option<&'static str>, pub link: Option<String>, pub spelling: Option<Spelling> }
#[derive(Clone, Copy, PartialEq)]
pub enum Panel { History, Window, Menu, Settings, Editor, Notes, Types, Keys, About }
#[derive(Clone, Copy, PartialEq)]
pub enum Group { Others, Right, Left, All }
/// What was answered to 'close this?'.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Answer { Save, Close, Cancel }
/// The question before tabs close.
#[derive(Clone, PartialEq, Debug)]
pub struct Asking { pub ids: Vec<u64>, pub files: usize, pub private: usize }
#[derive(Clone, Copy, PartialEq)]
pub enum Fix { Reload, KeepMine, BringBack }
pub struct Notice { pub text: String, pub fixes: Vec<(&'static str, Fix)>, pub until: Option<f64> }
#[derive(Default)]
pub struct Find { pub open: bool, pub replace: bool, pub q: TextEdit, pub with: TextEdit, pub case: bool, pub word: bool, /// What was typed is a pattern, and if it doesn't read as one.
    pub regex: bool, pub bad: bool, /// The only part of this note to look in, and the note's length when that was last right.
    pub scope: Option<(u64, Range<usize>, usize)>,
    /// What was selected when find opened. Stepping through matches selects each one, which would lose it.
    was: Range<usize>, pub hits: Vec<Range<usize>>, seen: Option<(u64, u64, String, [bool; 3], Option<Range<usize>>)> }
#[derive(Default, Clone, Copy)]
pub struct Counts { pub words: usize, pub chars: usize, /// The size of the file it would save as.
    pub bytes: usize }

/// How long the wheel has been turning one way, which is what makes a long scroll speed up.
#[derive(Default)]
pub struct WheelRun { last: Option<std::time::Instant>, up: bool, notches: u32 }
impl WheelRun {
    /// How many times further than usual this notch goes.
    pub fn turn(&mut self, up: bool, now: std::time::Instant) -> f32 {
        let same = up == self.up && self.last.is_some_and(|t| now.duration_since(t).as_millis() < 220);
        self.notches = if same { self.notches.saturating_add(1) } else { 0 };
        (self.last, self.up) = (Some(now), up);
        speed_up(self.notches)
    }
}
/// The first nine notches are plain, then each adds a little, up to four times as far.
fn speed_up(notches: u32) -> f32 { 1.0 + (notches.saturating_sub(8) as f32 * 0.15).min(3.0) }

pub struct App {
    pub wheel: WheelRun,
    pub store: Store,
    pub notes: Vec<Note>,
    pub closed: Vec<Meta>,
    pub active: u64,
    next: u64,
    pub set: Settings,
    pub themes: Vec<Theme>,
    pub drag: Option<Dragging>,
    /// The piece of the right-click menu picked in settings, and the one being dragged there.
    pub picked: Option<String>, pub held: Option<crate::ui::builder::Held>,
    pub asking: Option<Asking>,
    /// A note that closes once the Save window has written it.
    close_saved: Option<u64>,
    /// How many tabs the row is laid out for while the pointer stays on it, so the next close button comes to the pointer.
    pub hold: usize,
    /// A new tab is opening at the end of the row until then, and stays in sight.
    growing: f64,
    /// The window has the keyboard.
    pub focused: bool,
    /// The last notes closed together, with the order of the tabs and the active one before that.
    undo: Option<(Vec<u64>, Vec<u64>, u64)>,
    /// The closed note whose delete button was pressed once.
    pub doomed: Option<u64>,
    /// An interface size that waits for the clicking to stop, and until when.
    pub ui_next: Option<(f32, f64)>,
    /// Notes in the order they were last shown, the latest last.
    shown: Vec<u64>,
    flags: Vec<String>,
    /// The tab under the pointer.
    pub over: Option<u64>,
    pub menu: Option<OpenMenu>,
    pub panel: Option<Panel>,
    pub goto: Option<TextEdit>, pub rename: Option<(u64, TextEdit)>,
    pub notice: Option<Notice>,
    pub find: Find,
    pub query: TextEdit,
    pub texts: HashMap<u64, String>,
    pub hits: Vec<Hit>,
    pub clear_armed: bool,
    /// Installed fonts, read when the font list is first opened.
    pub fonts: Vec<String>,
    pub font_list: bool,
    /// The row of the notes list that Enter opens.
    pub pick: usize,
    pub font_q: TextEdit, pub accent_q: TextEdit, pub set_q: TextEdit, pub types: crate::assoc::State,
    pub counts: Counts, pub unspelled: HashMap<u64, (u64, Vec<Range<usize>>)>,
    /// The comparison on screen: what is on each side. Its lines are in `diff`.
    pub compare: Option<(String, String)>, pub diff: DiffState, pub column: bool,
    counted: Option<(u64, u64)>,
    dirty: HashSet<u64>,
    since: Option<f64>,
    due: f64,
    writer: Option<mpsc::Sender<Job>>,
    failed: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    flying: Flying,
    /// The in-window menu bar, and what the Mac's menus last showed.
    pub bar: rune_kit::MenubarState,
    started: bool,
    open_first: Vec<PathBuf>,
    /// The closed notes differ from `history.json`.
    history_changed: bool,
    /// The note and version on screen, and when its typing counts as paused.
    edit: (u64, u64, f64),
}

/// Bytes above which counting waits for a pause in the typing.
const BIG: usize = 200_000;

pub fn open() -> App {
    let store = Store::open();
    let ix = READ.lock().unwrap().take().unwrap_or_else(|| store.load());
    let mut a = App::with(store, ix, std::env::args_os().skip(1).map(PathBuf::from).filter(|p| p.is_file() && !cfg!(feature = "snap")).collect());
    a.flags = std::env::args_os().skip(1).filter_map(|a| a.into_string().ok()).filter(|a| a.starts_with("--")).collect();
    a
}
/// The notes read for the window's place, kept so launch reads them once.
static READ: std::sync::Mutex<Option<Index>> = std::sync::Mutex::new(None);

pub fn saved_frame() -> Option<crate::store::Frame> {
    let ix = Store::open().load();
    let f = ix.settings.frame;
    crate::desk::opacity(ix.settings.opacity);
    *READ.lock().unwrap() = Some(ix);
    f
}

impl App {
    pub fn remember_frame(&mut self, f: crate::store::Frame, tx: &mut Tx) { if self.set.frame != Some(f) { self.set.frame = Some(f); self.mark(None, tx); } }
    #[cfg(test)]
    pub fn new(store: Store, open_first: Vec<PathBuf>) -> Self { let ix = store.load(); Self::with(store, ix, open_first) }
    fn with(store: Store, ix: Index, open_first: Vec<PathBuf>) -> Self {
        let mut a = App {
            themes: themes::all(&store.dir.join("themes")).0, over: None, drag: None, picked: None, held: None, asking: None, close_saved: None, hold: 0, growing: 0.0, focused: false, undo: None, doomed: None, ui_next: None, shown: vec![], flags: vec![],
            store, notes: vec![], closed: vec![], active: ix.active, next: ix.next, set: ix.settings,
            wheel: WheelRun::default(), menu: None, panel: None, goto: None, rename: None, notice: None, find: Find::default(), query: TextEdit::new(""), texts: HashMap::new(), hits: vec![],
            clear_armed: false, pick: 0, fonts: vec![], font_list: false, font_q: TextEdit::new(""), accent_q: TextEdit::new(""), set_q: TextEdit::new(""), types: crate::assoc::State::Off, counts: Counts::default(), unspelled: HashMap::new(), compare: None, diff: DiffState::default(), column: false, counted: None, dirty: HashSet::new(), since: None, due: 0.0, writer: None,
            failed: Default::default(), flying: Default::default(), bar: Default::default(), started: false, open_first, history_changed: ix.move_history, edit: (0, 0, 0.0),
        };
        a.find.q = TextEdit::new("");
        a.find.with = TextEdit::new("");
        for m in ix.notes { if m.closed.is_some() { a.closed.push(m) } else { a.notes.push(note(m)) } }
        if a.notes.is_empty() { a.push_note(); a.notes[0].born = None; }
        if !a.notes.iter().any(|n| n.meta.id == a.active) { a.active = a.notes[0].meta.id; }
        a.load(a.active);
        a.set.split = a.set.split.clamp(0.15, 0.85);
        match a.set.beside { Some(b) if b != a.active && a.ix(b).is_some() => a.load(b), _ => a.set.beside = None }
        a
    }
    fn push_note(&mut self) -> u64 {
        let id = self.next;
        self.next += 1;
        let mut n = note(Meta { id, edited: store::now(), ..Meta::default() });
        n.loaded = true;
        self.notes.push(n);
        id
    }
    pub fn ix(&self, id: u64) -> Option<usize> { self.notes.iter().position(|n| n.meta.id == id) }
    pub fn cur(&self) -> &Note { self.notes.iter().find(|n| n.meta.id == self.active).expect("an active note") }
    pub fn cur_mut(&mut self) -> &mut Note { let a = self.active; self.notes.iter_mut().find(|n| n.meta.id == a).expect("an active note") }
    /// Open tabs, without the ones that are animating out.
    pub fn live(&self) -> impl Iterator<Item = &Note> { self.notes.iter().filter(|n| n.dying.is_none()) }

    /// Reads a note's text the first time it is shown, so launch only reads one.
    fn load(&mut self, id: u64) {
        let Some(i) = self.ix(id) else { return };
        if self.notes[i].loaded { return; }
        // Its newest text may still be waiting to be written.
        let waiting = self.flying.lock().unwrap().get(&id).map(|t| t.to_string());
        let text = waiting.map_or_else(|| self.store.text(id), Ok);
        let n = &mut self.notes[i];
        n.loaded = true;
        match text {
            Ok(s) => {
                let mut c = n.meta.caret.min(s.len());
                while !s.is_char_boundary(c) { c -= 1; }
                n.doc = editor(s);
                n.doc.set_caret(c);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => { let title = n.title(); self.say(format!("Couldn't read \u{201c}{title}\u{201d}: {e}"), None) }
        }
        if let Some(p) = self.notes[i].meta.path.clone() {
            if let Ok((s, e)) = std::fs::read(&p).map_err(|_| ()).and_then(|b| files::decode(&b).map_err(|_| ())) { self.notes[i].enc = e; self.notes[i].crlf = files::is_crlf(&s); }
            if let Some((e, crlf)) = self.notes[i].meta.wants { self.notes[i].enc = e; self.notes[i].crlf = crlf; }
        }
    }
    /// The note in a pane. The fallback is never drawn: a pane only exists while its note does.
    pub fn doc(&mut self, id: u64) -> &mut TextEdit { match self.ix(id) { Some(i) => &mut self.notes[i].doc, None => &mut self.query } }
    /// Makes the pane showing this note the active one, when typing or clicking moves there.
    pub fn front(&mut self, id: u64, tx: &mut Tx) { if self.set.beside == Some(id) { self.show(id, tx) } }
    /// Both panes' notes, left then right, while the window is split.
    pub fn panes(&self) -> Option<(u64, u64)> { self.set.beside.map(|b| if self.set.beside_left { (b, self.active) } else { (self.active, b) }) }
    pub fn open_beside(&mut self, id: u64, tx: &mut Tx) {
        if id == self.active { let a = self.active; let Some(o) = self.live().map(|n| n.meta.id).find(|i| *i != a) else { return self.split(tx) }; self.show(o, tx); }
        (self.set.beside, self.set.beside_left) = (Some(id), false);
        self.load(id);
        self.show(id, tx);
        self.focus_editor(tx);
    }
    /// Splits the window with a new note on the right, or goes back to one pane.
    pub fn split(&mut self, tx: &mut Tx) {
        if self.set.beside.take().is_some() { self.mark(None, tx); return self.focus_editor(tx); }
        let was = self.active;
        self.new_note("", tx);
        (self.set.beside, self.set.beside_left) = (Some(was), true);
    }
    /// Puts a comparison on screen. False when the texts are the same.
    pub fn show_diff(&mut self, old: (&str, &str), new: (&str, &str), path: &str) -> bool {
        let f = FileDiff::from_texts(path, old.1, new.1);
        if f.hunks.is_empty() { return false; }
        self.diff = DiffState::new(vec![f]);
        self.diff.set_mode(if self.column { DiffMode::Unified } else { DiffMode::Split });
        self.diff.set_wrap(self.set.wrap);
        (self.menu, self.panel, self.goto, self.find.open) = (None, None, None, false);
        self.compare = Some((old.0.into(), new.0.into()));
        true
    }
    pub fn load_all(&mut self) { for id in self.live().map(|n| n.meta.id).collect::<Vec<_>>() { self.load(id) } self.refresh() }
    fn compare_texts(&mut self, old: (String, String), new: (String, String), path: &str, tx: &mut Tx) {
        if old.1.len().max(new.1.len()) > 8 << 20 { return self.say("These are too long to compare (8 MB at most)", Some(tx)); }
        if !self.show_diff((&old.0, &old.1), (&new.0, &new.1), path) { return self.say(format!("{} and {} are the same", old.0, new.0), Some(tx)); }
        tx.focus_when_shown("diff", false);
    }
    fn named(&self, id: u64) -> (String, String) { let n = &self.notes[self.ix(id).expect("an open note")]; (n.title(), n.doc.text.to_string()) }
    /// Compares another note with this one. Split, they read left to right as on screen.
    pub fn compare_with(&mut self, id: u64, tx: &mut Tx) {
        self.load(id);
        let (a, b) = self.panes().filter(|p| p.0 == id || p.1 == id).unwrap_or((id, self.active));
        let (old, new, path) = (self.named(a), self.named(b), self.cur().file_name());
        self.compare_texts(old, new, &path, tx);
    }
    pub fn compare_saved(&mut self, tx: &mut Tx) {
        let n = self.cur();
        let Some(p) = n.meta.path.clone() else { return };
        match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| files::decode(&b).map_err(|e| e.to_string())) {
            Ok((s, _)) => { let (new, path) = (self.named(self.active), self.cur().file_name()); self.compare_texts(("Saved file".into(), files::to_lf(&s).to_string()), ("Your edits".into(), new.1), &path, tx) }
            Err(e) => self.say(format!("Couldn't read the saved file: {e}"), Some(tx)),
        }
    }
    pub fn compare_clipboard(&mut self, tx: &mut Tx) {
        tx.read_clipboard(|s: &mut App, c, tx| {
            let t = files::to_lf(c.text());
            if t.is_empty() { return s.say("There's no text on the clipboard", Some(tx)); }
            let (new, path) = (s.named(s.active), s.cur().file_name());
            s.compare_texts(("Clipboard".into(), t.to_string()), new, &path, tx);
        });
    }
    /// F8: the two panes, or a file with its saved copy.
    pub fn compare_key(&mut self, tx: &mut Tx) {
        if self.compare.take().is_some() { return self.focus_editor(tx); }
        if let Some(b) = self.set.beside { self.compare_with(b, tx) } else if self.cur().meta.dirty { self.compare_saved(tx) } else { self.say(format!("Split the window with {} to compare two notes, or right-click a tab", crate::os::keys("Ctrl+\\")), Some(tx)) }
    }
    pub fn focus_editor(&self, tx: &mut Tx) { tx.focus_when_shown(format!("ed-{}", self.active), false); }
    pub fn select(&mut self, id: u64, tx: &mut Tx) { self.show(id, tx); self.focus_editor(tx); }
    /// Brings a note to the front, leaving the focus where it is.
    fn show(&mut self, id: u64, tx: &mut Tx) {
        if self.ix(id).is_none_or(|i| self.notes[i].dying.is_some()) { return; }
        self.compare = None;
        // Already in the other pane: that pane becomes the active one, and nothing moves.
        if self.set.beside == Some(id) { self.set.beside = Some(self.active); self.set.beside_left ^= true; }
        self.active = id;
        self.load(id);
        self.put_away(id);
        self.find.seen = None;
        self.menu = None;
        if !self.set.shelf { tx.scroll_into_view(self.tab_name(id)); }
        self.mark(None, tx);
        self.check_disk(tx);
    }
    /// Lets go of the text of notes that were only looked at a while ago. It is on the disk, and comes back when they are shown.
    /// A note edited since the start stays, with its undo steps.
    fn put_away(&mut self, id: u64) {
        const KEPT: usize = 4;
        self.shown.retain(|x| *x != id);
        self.shown.push(id);
        if self.shown.len() <= KEPT { return; }
        let old = self.shown.remove(0);
        if self.set.beside == Some(old) || self.dirty.contains(&old) || self.flying.lock().unwrap().contains_key(&old) { return; }
        let Some(n) = self.ix(old).map(|i| &mut self.notes[i]) else { return };
        if !n.loaded || n.temp || n.meta.dirty || n.doc.content_revision() != 0 { return; }
        n.meta.caret = n.doc.range().0;
        n.doc = editor(String::new());
        n.loaded = false;
        self.unspelled.remove(&old);
    }
    pub fn new_note(&mut self, text: &str, tx: &mut Tx) -> u64 {
        let id = self.push_note();
        let i = self.notes.len() - 1;
        self.notes[i].born = Some(tx.clock());
        if !text.is_empty() {
            self.notes[i].doc = editor(text.into());
            self.notes[i].meta.title = store::first_line(text);
            self.notes[i].meta.lang = lang::guess(text).map(String::from);
            self.mark(Some(id), tx);
        }
        tx.wake_after(Duration::from_millis(1));
        self.select(id, tx);
        self.growing = tx.clock() + ANIM + 0.05;
        id
    }
    /// Closes tabs, after asking when the settings say so.
    pub fn close_ask(&mut self, ids: Vec<u64>, tx: &mut Tx) {
        use store::Ask;
        let text = |n: &Note| if n.loaded { !n.doc.text.trim().is_empty() } else { !n.meta.title.is_empty() };
        let all: Vec<&Note> = self.live().filter(|n| ids.contains(&n.meta.id)).collect();
        let files = all.iter().filter(|n| n.meta.dirty).count();
        let private = all.iter().filter(|n| n.temp && text(n)).count();
        let notes = all.iter().filter(|n| n.meta.path.is_none() && text(n)).count();
        let ask = match self.set.ask { Ask::Notes => files + private + notes > 0, Ask::Files => files + private > 0, Ask::Never => false };
        if !ask { return self.close_all(ids, tx); }
        self.menu = None;
        self.hold = 0;
        self.asking = Some(Asking { ids, files, private });
        tx.focus_when_shown("ask-yes", false);
    }
    fn close_all(&mut self, ids: Vec<u64>, tx: &mut Tx) { if let [id] = ids[..] { self.close(id, tx) } else { self.close_many(ids, tx) } }
    pub fn answer(&mut self, a: Answer, tx: &mut Tx) {
        let Some(q) = self.asking.take() else { return };
        if a == Answer::Cancel { return self.focus_editor(tx); }
        if a == Answer::Save {
            let was = self.active;
            for id in &q.ids {
                let Some(i) = self.ix(*id) else { continue };
                if self.notes[i].meta.dirty {
                    // Shown first: that loads its text, and a warning is then about the note on screen.
                    self.show(*id, tx);
                    self.save(false, tx);
                    // Another program changed the file, or it can't be written. Nothing closes until that is settled.
                    if self.cur().meta.dirty { return self.focus_editor(tx); }
                } else if self.notes[i].temp && q.files == 0 { self.set_temp(*id, false, tx); }
            }
            if let [id] = q.ids[..] && q.files + q.private == 0 { self.select(id, tx); self.close_saved = Some(id); return self.save(true, tx); }
            self.show(was, tx);
        }
        self.close_all(q.ids, tx);
    }
    /// Closes this kind of note without asking from now on.
    pub fn ask_less(&mut self, tx: &mut Tx) { self.set.ask = store::Ask::Files; self.answer(Answer::Close, tx); }
    /// A close button in the row of tabs. The others keep their width until the pointer leaves.
    pub fn close_here(&mut self, id: u64, tx: &mut Tx) { self.hold = self.hold.max(self.live().count()); self.close_ask(vec![id], tx); }
    pub fn close(&mut self, id: u64, tx: &mut Tx) {
        let Some(i) = self.ix(id) else { return };
        if self.notes[i].dying.is_some() { return; }
        self.notes[i].dying = Some(tx.clock());
        tx.wake_after(Duration::from_secs_f64(ANIM + 0.01));
        // Closing either pane leaves the other one on its own.
        if let Some(b) = self.set.beside { if b == id { self.set.beside = None } else if self.active == id { self.select(b, tx); self.set.beside = None } }
        if self.live().next().is_none() { self.new_note("", tx); }
        if self.active == id {
            let next = self.notes[i..].iter().find(|n| n.dying.is_none()).or_else(|| self.notes[..i].iter().rev().find(|n| n.dying.is_none())).unwrap().meta.id;
            self.select(next, tx);
        }
        self.retire(i);
        self.mark(None, tx);
    }
    /// Moves a closing note to history. Empty notes and notes that shouldn't be remembered just go.
    fn retire(&mut self, i: usize) {
        let n = &mut self.notes[i];
        let id = n.meta.id;
        if n.temp || (n.loaded && n.doc.text.trim().is_empty() && n.meta.path.is_none()) { self.dirty.remove(&id); self.job(Job::Forget(id)); return; }
        n.meta.closed = Some(store::now());
        if n.loaded { n.meta.caret = n.doc.range().0; }
        let m = n.meta.clone();
        if self.dirty.remove(&id) { let s = self.notes[i].doc.text.to_string().into(); self.job(Job::Text(id, s)); }
        self.closed.push(m);
        self.history_changed = true;
    }
    /// Takes a closed note out of history for good. A file it was opened from stays.
    pub fn delete_closed(&mut self, id: u64, tx: &mut Tx) {
        self.doomed = None;
        let before = self.closed.len();
        self.closed.retain(|m| m.id != id);
        if self.closed.len() == before { return; }
        self.texts.remove(&id);
        self.job(Job::Forget(id));
        self.history_changed = true;
        if self.panel == Some(Panel::History) { let at = self.pick; self.search(); self.pick = at.min(self.hits.len().saturating_sub(1)); }
        self.mark(None, tx);
    }
    pub fn reopen(&mut self, id: Option<u64>, tx: &mut Tx) {
        let id = id.or_else(|| self.closed.iter().max_by_key(|m| (m.closed, m.id)).map(|m| m.id));
        let Some(id) = id else { return };
        if self.ix(id).is_some_and(|i| self.notes[i].dying.is_none()) { return self.select(id, tx); }
        if self.bring_back(id, tx) { self.select(id, tx); }
    }
    /// Makes a closed note a tab again, without showing it.
    fn bring_back(&mut self, id: u64, tx: &mut Tx) -> bool {
        let Some(c) = self.closed.iter().position(|m| m.id == id) else { return false };
        let mut m = self.closed.remove(c);
        self.history_changed = true;
        m.closed = None;
        // It may still be animating out, with its text only now being written: take it back as it is.
        if let Some(i) = self.ix(id) { self.notes[i].dying = None; self.notes[i].meta = m; }
        else { let mut n = note(m); n.born = Some(tx.clock()); self.notes.push(n); tx.wake_after(Duration::from_millis(1)); }
        self.mark(None, tx);
        true
    }
    pub fn close_many(&mut self, ids: Vec<u64>, tx: &mut Tx) {
        let (order, active) = (self.live().map(|n| n.meta.id).collect(), self.active);
        // To a note that stays first, or each one closing would load and show the next.
        if ids.contains(&active) {
            let at = self.live().position(|n| n.meta.id == active).unwrap_or(0);
            let next = self.live().enumerate().filter(|(_, n)| !ids.contains(&n.meta.id)).min_by_key(|(i, _)| i.abs_diff(at)).map(|(_, n)| n.meta.id);
            match next { Some(id) => self.select(id, tx), None => { self.new_note("", tx); } }
        }
        for id in &ids { self.close(*id, tx); }
        // Empty notes are gone, and there is nothing of them to bring back.
        let ids: Vec<u64> = ids.into_iter().filter(|id| self.closed.iter().any(|m| m.id == *id)).collect();
        if ids.is_empty() { return; }
        let text = if ids.len() == 1 { "Closed 1 note".to_string() } else { format!("Closed {} notes", ids.len()) };
        self.undo = Some((ids, order, active));
        tx.wake_after(Duration::from_millis(10_050));
        self.notice = Some(Notice { text, fixes: vec![("Undo", Fix::BringBack)], until: Some(tx.clock() + 10.0) });
    }
    /// The notes closed together come back where they were.
    fn undo_close(&mut self, tx: &mut Tx) {
        self.notice = None;
        let Some((ids, order, active)) = self.undo.take() else { return };
        for id in ids { self.bring_back(id, tx); }
        // Tabs opened since stay at the end.
        self.notes.sort_by_key(|n| (!n.meta.pinned, order.iter().position(|id| *id == n.meta.id).unwrap_or(usize::MAX)));
        self.select(active, tx);
    }
    /// A tab's place, the place it would be dropped at, and how far it has been dragged, in tabs. Pinned ones keep to their own end.
    pub fn slot(&self) -> Option<(usize, usize, f32)> {
        let d = self.drag?;
        let from = self.live().position(|n| n.meta.id == d.id)?;
        let pins = self.live().filter(|n| n.meta.pinned).count();
        let (lo, hi) = if from < pins { (0, pins) } else { (pins, self.live().count()) };
        let by = d.by.clamp(lo as f32 - from as f32, (hi - 1) as f32 - from as f32);
        Some((from, (from as f32 + by).round() as usize, by))
    }
    /// Dragging a tab, or a note in the shelf. `by` is how far the pointer went, in tabs.
    pub fn drag_tab(&mut self, id: u64, phase: rune::Phase, by: f32, far: bool, cancelled: bool, tx: &mut Tx) {
        match phase {
            rune::Phase::Move if far || self.drag.is_some() => self.drag = Some(Dragging { id, by }),
            rune::Phase::Up => {
                let slot = self.slot();
                if self.drag.take().is_some() && !cancelled && let Some((_, to, _)) = slot { self.move_note(id, to, tx); }
            }
            _ => {}
        }
    }
    /// Puts a tab at another place among the open ones.
    fn move_note(&mut self, id: u64, to: usize, tx: &mut Tx) {
        let ids: Vec<u64> = self.live().map(|n| n.meta.id).collect();
        let (Some(from), Some(i), Some(&there)) = (ids.iter().position(|x| *x == id), self.ix(id), ids.get(to)) else { return };
        if from == to || self.cur_pinned(id) != self.cur_pinned(there) { return; }
        let n = self.notes.remove(i);
        let at = self.ix(there).map_or(self.notes.len(), |j| if to > from { j + 1 } else { j });
        self.notes.insert(at, n);
        self.mark(None, tx);
    }
    fn cur_pinned(&self, id: u64) -> bool { self.ix(id).is_some_and(|i| self.notes[i].meta.pinned) }
    /// One place to the left or right, from the keyboard.
    pub fn nudge(&mut self, back: bool, tx: &mut Tx) {
        let Some(at) = self.live().position(|n| n.meta.id == self.active) else { return };
        if let Some(to) = if back { at.checked_sub(1) } else { Some(at + 1) } { self.move_note(self.active, to, tx); tx.scroll_into_view(self.tab_name(self.active)); }
    }
    /// The tabs around this one that a 'close' row means. Pinned ones are never among them.
    pub fn group(&self, id: u64, which: Group) -> Vec<u64> {
        let at = self.live().position(|n| n.meta.id == id).unwrap_or(0);
        self.live().enumerate().filter(|(i, n)| !n.meta.pinned && match which { Group::Others => *i != at, Group::Right => *i > at, Group::Left => *i < at, Group::All => true }).map(|(_, n)| n.meta.id).collect()
    }
    pub fn pin(&mut self, id: u64, tx: &mut Tx) {
        let Some(i) = self.ix(id) else { return };
        self.notes[i].meta.pinned ^= true;
        self.notes.sort_by_key(|n| !n.meta.pinned);
        self.mark(None, tx);
    }
    pub fn duplicate(&mut self, id: u64, tx: &mut Tx) {
        self.load(id);
        let Some(i) = self.ix(id) else { return };
        let (s, l, name, temp) = (self.notes[i].doc.text.to_string(), self.notes[i].meta.lang.clone(), self.notes[i].title(), self.notes[i].temp);
        let new = self.new_note(&s, tx);
        let n = self.cur_mut();
        (n.meta.lang, n.meta.name) = (l, Some(format!("{name} copy")));
        if temp { self.set_temp(new, true, tx); }
    }
    pub fn step_tab(&mut self, back: bool, tx: &mut Tx) { let id = self.beside(back); self.select(id, tx) }
    fn beside(&self, back: bool) -> u64 {
        let ids: Vec<u64> = self.live().map(|n| n.meta.id).collect();
        let at = ids.iter().position(|i| *i == self.active).unwrap_or(0);
        ids[(at + if back { ids.len() - 1 } else { 1 }) % ids.len()]
    }
    pub fn set_temp(&mut self, id: u64, on: bool, tx: &mut Tx) {
        let Some(i) = self.ix(id) else { return };
        self.notes[i].temp = on;
        if on { self.dirty.remove(&id); self.job(Job::Forget(id)); self.mark(None, tx); } else { self.mark(Some(id), tx); }
    }
    pub fn rename_start(&mut self, id: u64, tx: &mut Tx) {
        let Some(i) = self.ix(id) else { return };
        let name = self.notes[i].title();
        let mut e = TextEdit::new(name.clone());
        e.set_selection(0, name.len());
        self.rename = Some((id, e));
        tx.focus_when_shown("rename", false);
    }
    pub fn rename_end(&mut self, keep: bool, tx: &mut Tx) {
        let Some((id, e)) = self.rename.take() else { return };
        if keep && let Some(i) = self.ix(id) { let s = e.text.trim().to_string(); self.notes[i].meta.name = (!s.is_empty()).then_some(s); }
        self.mark(None, tx);
        self.focus_editor(tx);
    }

    // Editing
    pub fn edit(&mut self, r: Range<usize>, with: &str, select: Option<(usize, usize)>, tx: &mut Tx) {
        let d = &mut self.cur_mut().doc;
        d.undo_group(|d| { d.set_selection(r.start, r.end); d.insert(with); });
        if let Some((a, b)) = select { d.set_selection(a, b); }
        self.changed(tx);
    }
    /// The note's text changed: refresh its title and have it written soon.
    pub fn changed(&mut self, tx: &mut Tx) {
        let id = self.active;
        let n = self.cur_mut();
        n.meta.title = store::first_line(&n.doc.text);
        n.meta.edited = store::now();
        n.meta.dirty = n.meta.path.is_some();
        self.mark(Some(id), tx);
    }
    fn mark(&mut self, id: Option<u64>, tx: &mut Tx) {
        if let Some(id) = id && self.ix(id).is_some_and(|i| !self.notes[i].temp) { self.dirty.insert(id); }
        let now = tx.clock();
        let since = *self.since.get_or_insert(now);
        // A save writes the whole note, so a big one waits for a longer pause: 10 MB at most every 4 seconds while typing.
        let mb = id.and_then(|id| self.ix(id)).map_or(0.0, |i| self.notes[i].doc.text.len() as f64 / 1e6);
        let (pause, most) = if mb < 1.0 { (0.25, 0.7) } else { (0.6, (0.7 + mb / 3.0).min(5.0)) };
        self.due = (now + pause).min(since + most);
        tx.wake_at(self.due);
    }
    /// Edits that the writer hasn't been handed yet.
    pub fn saving(&self, id: u64) -> bool { self.dirty.contains(&id) && self.ix(id).is_some_and(|i| self.notes[i].meta.path.is_none()) }
    pub fn mark_settings(&mut self, tx: &mut Tx) { crate::desk::on_top(self.set.on_top); crate::desk::opacity(self.set.opacity); self.mark(None, tx); }
    #[cfg(test)] pub fn waiting(&self, id: u64) -> Option<String> { self.flying.lock().unwrap().get(&id).map(|t| t.to_string()) }
    /// As if the disk hadn't got to this text yet.
    #[cfg(test)] pub fn wait_for_disk(&self, id: u64, text: &str) { self.flying.lock().unwrap().insert(id, text.into()); }
    fn job(&mut self, j: Job) {
        match &j { Job::Text(id, s) => { self.flying.lock().unwrap().insert(*id, s.clone()); } Job::Forget(id) => { self.flying.lock().unwrap().remove(id); } _ => {} }
        let tx = self.writer.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Job>();
            let store = Store { dir: self.store.dir.clone() };
            let (failed, flying) = (self.failed.clone(), self.flying.clone());
            std::thread::spawn(move || {
                while let Ok(first) = rx.recv() {
                    // Only the newest version of each thing needs writing.
                    let (mut texts, mut history, mut index, mut done) = (HashMap::new(), None, None, vec![]);
                    for j in std::iter::once(first).chain(rx.try_iter()) {
                        match j {
                            Job::Text(id, s) => { texts.insert(id, Some(s)); }
                            Job::Forget(id) => { texts.insert(id, None); }
                            Job::Index(i) => index = Some(i),
                            Job::History(h) => history = Some(h),
                            Job::Done(d) => done.push(d),
                        }
                    }
                    let mut err = None;
                    for (id, s) in texts { match s { Some(s) => match store.save_text(id, &s) {
                        // A newer text may have set off meanwhile, and that one still has to land.
                        Ok(()) => { let mut f = flying.lock().unwrap(); if f.get(&id).is_some_and(|t| std::sync::Arc::ptr_eq(t, &s)) { f.remove(&id); } }
                        Err(e) => err = Some(e),
                    }, None => store.forget(id) } }
                    // Before the index: a note must be in one of them if tPad stops in between.
                    if let Some(h) = history && let Err(e) = store.save_history(&h) { err = Some(e); }
                    if let Some(i) = index && let Err(e) = store.save_index(&i) { err = Some(e); }
                    if let Some(e) = err { *failed.lock().unwrap() = Some(e.to_string()); }
                    for d in done { let _ = d.send(()); }
                }
            });
            tx
        });
        let _ = tx.send(j);
    }
    fn index(&self) -> Index {
        let open = self.live().filter(|n| !n.temp).map(|n| { let mut m = n.meta.clone(); if n.loaded { m.caret = n.doc.range().0; } m });
        Index { next: self.next, active: self.active, notes: open.collect(), settings: self.set.clone(), move_history: false }
    }
    pub fn flush(&mut self) {
        for id in std::mem::take(&mut self.dirty) { if let Some(i) = self.ix(id) { let s = self.notes[i].doc.text.to_string().into(); self.job(Job::Text(id, s)); } }
        if std::mem::take(&mut self.history_changed) { self.job(Job::History(self.closed.clone())); }
        let ix = Box::new(self.index());
        self.job(Job::Index(ix));
        self.since = None;
        crate::desk::jump_list(self);
    }
    /// Writes everything and waits for it, before the window goes.
    pub fn finish(&mut self) {
        if let Some((size, _)) = self.ui_next.take() { self.set.ui = size; }
        self.flush();
        let (tx, rx) = mpsc::channel();
        self.job(Job::Done(tx));
        let _ = rx.recv_timeout(Duration::from_secs(5));
    }
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut hit = false;
        if !self.started {
            self.started = true;
            for p in std::mem::take(&mut self.open_first) { self.open_path(&p, tx); }
            for f in std::mem::take(&mut self.flags) { self.flag(&f, tx); }
            crate::desk::on_top(self.set.on_top);
            if !self.set.hotkey.is_empty() { crate::desk::hotkey(&self.set.hotkey); }
            self.focus_editor(tx);
            hit = true;
        }
        if now < self.growing && !self.set.shelf { tx.scroll_to_x("tabs", 1e6); tx.wake_after(Duration::from_millis(4)); }
        for n in &mut self.notes { if n.born.is_some_and(|b| now > b) { n.born = None; hit = true; } }
        let before = self.notes.len();
        self.notes.retain(|n| n.dying.is_none_or(|d| now < d + ANIM));
        hit |= before != self.notes.len();
        if let Some((size, at)) = self.ui_next && now >= at { self.ui_next = None; self.set.ui = size; self.mark(None, tx); hit = true; }
        if self.since.is_some() && now >= self.due { self.flush(); }
        if let Some(e) = self.failed.lock().unwrap().take() { self.notice = Some(Notice { text: format!("Couldn't save your notes: {e}"), fixes: vec![], until: None }); hit = true; }
        if self.notice.as_ref().is_some_and(|n| n.until.is_some_and(|u| now >= u)) { self.notice = None; hit = true; }
        let (id, rev) = { let n = self.cur(); (n.meta.id, n.doc.content_revision()) };
        if (self.edit.0, self.edit.1) != (id, rev) { self.edit = (id, rev, now + 0.3); if self.cur().doc.text.len() > BIG { tx.wake_at(self.edit.2); } }
        crate::menus::sync(self);
        let before = self.counted;
        self.refresh_at(now);
        hit || before != self.counted
    }
    /// Brings the counts and find results up to date with the text.
    pub fn refresh(&mut self) { self.refresh_at(f64::MAX) }
    /// Counts and spelling for the text on screen. A big note keeps its last count until the typing pauses.
    fn refresh_at(&mut self, now: f64) {
        let n = self.cur();
        let (id, rev) = (n.meta.id, n.doc.content_revision());
        let busy = n.doc.text.len() > BIG && now < self.edit.2 && self.counted.is_some_and(|c| c.0 == id);
        if self.counted != Some((id, rev)) && !busy {
            self.counts = Counts { words: t::count_words(&n.doc.text), chars: n.doc.text.chars().count(), bytes: files::size(&n.doc.text, n.enc, n.crlf) };
            self.counted = Some((id, rev));
        }
        for id in [Some(self.active), self.set.beside].into_iter().flatten() {
            let Some(n) = self.ix(id).map(|i| &self.notes[i]) else { continue };
            let rev = n.doc.content_revision();
            if self.unspelled.get(&id).is_none_or(|u| u.0 != rev) {
                let skip = if n.prose() { t::unspelled(&n.doc.text, has_dictionary) } else { vec![] };
                self.unspelled.insert(id, (rev, skip));
            }
        }
        if self.find.open {
            self.keep_scope();
            let f = &self.find;
            let key = (id, rev, f.q.text.to_string(), [f.case, f.word, f.regex], f.scope.as_ref().map(|s| s.1.clone()));
            if f.seen.as_ref() != Some(&key) {
                let (s, re) = (&self.cur().doc.text, self.pattern());
                let bad = self.find.regex && !key.2.is_empty() && re.is_none();
                let mut hits = if key.2.is_empty() || bad { vec![] } else if let Some(re) = re { t::find_pattern(s, &re) } else { t::find(s, &key.2, key.3[0], key.3[1]) };
                if let Some(r) = &key.4 { hits.retain(|h| h.start >= r.start && h.end <= r.end); }
                (self.find.hits, self.find.bad, self.find.seen) = (hits, bad, Some(key));
            }
        }
    }
    fn pattern(&self) -> Option<regex::Regex> { let f = &self.find; if f.regex && !f.q.text.is_empty() { t::pattern(&f.q.text, f.case, f.word) } else { None } }
    /// The part being searched grows and shrinks with what is typed in it, and moves with what is typed before it.
    fn keep_scope(&mut self) {
        let Some((id, mut r, len)) = self.find.scope.take().filter(|s| s.0 == self.active) else { return };
        let d = &self.cur().doc;
        let (now, caret) = (d.text.len(), d.range().1);
        if now != len {
            let by = |n: usize| (n + now).saturating_sub(len);
            if caret <= by(r.start) { r.start = by(r.start); r.end = by(r.end); } else if caret <= r.end.max(by(r.end)) { r.end = by(r.end); }
        }
        let snap = |n: usize| { let mut n = n.min(now); while !d.text.is_char_boundary(n) { n -= 1; } n };
        let (a, b) = (snap(r.start), snap(r.end));
        self.find.scope = Some((id, a..b.max(a), now));
    }
    /// Looks only in the selection, or in the whole note again.
    pub fn find_within(&mut self, tx: &mut Tx) {
        if self.find.scope.take().is_none() {
            let d = &self.cur().doc;
            let (a, b) = d.range();
            let r = if a == b || self.find.hits.contains(&(a..b)) { self.find.was.clone() } else { a..b };
            if r.is_empty() || r.end > d.text.len() { self.say("Select the text to look in first", Some(tx)); } else { self.find.scope = Some((self.active, r, d.text.len())); }
        }
        self.refresh();
    }
    pub fn say(&mut self, text: impl Into<String>, tx: Option<&mut Tx>) {
        let until = tx.map(|tx| { tx.wake_after(Duration::from_millis(5050)); tx.clock() + 5.0 });
        self.notice = Some(Notice { text: text.into(), fixes: vec![], until });
    }

    /// Runs a text tool on the selection, or on the whole note when nothing is selected.
    pub fn apply(&mut self, whole_lines: bool, f: impl FnOnce(&str) -> Result<String, String>, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, b) = d.range();
        let r = if a == b { 0..d.text.len() } else if whole_lines { t::line_block(&d.text, a..b) } else { a..b };
        match f(&d.text[r.clone()]) {
            Ok(s) => { let sel = (a != b).then_some((r.start, r.start + s.len())); if s != d.text[r.clone()] { self.edit(r, &s, sel, tx); } }
            Err(e) => self.say(e, Some(tx)),
        }
        self.focus_editor(tx);
    }
    pub fn wrap(&mut self, mark: &str, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, b) = d.range();
        if a == b { let at = a + mark.len(); return self.edit(a..b, &format!("{mark}{mark}"), Some((at, at)), tx); }
        self.apply(false, |s| Ok(t::wrap(s, mark)), tx);
    }
    pub fn link(&mut self, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, b) = d.range();
        let s = d.selected().to_string();
        let url = s.starts_with("http://") || s.starts_with("https://");
        let (with, caret) = if url { (format!("[]({s})"), a + 1) } else { (format!("[{s}]()"), a + s.len() + 3) };
        self.edit(a..b, &with, Some((caret, caret)), tx);
    }
    pub fn task(&mut self, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, _) = d.range();
        let e = t::toggle_task(&d.text, a);
        let caret = if e.range.len() == 1 { a } else { e.range.start + e.with.len() };
        self.edit(e.range, &e.with, Some((caret, caret)), tx);
    }
    pub fn cut(&mut self, tx: &mut Tx) { let (a, b) = self.cur().doc.range(); tx.copy(self.cur().doc.selected()); self.edit(a..b, "", None, tx); }
    pub fn paste(&mut self, tx: &mut Tx) {
        tx.read_clipboard(|s: &mut App, c, tx| {
            let text = files::to_lf(c.text());
            if text.is_empty() { return s.say("There's no text to paste", Some(tx)); }
            s.guess(&text);
            let (a, b) = s.cur().doc.range();
            s.edit(a..b, &text, None, tx);
        });
    }
    /// Text landing in an empty note may say what language it is.
    pub fn guess(&mut self, text: &str) { let n = self.cur_mut(); if n.meta.lang.is_none() && n.doc.text.trim().is_empty() { n.meta.lang = lang::guess(text).map(String::from); } }

    // Files
    pub fn open_dialog(&mut self, tx: &mut Tx) {
        tx.pick_files(FileDialogOptions { title: "Open".into(), ..Default::default() }, |s: &mut App, r, tx| match r {
            Ok(Some(v)) => for h in v { if let Some(p) = h.path() { s.open_path(p, tx) } },
            Ok(None) => {}
            Err(e) => s.say(format!("Couldn't show the Open window: {e}"), Some(tx)),
        });
    }
    /// A replaced document starts at revision 0 again, so what was worked out for the old one has to go.
    pub fn recount(&mut self, id: u64) { self.counted = None; self.find.seen = None; self.unspelled.remove(&id); }
    pub fn open_path(&mut self, p: &Path, tx: &mut Tx) {
        let p = std::path::absolute(p).unwrap_or_else(|_| p.into());
        let known = self.live().find(|n| n.meta.path.as_ref() == Some(&p)).map(|n| n.meta.id);
        if let Some(id) = known { return self.select(id, tx); }
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let b = match std::fs::read(&p) { Ok(b) => b, Err(e) => { self.set.recent.retain(|r| *r != p); return self.say(format!("Couldn't open {name}: {e}"), Some(tx)) } };
        let (s, enc) = match files::decode(&b) { Ok(x) => x, Err(e) => return self.say(format!("{name} wasn't opened. {e}"), Some(tx)) };
        let blank = { let n = self.cur(); n.loaded && n.doc.text.is_empty() && n.meta.path.is_none() && n.meta.name.is_none() && !n.temp };
        let id = if blank { self.active } else { self.new_note("", tx) };
        let n = self.cur_mut();
        n.crlf = files::is_crlf(&s);
        n.enc = enc;
        // The field on screen may have the keyboard already, and then nothing tells its new text so.
        let typing = n.doc.focused;
        n.doc = editor(files::to_lf(&s));
        n.doc.focused = typing;
        n.doc.set_caret(0);
        n.meta.title = store::first_line(&s);
        n.meta.lang = lang::from_name(&name).map(String::from);
        n.meta.disk = files::hash(&b);
        n.meta.path = Some(p.clone());
        self.recall(p);
        self.recount(id);
        self.mark(Some(id), tx);
        self.focus_editor(tx);
    }
    /// Puts a file at the top of the recent ones.
    fn recall(&mut self, p: PathBuf) { self.set.recent.retain(|r| *r != p); self.set.recent.insert(0, p); self.set.recent.truncate(10); }
    /// The recent files, each with a name that tells it from the others.
    pub fn recent(&self) -> Vec<(String, PathBuf)> {
        let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.set.recent.iter().map(|p| {
            let n = name(p);
            let twice = self.set.recent.iter().filter(|q| name(q) == n).count() > 1;
            (if twice { format!("{n} ({})", p.parent().map_or(String::new(), name)) } else { n }, p.clone())
        }).collect()
    }
    /// Another encoding or other line endings, from the next save on.
    pub fn save_as_format(&mut self, enc: Enc, crlf: bool, tx: &mut Tx) {
        let id = self.active;
        let n = self.cur_mut();
        if n.meta.path.is_some() && (n.enc, n.crlf) != (enc, crlf) {
            (n.enc, n.crlf, n.meta.wants, n.meta.dirty) = (enc, crlf, Some((enc, crlf)), true);
            self.counted = None;
            self.mark(Some(id), tx);
            self.say(format!("{} saves it as {}, {}", crate::os::keys("Ctrl+S"), enc.label(), if crlf { "CRLF" } else { "LF" }), Some(tx));
        }
        self.focus_editor(tx);
    }
    pub fn print(&mut self, tx: &mut Tx) {
        let n = self.cur();
        if n.doc.text.trim().is_empty() { return self.say("There's nothing to print yet", Some(tx)); }
        crate::desk::print(n.title(), n.doc.text.to_string(), self.set.font.clone());
    }
    pub fn save(&mut self, save_as: bool, tx: &mut Tx) {
        let n = self.cur();
        let id = n.meta.id;
        if let (Some(p), false) = (n.meta.path.clone(), save_as) { return self.write_file(id, p, false, tx); }
        let ext = match n.lang() { "text" => "txt", "markdown" => "md", "js" => "js", "ts" => "ts", "python" => "py", "rust" => "rs", "powershell" => "ps1", "env" => "env", l => l };
        let title: String = n.title().chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect();
        let name = if n.meta.path.is_some() || title.ends_with(&format!(".{ext}")) { title } else { format!("{}.{ext}", title.trim().trim_end_matches('.')) };
        let o = FileDialogOptions { title: "Save as".into(), file_name: Some(name), ..Default::default() };
        tx.pick_save_file(o, move |s: &mut App, r, tx| match r {
            Ok(Some(h)) => if let Some(p) = h.path() { s.write_file(id, p.to_path_buf(), true, tx) },
            Ok(None) => s.close_saved = None,
            Err(e) => s.say(format!("Couldn't show the Save window: {e}"), Some(tx)),
        });
    }
    /// `chosen` means the user just picked this file in the Save dialog, which already asked about replacing it.
    fn write_file(&mut self, id: u64, p: PathBuf, chosen: bool, tx: &mut Tx) {
        let Some(i) = self.ix(id) else { return };
        let n = &self.notes[i];
        let old = std::fs::read(&p);
        if !chosen && old.as_ref().is_ok_and(|b| files::hash(b) != n.meta.disk) { return self.conflict(); }
        let old = if n.meta.path.as_ref() == Some(&p) && n.meta.wants.is_none() { old.ok().and_then(|b| files::decode(&b).ok()).map_or(String::new(), |x| x.0) } else { String::new() };
        let bytes = files::encode(&files::restore_eol(&old, &n.doc.text, n.crlf), n.enc);
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match files::write_atomic(&p, &bytes) {
            Ok(()) => {
                let n = &mut self.notes[i];
                n.meta.disk = files::hash(&bytes);
                (n.meta.dirty, n.meta.wants) = (false, None);
                if n.meta.path.as_ref() != Some(&p) { if let Some(l) = lang::from_name(&name) { n.meta.lang = Some(l.into()); } n.meta.path = Some(p); n.meta.name = None; }
                let p = n.meta.path.clone();
                if let Some(p) = p.clone() { self.recall(p); }
                self.mark(Some(id), tx);
                self.say(format!("Saved {name}"), Some(tx));
                if self.close_saved.take() == Some(id) { self.close(id, tx); }
                if let Some(p) = p && p.parent() == Some(self.themes_dir().as_path()) { self.use_theme_file(&p, tx); }
            }
            Err(e) => self.say(format!("Couldn't save {name}: {e}. The file on disk is unchanged"), None),
        }
    }
    fn conflict(&mut self) {
        self.notice = Some(Notice { text: format!("{} was changed by another program", self.cur().title()), fixes: vec![("Load their version", Fix::Reload), ("Keep mine", Fix::KeepMine)], until: None });
    }
    /// Looks for changes another program made to the active file.
    pub fn check_disk(&mut self, tx: &mut Tx) {
        let n = self.cur();
        let Some(b) = n.meta.path.as_ref().and_then(|p| std::fs::read(p).ok()) else { return };
        if files::hash(&b) == n.meta.disk { return; }
        if n.meta.dirty { self.conflict() } else { self.fix(Fix::Reload, tx) }
    }
    pub fn fix(&mut self, f: Fix, tx: &mut Tx) {
        if f == Fix::BringBack { return self.undo_close(tx); }
        self.notice = None;
        let Some(b) = self.cur().meta.path.as_ref().and_then(|p| std::fs::read(p).ok()) else { return };
        let id = self.active;
        let n = self.cur_mut();
        if f == Fix::Reload {
            let Ok((s, enc)) = files::decode(&b) else { return self.say("The new version isn't text tPad can read, so yours was kept", Some(tx)) };
            let c = n.doc.range().0;
            (n.enc, n.crlf) = (enc, files::is_crlf(&s));
            n.doc.replace_text_recorded(files::to_lf(&s));
            let mut c = c.min(n.doc.text.len());
            while !n.doc.text.is_char_boundary(c) { c -= 1; }
            n.doc.set_caret(c);
            (n.meta.dirty, n.meta.wants) = (false, None);
        }
        n.meta.disk = files::hash(&b);
        self.mark(Some(id), tx);
    }

    // History and find
    /// Another section of the open settings.
    pub fn settings_page(&mut self, p: Panel) {
        self.set_q = TextEdit::new("");
        self.clear_armed = false;
        self.font_list = false;
        if p == Panel::Types { self.types = crate::assoc::state(); }
        self.panel = Some(p);
    }
    #[cfg(windows)]
    /// Adds tPad to Explorer's file types, or takes it out again.
    pub fn set_up_types(&mut self, tx: &mut Tx) {
        if self.types == crate::assoc::State::On { crate::assoc::remove(); } else if let Err(e) = crate::assoc::add() { self.say(format!("Couldn't set up file types: {e}"), Some(tx)); }
        self.types = crate::assoc::state();
    }
    pub fn toggle_panel(&mut self, p: Panel, tx: &mut Tx) {
        self.set_q = TextEdit::new("");
        self.menu = None;
        self.clear_armed = false;
        self.doomed = None;
        self.font_list = false;
        self.panel = if self.panel == Some(p) { None } else { Some(p) };
        match self.panel {
            Some(Panel::Settings) => if let Some((f, e)) = self.load_themes().into_iter().next() { self.say(format!("{f}.json isn't a theme yet: {e}"), Some(tx)) },
            Some(Panel::History) => {
                self.show_history();
                tx.focus_when_shown("history-q", false);
            }
            None => { self.texts.clear(); self.focus_editor(tx) }
            _ => {}
        }
    }
    pub fn show_history(&mut self) {
        self.panel = Some(Panel::History);
        let ids: Vec<u64> = self.closed.iter().map(|m| m.id).chain(self.notes.iter().filter(|n| !n.loaded).map(|n| n.meta.id)).collect();
        let ids: Vec<u64> = ids.into_iter().filter(|id| !self.texts.contains_key(id)).collect();
        self.texts.extend(self.store.read_all(&ids));
        for (id, s) in self.flying.lock().unwrap().iter() { self.texts.insert(*id, s.to_string()); }
        self.query = TextEdit::new("");
        self.search();
    }
    pub fn search(&mut self) {
        let mut all: Vec<Meta> = vec![];
        for n in self.notes.iter().filter(|n| n.dying.is_none()) { if n.loaded { self.texts.insert(n.meta.id, n.doc.text.to_string()); } all.push(n.meta.clone()); }
        all.extend(self.closed.iter().cloned());
        self.pick = 0;
        self.doomed = None;
        self.hits = store::search(&all, &self.texts, self.query.text.trim());
    }
    /// Up and Down in the notes list, while the words typed stay in the search box.
    pub fn pick_key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        // Shift+Delete twice takes the picked note out of history, as the button on its row does.
        if e.key == Key::Delete && e.mods == (rune::Mods { shift: true, ..Default::default() }) && let Some(id) = self.hits.get(self.pick).map(|h| h.id).filter(|id| self.closed.iter().any(|m| m.id == *id)) {
            if self.doomed == Some(id) { self.delete_closed(id, tx) } else { self.doomed = Some(id) }
            return true;
        }
        if self.hits.is_empty() || e.mods != Default::default() || !matches!(e.key, Key::Up | Key::Down) { return false; }
        self.pick = if e.key == Key::Up { self.pick.saturating_sub(1) } else { (self.pick + 1).min(self.hits.len().min(200) - 1) };
        tx.scroll_into_view(format!("hit-{}", self.hits[self.pick].id));
        true
    }
    pub fn clear_history(&mut self, tx: &mut Tx) {
        if !self.clear_armed { self.clear_armed = true; return; }
        self.clear_armed = false;
        for m in std::mem::take(&mut self.closed) { self.job(Job::Forget(m.id)); self.texts.remove(&m.id); }
        self.history_changed = true;
        self.search();
        self.mark(None, tx);
    }
    pub fn open_goto(&mut self, tx: &mut Tx) { self.find.open = false; self.goto = Some(TextEdit::new("")); tx.focus_when_shown("goto-q", false) }
    pub fn open_find(&mut self, replace: bool, tx: &mut Tx) {
        let s = self.cur().doc.selected().to_string();
        let (a, b) = self.cur().doc.range();
        if !self.find.open { self.find.was = a..b; }
        if !s.is_empty() && !s.contains('\n') { self.find.q = TextEdit::new(s.clone()); }
        let n = self.find.q.text.len();
        self.find.q.set_selection(0, n);
        (self.find.open, self.find.replace) = (true, replace);
        self.refresh();
        tx.focus_when_shown("find-q", false);
    }
    pub fn close_find(&mut self, tx: &mut Tx) { self.find.open = false; self.find.scope = None; self.focus_editor(tx); }
    pub fn hit_at(&self) -> Option<usize> { let (a, b) = self.cur().doc.range(); self.find.hits.iter().position(|h| h.start == a && h.end == b) }
    pub fn show_hit(&mut self, i: usize, tx: &mut Tx) {
        let Some(r) = self.find.hits.get(i).cloned() else { return };
        self.cur_mut().doc.set_selection(r.start, r.end);
        tx.select_text(format!("ed-{}", self.active), r);
    }
    pub fn find_step(&mut self, back: bool, tx: &mut Tx) {
        self.refresh();
        let (a, b) = self.cur().doc.range();
        let h = &self.find.hits;
        let to = if back { h.iter().rev().find(|h| h.end <= a && h.start < a).or(h.last()) } else { h.iter().find(|h| h.start >= b && (h.start, h.end) != (a, b)).or(h.first()) };
        if let Some(i) = to.and_then(|r| h.iter().position(|x| x == r)) { self.show_hit(i, tx); }
    }
    pub fn replace_one(&mut self, tx: &mut Tx) {
        self.refresh();
        if let Some(i) = self.hit_at() { let r = self.find.hits[i].clone(); let w = self.pattern().map_or_else(|| self.find.with.text.to_string(), |re| t::fill(&re, &self.cur().doc.text, &r, &self.find.with.text)); self.edit(r, &w, None, tx); }
        self.find_step(false, tx);
    }
    pub fn replace_all(&mut self, tx: &mut Tx) {
        self.refresh();
        let n = self.find.hits.len();
        if n == 0 { return; }
        let (s, w, re) = (&self.cur().doc.text, &self.find.with.text, self.pattern());
        let mut out = String::with_capacity(s.len());
        let mut at = 0;
        for h in &self.find.hits { out.push_str(&s[at..h.start]); match &re { Some(re) => out.push_str(&t::fill(re, s, h, w)), None => out.push_str(w) } at = h.end; }
        out.push_str(&s[at..]);
        let all = 0..s.len();
        // Every match was inside the part being searched, so that is what grew or shrank.
        if let Some((_, r, len)) = &mut self.find.scope { r.end = r.end + out.len() - all.end; *len = out.len(); }
        self.edit(all, &out, Some((0, 0)), tx);
        self.say(format!("Replaced {n}"), Some(tx));
    }
    pub fn google(&mut self, tx: &mut Tx) {
        let q: String = t::one_line(self.cur().doc.selected()).chars().take(300).collect();
        if let Err(e) = tx.open_url(&format!("https://www.google.com/search?q={}", t::url_encode(&q))) { self.say(format!("Couldn't open your browser: {e:?}"), Some(tx)); }
    }
    pub fn open_menu(&mut self, at: (f32, f32), kind: MenuKind) {
        let (mut link, mut spelling) = (None, None);
        if kind == MenuKind::Editor {
            let n = self.cur();
            let (a, b) = n.doc.range();
            link = t::link_at(&n.doc.text, a).map(|r| n.doc.text[r].to_string());
            if self.set.spell && n.prose() && link.is_none() && !self.unspelled.get(&self.active).is_some_and(|u| u.1.iter().any(|r| r.contains(&a))) {
                let l = t::line_range(&n.doc.text, a);
                if let Some((s, e)) = rune::spell::misspelled_at(&n.doc.text[l.clone()], a - l.start) {
                    let r = l.start + s..l.start + e;
                    if (a == b && r.contains(&a)) || (a..b) == r { let word = n.doc.text[r.clone()].to_string(); spelling = Some(Spelling { fixes: rune::spell::suggest(&word).into_iter().take(5).collect(), word, range: r }); }
                }
            }
        }
        self.menu = Some(OpenMenu { at, kind, sub: None, link, spelling });
    }
    pub fn zoom(&mut self, by: f32, tx: &mut Tx) {
        self.set.zoom = if by == 0.0 { 1.0 } else { ((self.set.zoom + by) * 10.0).round().clamp(5.0, 40.0) / 10.0 };
        self.mark(None, tx);
    }
    /// A step larger or smaller for everything in the window. It waits a moment, or the button would move away under the pointer between two clicks.
    pub fn resize_ui(&mut self, up: bool, tx: &mut Tx) {
        let now = UI_SIZES.iter().position(|k| *k >= self.ui_size() - 0.01).unwrap_or(UI_SIZES.len() - 1);
        self.ui_next = Some((UI_SIZES[if up { (now + 1).min(UI_SIZES.len() - 1) } else { now.saturating_sub(1) }], tx.clock() + 0.6));
        tx.wake_after(Duration::from_millis(610));
    }
    /// The size picked, also while the window hasn't taken it yet.
    pub fn ui_size(&self) -> f32 { self.ui_next.map_or(self.set.ui, |n| n.0) }
    pub fn font_size(&mut self, by: f32, tx: &mut Tx) { self.set.font_size = (self.set.font_size + by).clamp(9.0, 32.0); self.mark(None, tx); }
    pub fn toggle_fonts(&mut self, tx: &mut Tx) {
        self.font_list ^= true;
        if self.fonts.is_empty() { self.fonts = crate::fonts::installed(); }
        self.font_q = TextEdit::new("");
        if self.font_list { tx.focus_when_shown("font-q", false); }
    }
    pub fn themes_dir(&self) -> PathBuf { std::path::absolute(self.store.dir.join("themes")).unwrap_or_else(|_| self.store.dir.join("themes")) }
    /// Read the theme files again. Returns the ones that can't be used, and why.
    fn load_themes(&mut self) -> Vec<(String, String)> {
        let (t, bad) = themes::all(&self.themes_dir());
        self.themes = t;
        bad
    }
    pub fn pick_theme(&mut self, name: String, dark: bool, tx: &mut Tx) {
        if dark { self.set.dark = name } else { self.set.light = name }
        if self.set.mode != Mode::System { self.set.mode = if dark { Mode::Dark } else { Mode::Light } }
        self.mark_settings(tx);
    }
    /// A theme file was saved: show it straight away, or say what is wrong with it.
    fn use_theme_file(&mut self, p: &Path, tx: &mut Tx) {
        let file = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if let Some((_, e)) = self.load_themes().into_iter().find(|b| b.0 == file) { return self.say(format!("Saved, but it isn't a theme yet: {e}"), None); }
        let Some(t) = std::fs::read_to_string(p).ok().and_then(|s| themes::parse(&s, &file, &themes::builtin()).ok()) else { return };
        self.say(format!("{} is saved and in use", t.name), Some(tx));
        self.pick_theme(t.name.clone(), t.dark(), tx);
    }
    /// Write the theme on screen to a new file and open it to edit.
    pub fn new_theme(&mut self, system_dark: bool, windows: [u8; 3], tx: &mut Tx) {
        let dir = self.themes_dir();
        let name = (1..).map(|i| if i == 1 { "My theme".to_string() } else { format!("My theme {i}") }).find(|n| !dir.join(format!("{n}.json")).exists() && self.themes.iter().all(|t| &t.name != n)).unwrap_or_default();
        let p = dir.join(format!("{name}.json"));
        let text = self.shown(system_dark, windows).file(&name);
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|()| files::write_atomic(&p, text.as_bytes())) { return self.say(format!("Couldn't make a theme file: {e}"), Some(tx)); }
        // The accent is part of the file now, so the one from settings mustn't cover it.
        self.set.accent.clear();
        self.panel = None;
        self.open_path(&p, tx);
        self.use_theme_file(&p, tx);
        self.say(format!("Change a colour and press {} to see it", crate::os::keys("Ctrl+S")), Some(tx));
        self.focus_editor(tx);
    }
    pub fn theme(&self, system_dark: bool) -> &Theme {
        let dark = match self.set.mode { Mode::System => system_dark, Mode::Light => false, Mode::Dark => true };
        let want = if dark { &self.set.dark } else { &self.set.light };
        self.themes.iter().find(|t| t.dark() == dark && &t.name == want).or_else(|| self.themes.iter().find(|t| t.dark() == dark)).expect("built-in themes")
    }

    /// The theme as shown: with the accent from settings, if one is set.
    pub fn shown(&self, system_dark: bool, windows: [u8; 3]) -> std::borrow::Cow<'_, Theme> {
        let t = self.theme(system_dark);
        match if self.set.accent == "windows" { Some(windows) } else { crate::themes::hex(&self.set.accent) } { Some(a) => std::borrow::Cow::Owned(t.with_accent(a)), None => std::borrow::Cow::Borrowed(t) }
    }

    // Keys
    /// Editing keys, before the editor sees them.
    pub fn editor_key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        let m = e.mods;
        let d = &self.cur().doc;
        let (a, b) = d.range();
        match &e.key {
            // With several cursors the editor itself puts a line break at each.
            Key::Enter if !m.cmd && d.has_extra_carets() => false,
            Key::Up | Key::Down if m.cmd && m.alt && !m.shift => { let d = &mut self.cur_mut().doc; if e.key == Key::Up { d.add_caret_above(None) } else { d.add_caret_below(None) }; true }
            Key::PageUp | Key::PageDown if m.cmd && m.shift => { self.nudge(e.key == Key::PageUp, tx); true }
            Key::Enter if m.cmd => { self.task(tx); true }
            Key::Enter if !m.shift && !m.alt && a == b && self.cur().prose() => match t::list_enter(&d.text, a) {
                Some(x) => { let c = x.range.start + x.with.len(); self.edit(x.range, &x.with, Some((c, c)), tx); true }
                None => false,
            },
            Key::Up | Key::Down if m.alt && !m.cmd => {
                let up = e.key == Key::Up;
                if m.shift { self.double_line(up, tx) } else if let Some((x, by)) = t::move_lines(&d.text, a..b, up) {
                    let to = |p: usize| (p as isize + by) as usize;
                    let sel = (to(a), to(b));
                    self.edit(x.range, &x.with, Some(sel), tx);
                }
                true
            }
            _ => false,
        }
    }
    fn double_line(&mut self, up: bool, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, b) = d.range();
        let r = t::line_block(&d.text, a..b);
        let s = format!("{}\n", &d.text[r.clone()]);
        let by = if up { 0 } else { s.len() };
        self.edit(r.start..r.start, &s, Some((a + by, b + by)), tx);
    }
    /// Comments the selected lines, or takes the marks off again.
    pub fn comment(&mut self, tx: &mut Tx) {
        let Some((open, close)) = lang::comment(self.cur().lang()) else { return self.say(format!("{} has no comments", lang::label(self.cur().lang())), Some(tx)) };
        let d = &self.cur().doc;
        let (a, b) = d.range();
        let r = t::line_block(&d.text, a..b);
        let new = t::toggle_comment(&d.text[r.clone()], open, close);
        // One cursor keeps its place in the text. A selection becomes the lines it touched.
        let at = (a + new.len()).saturating_sub(r.len()).clamp(r.start, r.start + new.len());
        let at = if close.is_empty() { at } else if new.len() > r.len() { (a + open.len() + 1).min(r.start + new.len()) } else { a.saturating_sub(open.len() + 1).max(r.start).min(r.start + new.len()) };
        let at = (0..=at).rev().find(|i| *i <= r.start || new.is_char_boundary(i - r.start)).unwrap_or(r.start);
        let sel = if a == b { (at, at) } else { (r.start, r.start + new.len()) };
        if new != d.text[r.clone()] { self.edit(r, &new, Some(sel), tx); }
    }
    fn cut_line(&mut self, tx: &mut Tx) {
        let d = &self.cur().doc;
        let (a, b) = d.range();
        let mut r = t::line_block(&d.text, a..b);
        // Take one line break with it: the one after, or the one before on the last line.
        if r.end < d.text.len() { r.end += 1 } else if r.start > 0 { r.start -= 1 }
        let at = r.start;
        self.edit(r, "", Some((at, at)), tx);
    }
    pub fn stamp(&mut self, tx: &mut Tx) { let (a, b) = self.cur().doc.range(); self.edit(a..b, &date_time(), None, tx); self.focus_editor(tx) }
    pub fn copy_block(&mut self, tx: &mut Tx) { let n = self.cur(); let l = if n.prose() { "" } else { n.lang() }; tx.copy(t::code_block(n.doc.selected(), l)) }
    fn tab_name(&self, id: u64) -> String { format!("{}-{id}", if self.set.shelf { "row" } else { "tab" }) }
    /// Keys on a focused tab: arrows step through the notes, Enter goes back to the page.
    pub fn tab_key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        match e.key {
            Key::Left | Key::Up | Key::Right | Key::Down => { let id = self.beside(matches!(e.key, Key::Left | Key::Up)); self.show(id, tx); self.cur_mut().doc.focused = false; tx.focus(self.tab_name(self.active), true) }
            Key::Enter => self.focus_editor(tx),
            Key::Text(ref s) if s == " " => self.focus_editor(tx),
            Key::Delete => { self.close_ask(vec![self.active], tx); if self.asking.is_none() { self.cur_mut().doc.focused = false; tx.focus(self.tab_name(self.active), true) } }
            _ => return false,
        }
        true
    }
    fn on_page(&self, tx: &Tx) -> bool { tx.focused().is_none_or(|k| k.contains("ed-")) }
    /// The Menu key and Shift+F10: the page's menu, at the caret. Elsewhere the focused element opens its own.
    fn menu_by_key(&mut self, tx: &mut Tx) {
        let id = self.active;
        let at = self.cur().doc.range().1;
        tx.text_caret_geometry(format!("ed-{id}"), at, rune::text::Affinity::Downstream, |s: &mut App, g, _| { let p = g.map_or((80.0, 80.0), |g| (g.rect[0], g.rect[1] + g.rect[3] + 4.0)); s.open_menu(p, MenuKind::Editor) });
    }
    pub fn goto_end(&mut self, go: bool, tx: &mut Tx) {
        let Some(g) = self.goto.take() else { return };
        if go && let Ok(n) = g.text.trim().parse::<usize>() {
            let d = &mut self.cur_mut().doc;
            let at = d.line_range(n.clamp(1, d.line_of_byte(d.text.len()) + 1) - 1).start;
            d.set_selection(at, at);
        }
        self.focus_editor(tx);
    }
    /// Shortcuts that work wherever the focus is.
    pub fn key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        let (m, sh) = (e.mods, e.mods.shift);
        // The question comes first: no shortcut works behind it.
        if self.asking.is_some() { if e.key == Key::Escape { self.answer(Answer::Cancel, tx); return true; } if e.key == Key::Enter { let q = self.asking.as_ref().unwrap(); let safe = q.files + q.private > 0; self.answer(if safe { Answer::Save } else { Answer::Close }, tx); return true; } return m.cmd || m.alt || matches!(e.key, Key::Function(_)); }
        match &e.key {
            Key::Escape if self.menu.is_some() => self.menu = None,
            Key::Escape if self.rename.is_some() => self.rename_end(false, tx),
            Key::Escape if self.panel.is_some() => { let p = self.panel.unwrap(); self.toggle_panel(p, tx) }
            Key::Escape if self.compare.is_some() => { self.compare = None; self.focus_editor(tx) }
            Key::Function(8) => self.compare_key(tx),
            Key::Function(7) => { self.diff.next_hunk(!sh, tx); }
            Key::Escape if self.goto.is_some() => self.goto_end(false, tx),
            Key::Escape if self.find.open => self.close_find(tx),
            Key::Escape if self.cur_mut().doc.clear_extra_carets() => {}
            Key::PageUp | Key::PageDown if m.cmd && sh => self.nudge(e.key == Key::PageUp, tx),
            Key::Tab if m.ctrl => self.step_tab(sh, tx),
            Key::ContextMenu if self.on_page(tx) => self.menu_by_key(tx),
            Key::Function(10) if sh && self.on_page(tx) => self.menu_by_key(tx),
            Key::Function(1) => self.toggle_panel(Panel::Keys, tx),
            Key::Function(5) => self.stamp(tx),
            Key::Function(6) => if let (true, Some(b), false) = (tx.text_focused(), self.set.beside, self.set.beside_left) { self.select(b, tx) } else if tx.text_focused() { tx.focus(self.tab_name(self.active), true) } else { self.focus_editor(tx) },
            Key::Function(11) => tx.toggle_full_screen(),
            Key::Function(3) => self.find_step(sh, tx),
            Key::Function(2) => self.rename_start(self.active, tx),
            Key::Text(c) if m.alt && !m.cmd && (c.eq_ignore_ascii_case("z") || c == "\u{3a9}") => { self.set.wrap ^= true; self.mark(None, tx) }
            Key::Command(c) if !m.alt => match (c, sh) {
                ('t', false) | ('n', false) => { self.new_note("", tx); }
                ('t', true) => self.reopen(None, tx),
                ('n', true) => { let s = self.cur().doc.selected().to_string(); self.new_note(&s, tx); }
                ('w', false) => self.close_ask(vec![self.active], tx),
                ('o', false) => self.open_dialog(tx),
                ('s', s) => self.save(s, tx),
                ('f', false) => self.open_find(false, tx),
                ('h', false) => self.open_find(true, tx),
                // Command+H never gets here on a Mac: it hides the app.
                ('h', true) if crate::os::MAC => self.open_find(true, tx),
                ('f', true) | ('h', true) | ('p', false) => self.toggle_panel(Panel::History, tx),
                ('e', true) => { self.set.shelf ^= true; self.mark(None, tx) }
                (',', _) => { let p = self.panel.filter(|p| *p != Panel::History).unwrap_or(Panel::Settings); self.toggle_panel(p, tx) },
                ('b', false) if tx.text_focused() => self.wrap("**", tx),
                ('i', false) if tx.text_focused() => self.wrap("*", tx),
                ('k', false) if tx.text_focused() => self.link(tx),
                ('\\', _) => self.split(tx),
                ('p', true) => self.pin(self.active, tx),
                ('d', true) => { self.duplicate(self.active, tx); }
                ('e', false) => self.google(tx),
                ('g', false) => self.open_goto(tx),
                ('j', false) if tx.text_focused() => { self.cur_mut().doc.add_next_occurrence(); }
                ('/', _) if tx.text_focused() => self.comment(tx),
                ('a', true) => { self.set.on_top ^= true; self.mark_settings(tx) }
                ('c', true) => self.copy_block(tx),
                ('j', true) => self.apply(false, t::json_format, tx),
                ('u', up) if tx.text_focused() => self.apply(false, |x| Ok(if up { x.to_uppercase() } else { x.to_lowercase() }), tx),
                ('l', false) if tx.text_focused() => { let d = &mut self.cur_mut().doc; let (a, b) = d.range(); let r = t::line_block(&d.text, a..b); let end = (r.end + 1).min(d.text.len()); d.set_selection(r.start, end); }
                ('d', false) if tx.text_focused() => self.double_line(false, tx),
                ('k', true) if tx.text_focused() => self.cut_line(tx),
                ('=' | '+', _) => self.zoom(0.1, tx),
                ('-', _) => self.zoom(-0.1, tx),
                ('0', _) => self.zoom(0.0, tx),
                (d @ '1'..='9', false) => { let i = *d as usize - '1' as usize; let ids: Vec<u64> = self.live().map(|n| n.meta.id).collect(); if let Some(id) = if i == 8 { ids.last() } else { ids.get(i) } { self.select(*id, tx) } }
                _ => return false,
            },
            _ => return false,
        }
        true
    }
    pub fn open_args(&mut self, a: LaunchArgs, tx: &mut Tx) {
        let cwd = a.cwd.unwrap_or_default();
        let files: Vec<PathBuf> = a.args.iter().map(|p| cwd.join(p)).filter(|p| p.is_file()).collect();
        for p in files { self.open_path(&p, tx); }
        for f in a.args.iter().filter_map(|a| a.to_str()) { self.flag(f, tx); }
    }
    /// What the taskbar's right-click list starts tPad with.
    pub fn flag(&mut self, f: &str, tx: &mut Tx) {
        if f == "--new" { self.new_note("", tx); }
        if let Some(id) = f.strip_prefix("--note=").and_then(|n| n.parse().ok()) { self.reopen(Some(id), tx); }
    }
}
pub const UI_SIZES: [f32; 8] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];
pub fn editor(s: String) -> TextEdit { TextEdit::new(s).with_return_inserts_newline(true) }
fn note(meta: Meta) -> Note { Note { meta, doc: editor(String::new()), loaded: false, temp: false, enc: Enc::Utf8, crlf: false, born: None, dying: None } }

/// The local date and time as `2027-01-31 18:05`.
pub fn date_time() -> String {
    let t = rune::LocalTime::at(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64));
    format!("{:04}-{:02}-{:02} {:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute)
}
/// Whether the system has a dictionary for a script's languages, such as Bangla's.
fn has_dictionary(langs: &[&str]) -> bool {
    static HAVE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    HAVE.get_or_init(rune::spell::languages).iter().any(|l| langs.contains(&l.split('-').next().unwrap_or(l)))
}
