//! File types: puts tPad in Explorer's "Open with" and in Windows' list of default apps, for this user only.
//! Nothing is written until the user asks, and Windows always leaves the choice of default to the user.
use std::ffi::c_void;
use std::path::Path;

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
/// Where it all goes. Tests use another place.
const HERE: &str = "Software";

type Wide = Vec<u16>;
fn wide(s: &str) -> Wide { s.encode_utf16().chain([0]).collect() }
const USER: isize = 0x8000_0001u32 as i32 as isize;
#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegSetKeyValueW(root: isize, key: *const u16, name: *const u16, kind: u32, data: *const c_void, bytes: u32) -> i32;
    fn RegGetValueW(root: isize, key: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, bytes: *mut u32) -> i32;
    fn RegDeleteKeyValueW(root: isize, key: *const u16, name: *const u16) -> i32;
    fn RegDeleteTreeW(root: isize, key: *const u16) -> i32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, a: *const c_void, b: *const c_void);
    fn ShellExecuteW(w: isize, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
}
fn put(key: &str, name: &str, value: &str) -> Result<(), String> {
    let (k, n, v) = (wide(key), wide(name), wide(value));
    // SAFETY: every pointer is to a live string that ends in zero, and the size is the value's own.
    match unsafe { RegSetKeyValueW(USER, k.as_ptr(), n.as_ptr(), 1, v.as_ptr().cast(), (v.len() * 2) as u32) } { 0 => Ok(()), e => Err(std::io::Error::from_raw_os_error(e).to_string()) }
}
fn get(key: &str, name: &str) -> Option<String> {
    let (k, n, mut out) = (wide(key), wide(name), vec![0u16; 2048]);
    let mut bytes = (out.len() * 2) as u32;
    // SAFETY: as above; `bytes` is the room in `out`. Flag 2 takes text only.
    (unsafe { RegGetValueW(USER, k.as_ptr(), n.as_ptr(), 2, std::ptr::null_mut(), out.as_mut_ptr().cast(), &mut bytes) } == 0).then(|| String::from_utf16_lossy(&out[..(bytes as usize / 2).saturating_sub(1)]))
}
fn drop_value(key: &str, name: &str) { let (k, n) = (wide(key), wide(name)); unsafe { RegDeleteKeyValueW(USER, k.as_ptr(), n.as_ptr()); } }
/// Only ever called with keys that belong to tPad alone.
fn drop_key(key: &str) { let k = wide(key); unsafe { RegDeleteTreeW(USER, k.as_ptr()); } }

fn command(exe: &str) -> String { format!("\"{exe}\" \"%1\"") }
fn add_at(at: &str, exe: &str) -> Result<(), String> {
    let (classes, about) = (format!("{at}\\Classes"), format!("{at}\\tPad\\Capabilities"));
    for k in &KINDS {
        let class = format!("{classes}\\{}", k.class);
        put(&class, "", k.name)?;
        put(&format!("{class}\\DefaultIcon"), "", &format!("\"{exe}\",-{}", k.icon))?;
        put(&format!("{class}\\shell\\open\\command"), "", &command(exe))?;
        for e in k.ends {
            put(&format!("{classes}\\.{e}\\OpenWithProgids"), k.class, "")?;
            put(&format!("{classes}\\Applications\\tpad.exe\\SupportedTypes"), &format!(".{e}"), "")?;
            put(&format!("{about}\\FileAssociations"), &format!(".{e}"), k.class)?;
        }
    }
    let app = format!("{classes}\\Applications\\tpad.exe");
    put(&app, "FriendlyAppName", "tPad")?;
    put(&format!("{app}\\DefaultIcon"), "", &format!("\"{exe}\",-1"))?;
    put(&format!("{app}\\shell\\open\\command"), "", &command(exe))?;
    put(&about, "ApplicationName", "tPad")?;
    put(&about, "ApplicationDescription", crate::ui::SUBTITLE)?;
    put(&about, "ApplicationIcon", &format!("\"{exe}\",-1"))?;
    put(&format!("{at}\\RegisteredApplications"), "tPad", &about)
}
fn remove_at(at: &str) {
    let classes = format!("{at}\\Classes");
    for k in &KINDS {
        for e in k.ends { drop_value(&format!("{classes}\\.{e}\\OpenWithProgids"), k.class); }
        drop_key(&format!("{classes}\\{}", k.class));
    }
    drop_key(&format!("{classes}\\Applications\\tpad.exe"));
    drop_key(&format!("{at}\\tPad\\Capabilities"));
    drop_value(&format!("{at}\\RegisteredApplications"), "tPad");
}
/// Explorer shows the new icons and "Open with" rows at once.
fn tell() { unsafe { SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()); } }
fn me() -> String { std::env::current_exe().unwrap_or_default().to_string_lossy().into_owned() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Off, On, /// Set up by a tPad in another folder.
    Elsewhere }
fn state_at(at: &str, exe: &str) -> State {
    match get(&format!("{at}\\Classes\\tPad.Text\\shell\\open\\command"), "") { None => State::Off, Some(c) if c.eq_ignore_ascii_case(&command(exe)) => State::On, Some(_) => State::Elsewhere }
}
pub fn state() -> State { state_at(HERE, &me()) }
pub fn add() -> Result<(), String> { add_at(HERE, &me())?; tell(); Ok(()) }
pub fn remove() { remove_at(HERE); tell() }
/// Windows' own page for tPad, where the user picks it as the default.
pub fn choose_defaults() -> bool {
    let (verb, page) = (wide("open"), wide("ms-settings:defaultapps?registeredAppUser=tPad"));
    unsafe { ShellExecuteW(0, verb.as_ptr(), page.as_ptr(), std::ptr::null(), std::ptr::null(), 1) > 32 }
}
/// `--register` and `--unregister`, for the installer. True when there is nothing else to do.
pub fn from_args(mut args: impl Iterator<Item = String>) -> bool {
    args.any(|a| match a.as_str() { "--register" => { let _ = add(); true } "--unregister" => { remove(); true } _ => false })
}
/// A kind's icon, 48 pixels wide, from the strip `scripts/icon.py` draws.
pub fn picture(i: usize) -> rune::Pixels {
    const ONE: usize = 48 * 48 * 4;
    rune::Pixels::from_rgba(48, 48, include_bytes!("../../assets/types-48.rgba")[i * ONE..(i + 1) * ONE].to_vec())
}
/// The name of the folder tPad runs from, for the notice that it was set up from elsewhere.
pub fn folder() -> String { Path::new(&me()).parent().map_or(String::new(), |p| p.to_string_lossy().into_owned()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sets_up_and_removes_only_its_own() {
        let at = format!("Software\\tPad test {}", std::process::id());
        put(&format!("{at}\\Classes\\.txt\\OpenWithProgids"), "Other.Text", "").unwrap();
        assert_eq!(state_at(&at, "C:\\a b\\tpad.exe"), State::Off);
        add_at(&at, "C:\\a b\\tpad.exe").unwrap();
        assert_eq!((state_at(&at, "c:\\A B\\tpad.exe"), state_at(&at, "D:\\tpad.exe")), (State::On, State::Elsewhere));
        assert_eq!(get(&format!("{at}\\Classes\\tPad.Markdown\\DefaultIcon"), "").unwrap(), "\"C:\\a b\\tpad.exe\",-102");
        assert_eq!(get(&format!("{at}\\tPad\\Capabilities\\FileAssociations"), ".yaml").unwrap(), "tPad.Config");
        assert!(get(&format!("{at}\\Classes\\.txt\\OpenWithProgids"), "tPad.Text").is_some());
        remove_at(&at);
        assert_eq!(state_at(&at, "C:\\a b\\tpad.exe"), State::Off);
        assert!(get(&format!("{at}\\Classes\\.txt\\OpenWithProgids"), "tPad.Text").is_none() && get(&format!("{at}\\RegisteredApplications"), "tPad").is_none());
        assert!(get(&format!("{at}\\Classes\\.txt\\OpenWithProgids"), "Other.Text").is_some(), "another app's entry stays");
        drop_key(&at);
    }
    #[test] fn every_ending_has_one_kind_and_every_kind_an_icon() {
        let mut all: Vec<_> = KINDS.iter().flat_map(|k| k.ends).collect();
        let n = all.len();
        all.sort(); all.dedup();
        assert_eq!(all.len(), n);
        for (i, k) in KINDS.iter().enumerate() { assert_eq!(k.icon as usize, 101 + i); let _ = picture(i); }
    }
}
