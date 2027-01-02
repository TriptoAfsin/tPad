//! tPad's place on the desktop: above other windows, the keys that show and hide it, the taskbar's right-click list, and printing.
//! Nothing here does anything in tests and pictures, which have no window.
use crate::app::App;
use rune::{AppHandle, ShortcutId, WindowHandle};
use std::sync::{Mutex, OnceLock, atomic::{AtomicBool, AtomicU8, Ordering}};

static APP: OnceLock<AppHandle<App>> = OnceLock::new();
static WINDOW: Mutex<Option<WindowHandle>> = Mutex::new(None);
static ON_TOP: AtomicBool = AtomicBool::new(false);
/// How solid the window is, in percent.
static SOLID: AtomicU8 = AtomicU8::new(100);
static KEYS: Mutex<Option<ShortcutId>> = Mutex::new(None);

pub fn install(app: rune::App<App>) -> rune::App<App> {
    let _ = APP.set(app.handle());
    app.on_window(|w| { w.set_always_on_top(ON_TOP.load(Ordering::Relaxed)); let o = SOLID.load(Ordering::Relaxed); if o < 100 { w.set_opacity(f32::from(o) / 100.0, None); } *WINDOW.lock().unwrap() = Some(w.clone()); })
}
pub fn on_top(on: bool) {
    if ON_TOP.swap(on, Ordering::Relaxed) != on && let Some(w) = &*WINDOW.lock().unwrap() { w.set_always_on_top(on); }
}
/// Never under half, whatever the settings file says: a window nobody can see is a lost one.
pub fn opacity(percent: u8) {
    let p = percent.clamp(50, 100);
    if SOLID.swap(p, Ordering::Relaxed) != p && let Some(w) = &*WINDOW.lock().unwrap() { w.set_opacity(f32::from(p) / 100.0, None); }
}

/// The choices in settings. Not Alt+Shift: that switches the keyboard's language on Windows.
pub const HOTKEYS: [&str; 3] = ["Ctrl+Alt+N", "Ctrl+Alt+Space", "Ctrl+Shift+Space"];
/// Makes these the keys that show and hide tPad, in place of the last ones. None when `keys` is empty.
pub fn hotkey(keys: &str) {
    let Some(app) = APP.get() else { return };
    if let Some(id) = KEYS.lock().unwrap().take() { let _ = app.unregister_shortcut(id); }
    if keys.is_empty() { return; }
    let keys = keys.to_string();
    let register = move || {
        let Ok(k) = crate::menus::mac_keys_if(&keys, crate::os::MAC).parse() else { return };
        match app.register_shortcut_named(k, "show-tpad", "Show or hide tPad", |s: &mut App, _| flip(s)) {
            Ok(id) => *KEYS.lock().unwrap() = Some(id),
            Err(e) => app.update(move |s, tx| {
                let why = if matches!(e, rune::ShortcutError::Conflict | rune::ShortcutError::Backend(_)) { "Another program already uses it".into() } else { e.to_string() };
                s.say(format!("{} can't show tPad. {why}", crate::os::keys(&keys)), Some(tx));
                s.set.hotkey.clear();
                s.mark_settings(tx);
            }),
        }
    };
    // Linux desktops may ask the person first, which mustn't hold up the window. The others want this thread.
    if cfg!(target_os = "linux") { std::thread::spawn(register); } else { register() }
}
/// Out of the way when it's in front, and to the front when it isn't.
fn flip(s: &App) { if let Some(app) = APP.get() { if s.focused { app.minimize() } else { app.open() } } }

/// What a right-click on the taskbar button offers. Windows keeps this list itself, so private notes stay out of it.
pub fn jump_list(s: &App) {
    // A tPad started on another folder has notes the usual one can't open.
    if !crate::os::WINDOWS || APP.get().is_none() || std::env::var_os("TPAD_HOME").is_some() { return; }
    use rune::{JumpItem, JumpList};
    let mut all: Vec<_> = s.live().filter(|n| !n.temp && !(n.meta.title.is_empty() && n.meta.name.is_none() && n.meta.path.is_none())).collect();
    all.sort_by_key(|n| std::cmp::Reverse(n.meta.edited));
    let notes = all.into_iter().take(8).map(|n| JumpItem::new(n.title(), format!("--note={}", n.meta.id))).collect();
    rune::set_jump_list(JumpList::new().task(JumpItem::new("New note", "--new")).category("Recent notes", notes));
}

/// Opens the system's print window for this text. What came of it is said in the window.
pub fn print(title: String, text: String, font: String) {
    #[cfg(windows)] {
        let owner = WINDOW.lock().unwrap().as_ref().and_then(|w| w.with_raw_handle(|h| match h.as_raw() { rune::raw_window_handle::RawWindowHandle::Win32(h) => h.hwnd.get(), _ => 0 }).ok()).unwrap_or(0);
        // The window stays usable while the print window is open.
        std::thread::spawn(move || {
            let said = match paper::ask(owner, &title, &text, &font) { Ok(true) => format!("Sent {title} to the printer"), Ok(false) => return, Err(e) => format!("Couldn't print {title}: {e}") };
            if let Some(app) = APP.get() { app.update(move |s, tx| s.say(said, Some(tx))); }
        });
    }
    #[cfg(target_os = "macos")] {
        let safe = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let html = format!("<html><head><meta charset=\"utf-8\"></head><body><pre style=\"white-space:pre-wrap;font-family:'{}',Menlo,monospace;font-size:10.5pt\">{}</pre></body></html>", safe(&font).replace('\'', ""), safe(&text));
        if let Err(e) = rune::PrintJob::html(html).job_name(&title).print() && let Some(app) = APP.get() { app.update(move |s, tx| s.say(format!("Couldn't print {title}: {e}"), Some(tx))); }
    }
    #[cfg(target_os = "linux")] { let _ = (title, text, font); }
}

/// Text on paper, drawn by Windows itself, so every script a font on this computer has comes out right.
#[cfg(windows)]
mod paper {
    use std::ffi::c_void;
    type H = *mut c_void;
    #[repr(C)] struct Dialog { size: u32, owner: H, mode: H, names: H, dc: H, flags: u32, pages: [u16; 4], copies: u16, instance: H, data: isize, hooks: [H; 2], templates: [*const u16; 2], handles: [H; 2] }
    #[repr(C)] struct Doc { size: i32, name: *const u16, output: *const u16, kind: *const u16, flags: u32 }
    #[repr(C)] #[derive(Default)] struct Size { w: i32, h: i32 }
    #[link(name = "comdlg32")] unsafe extern "system" { fn PrintDlgW(d: *mut Dialog) -> i32; fn CommDlgExtendedError() -> u32; }
    #[link(name = "kernel32")] unsafe extern "system" { fn GlobalFree(h: H) -> H; }
    #[link(name = "gdi32")] unsafe extern "system" {
        fn GetDeviceCaps(dc: H, what: i32) -> i32;
        fn CreateFontW(h: i32, w: i32, esc: i32, or: i32, weight: i32, italic: u32, under: u32, strike: u32, set: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> H;
        fn SelectObject(dc: H, o: H) -> H; fn DeleteObject(o: H) -> i32; fn DeleteDC(dc: H) -> i32;
        fn GetTextExtentExPointW(dc: H, s: *const u16, n: i32, max: i32, fit: *mut i32, each: *mut i32, size: *mut Size) -> i32;
        fn TextOutW(dc: H, x: i32, y: i32, s: *const u16, n: i32) -> i32;
        fn StartDocW(dc: H, d: *const Doc) -> i32; fn StartPage(dc: H) -> i32; fn EndPage(dc: H) -> i32; fn EndDoc(dc: H) -> i32; fn AbortDoc(dc: H) -> i32;
        #[cfg(test)] fn CreateDCW(driver: *const u16, device: *const u16, port: *const u16, mode: H) -> H;
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

    /// Shows the print window and prints. False when it was cancelled.
    pub fn ask(owner: isize, title: &str, text: &str, font: &str) -> Result<bool, String> {
        const NO_SELECTION: u32 = 0x4; const NO_PAGES: u32 = 0x8; const RETURN_DC: u32 = 0x100; const DRIVER_COPIES: u32 = 0x40000;
        // SAFETY: every field of `Dialog` is a number or a pointer, for which zero means nothing.
        let mut d: Dialog = unsafe { std::mem::zeroed() };
        (d.size, d.owner, d.flags, d.copies) = (size_of::<Dialog>() as u32, owner as H, NO_SELECTION | NO_PAGES | RETURN_DC | DRIVER_COPIES, 1);
        // SAFETY: `d` is filled in as Windows asks, and lives through the call. What it hands back is freed once.
        unsafe {
            if PrintDlgW(&mut d) == 0 { return match CommDlgExtendedError() { 0 => Ok(false), 0x1008 => Err("there is no printer set up".into()), e => Err(format!("Windows gave error {e:#x}")) }; }
            for h in [d.mode, d.names] { if !h.is_null() { GlobalFree(h); } }
            if d.dc.is_null() { return Err("the printer didn't answer".into()); }
            let r = draw(d.dc, title, text, font, None);
            DeleteDC(d.dc);
            r.map(|()| true)
        }
    }
    /// Cuts a line into pieces that fit, at spaces where it can. `fits` says how many units of it do.
    fn cut<'a>(mut s: &'a [u16], fits: &dyn Fn(&[u16]) -> usize) -> Vec<&'a [u16]> {
        let mut out = vec![];
        loop {
            let n = fits(s);
            if n >= s.len() { out.push(s); return out; }
            let mut n = s[..n].iter().rposition(|c| *c == 32).map_or(n, |i| i + 1).max(1);
            // Never through the middle of a character that takes two units, such as an emoji.
            if s.get(n).is_some_and(|c| (0xDC00..0xE000).contains(c)) { n = if n > 1 { n - 1 } else { n + 1 }; }
            out.push(&s[..n]);
            s = &s[n..];
        }
    }
    /// SAFETY: `dc` must be a printer's device context that nothing else is using.
    unsafe fn draw(dc: H, title: &str, text: &str, font: &str, file: Option<&str>) -> Result<(), String> {
        // SAFETY: the caller's promise covers `dc`. The strings outlive each call, and their lengths are their own.
        unsafe {
            let cap = |i| GetDeviceCaps(dc, i);
            let (dx, dy) = (cap(88), cap(90));
            // 20 mm of paper all around. The printer measures from where it can start printing.
            let (left, top) = ((dx * 20 / 25 - cap(112)).max(0), (dy * 20 / 25 - cap(113)).max(0));
            let (width, bottom) = ((cap(8) - 2 * left).max(dx), cap(10) - top);
            let (face, name, out) = (wide(font), wide(title), file.map(wide));
            let make = |pt: i32| CreateFontW(-dy * pt / 720, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let (body, small) = (make(105), make(85));
            let old = SelectObject(dc, body);
            let line = dy * 105 * 14 / 7200;
            let fits = |s: &[u16]| { let (mut n, mut size) = (0, Size::default()); if GetTextExtentExPointW(dc, s.as_ptr(), s.len() as i32, width, &mut n, std::ptr::null_mut(), &mut size) == 0 { s.len() } else { n as usize } };
            let lines: Vec<Vec<u16>> = text.split('\n').map(|l| {
                let mut s = String::new();
                for c in l.trim_end_matches('\r').chars() { if c == '\t' { let n = 4 - s.chars().count() % 4; s.extend(std::iter::repeat_n(' ', n)) } else { s.push(c) } }
                s.encode_utf16().collect()
            }).collect();
            let rows: Vec<&[u16]> = lines.iter().flat_map(|l| cut(l, &fits)).collect();
            let each = ((bottom - 2 * line - top) / line).max(1) as usize;
            let pages = rows.len().div_ceil(each);
            let doc = Doc { size: size_of::<Doc>() as i32, name: name.as_ptr(), output: out.as_ref().map_or(std::ptr::null(), |o| o.as_ptr()), kind: std::ptr::null(), flags: 0 };
            let mut ok = StartDocW(dc, &doc) > 0;
            for (i, page) in rows.chunks(each).enumerate() {
                ok = ok && StartPage(dc) > 0;
                if !ok { break; }
                SelectObject(dc, body);
                for (j, r) in page.iter().enumerate() { TextOutW(dc, left, top + j as i32 * line, r.as_ptr(), r.len() as i32); }
                SelectObject(dc, small);
                let foot: Vec<u16> = format!("{title}   {} / {pages}", i + 1).encode_utf16().collect();
                TextOutW(dc, left, bottom - line, foot.as_ptr(), foot.len() as i32);
                ok = EndPage(dc) > 0;
            }
            if ok { ok = EndDoc(dc) > 0; } else { AbortDoc(dc); }
            SelectObject(dc, old);
            DeleteObject(body); DeleteObject(small);
            if ok { Ok(()) } else { Err("the printer stopped".into()) }
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test] fn long_lines_are_cut_at_spaces() {
            let s: Vec<u16> = "one two three 🎉🎉🎉".encode_utf16().collect();
            let got: Vec<String> = cut(&s, &|x| x.len().min(5)).into_iter().map(|p| String::from_utf16(p).expect("whole characters")).collect();
            assert_eq!(got, ["one ", "two ", "three", " ", "🎉🎉", "🎉"]);
            assert_eq!(cut(&[], &|x| x.len()).len(), 1, "an empty line still takes a row");
        }
        /// Writes a real PDF to look at: `TPAD_PDF=out.pdf cargo test prints_a_pdf -- --ignored`
        #[test] #[ignore] fn prints_a_pdf() {
            let file = std::env::var("TPAD_PDF").unwrap();
            let text = format!("Release checklist\n\nমিটিং কাল সকাল ১০টায়, সবাইকে জানাতে হবে। ✅ العربية 中文\n\tindented with a tab\n{}\n{}", "A long line that has to wrap at the edge of the paper. ".repeat(6), (1..=90).map(|i| format!("row {i}")).collect::<Vec<_>>().join("\n"));
            // SAFETY: the names end in zero, and the context is used here only.
            unsafe {
                let dc = CreateDCW(wide("WINSPOOL").as_ptr(), wide("Microsoft Print to PDF").as_ptr(), std::ptr::null(), std::ptr::null_mut());
                assert!(!dc.is_null());
                draw(dc, "Release checklist", &text, "Cascadia Mono", Some(&file)).unwrap();
                DeleteDC(dc);
            }
        }
    }
}
