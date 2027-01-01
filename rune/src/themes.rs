//! Built-in themes (shared with the Blood build) and the user's own from the `themes` folder.
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Clone, Deserialize, Debug)]
pub struct Theme {
    pub name: String, pub mode: String,
    pub bg: String, pub panel: String, pub raised: String, pub hover: String, pub line: String,
    pub text: String, pub muted: String, pub faint: String, pub accent: String, pub on_accent: String, pub sel: String,
    pub key: String, pub str: String, pub num: String, pub com: String, pub head: String,
}
impl Theme {
    pub fn dark(&self) -> bool { self.mode == "dark" }
    #[cfg(test)] fn ok(&self) -> bool {
        [&self.bg, &self.panel, &self.raised, &self.hover, &self.line, &self.text, &self.muted, &self.faint, &self.accent, &self.on_accent, &self.sel, &self.key, &self.str, &self.num, &self.com, &self.head]
            .iter().all(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()))
            && ["light", "dark"].contains(&self.mode.as_str())
    }
}
/// Accents offered in settings, beside the theme's own and the one Windows uses.
pub const ACCENTS: [(&str, &str); 8] = [("Blue", "#3B82F6"), ("Teal", "#14B8A6"), ("Green", "#22C55E"), ("Yellow", "#EAB308"), ("Orange", "#F97316"), ("Red", "#EF4444"), ("Pink", "#EC4899"), ("Purple", "#8B5CF6")];
type Rgb = [u8; 3];
/// `#3b82f6`, `3b82f6` or `#38f`.
pub fn hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let long = match s.len() { 3 => s.chars().flat_map(|c| [c, c]).collect(), 6 => s.to_string(), _ => return None };
    let v = u32::from_str_radix(&long, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}
pub fn show(c: Rgb) -> String { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) }
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb { std::array::from_fn(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round() as u8) }
fn lum(c: Rgb) -> f64 {
    let f = |v: u8| { let v = f64::from(v) / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
fn contrast(a: Rgb, b: Rgb) -> f64 { let (a, b) = (lum(a), lum(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
impl Theme {
    /// This theme with another accent: lightened or darkened only as far as it takes to stay readable here.
    pub fn with_accent(&self, accent: Rgb) -> Theme {
        let at = |s: &str| hex(s).unwrap_or_default();
        let (bg, text) = (at(&self.bg), at(&self.text));
        let grounds = [bg, at(&self.panel), at(&self.raised)];
        let end = if self.dark() { [255; 3] } else { [0; 3] };
        let steps = || (0..=40).map(|i| f64::from(i) / 40.0);
        let a = steps().map(|t| mix(accent, end, t)).find(|a| grounds.iter().all(|g| contrast(*a, *g) >= 4.5)).unwrap_or(end);
        let sel = steps().map(|t| mix(bg, a, 0.34 * (1.0 - t))).find(|s| contrast(text, *s) >= 7.0).unwrap_or(bg);
        let on = if contrast(a, [0; 3]) >= contrast(a, [255; 3]) { [0; 3] } else { [255; 3] };
        Theme { accent: show(a), head: show(a), sel: show(sel), on_accent: show(on), ..self.clone() }
    }
}
pub fn builtin() -> Vec<Theme> { serde_json::from_str(include_str!("../../shared/themes.json")).expect("shared/themes.json") }
const COLOURS: [&str; 16] = ["bg", "panel", "raised", "hover", "line", "text", "muted", "faint", "accent", "on_accent", "sel", "key", "str", "num", "com", "head"];
/// A theme file. It names its colours and takes the rest from `base`, or from Dark or Light.
pub fn parse(json: &str, file: &str, known: &[Theme]) -> Result<Theme, String> {
    let v: serde_json::Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| format!("line {}: {}", e.line(), e.to_string().split(" at line").next().unwrap_or_default()))?;
    let o = v.as_object().ok_or("it should start with { and end with }")?;
    let word = |k: &str| match o.get(k) { None => Ok(None), Some(v) => v.as_str().map(|s| Some(s.trim())).ok_or(format!("\"{k}\" needs quotes around its value")) };
    let mode = word("mode")?;
    if let Some(m) = mode && !["light", "dark"].contains(&m) { return Err("\"mode\" is \"light\" or \"dark\"".into()); }
    let base = word("base")?.unwrap_or(if mode == Some("light") { "Light" } else { "Dark" });
    let mut t = known.iter().find(|t| t.name.eq_ignore_ascii_case(base)).cloned().ok_or(format!("there is no theme called \"{base}\" to start from"))?;
    t.name = word("name")?.filter(|n| !n.is_empty()).unwrap_or(file).chars().take(40).collect();
    if let Some(m) = mode { t.mode = m.into(); }
    for k in o.keys() {
        if ["name", "mode", "base"].contains(&k.as_str()) { continue; }
        if !COLOURS.contains(&k.as_str()) { return Err(format!("\"{k}\" isn't a colour tPad uses")); }
        let c = word(k)?.and_then(hex).ok_or(format!("\"{k}\" needs a colour such as \"#3B82F6\""))?;
        *t.colour(k) = show(c);
        if k == "accent" && !o.contains_key("on_accent") { t.on_accent = show(if contrast(c, [0; 3]) >= contrast(c, [255; 3]) { [0; 3] } else { [255; 3] }); }
    }
    Ok(t)
}
impl Theme {
    fn colour(&mut self, k: &str) -> &mut String {
        match k {
            "bg" => &mut self.bg, "panel" => &mut self.panel, "raised" => &mut self.raised, "hover" => &mut self.hover, "line" => &mut self.line,
            "text" => &mut self.text, "muted" => &mut self.muted, "faint" => &mut self.faint, "accent" => &mut self.accent, "on_accent" => &mut self.on_accent, "sel" => &mut self.sel,
            "key" => &mut self.key, "str" => &mut self.str, "num" => &mut self.num, "com" => &mut self.com, _ => &mut self.head,
        }
    }
    /// This theme as a file to edit, with every colour written out.
    pub fn file(&self, name: &str) -> String {
        let mut t = self.clone();
        let rows: Vec<String> = COLOURS.iter().map(|k| format!("  \"{k}\": \"{}\"", t.colour(k))).collect();
        format!("{{\n  \"name\": {},\n  \"mode\": \"{}\",\n{}\n}}\n", serde_json::Value::from(name), self.mode, rows.join(",\n"))
    }
}
/// Every theme: the built-in ones, then the files in `dir`. A file with the name and mode of a built-in theme replaces it.
/// Files that can't be used come back with the reason.
pub fn all(dir: &Path) -> (Vec<Theme>, Vec<(String, String)>) {
    let (mut v, mut bad) = (builtin(), vec![]);
    let mut files: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json"))).collect();
    files.sort();
    let known = v.clone();
    for p in files {
        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        match fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| parse(&s, &name, &known)) {
            Ok(t) => match v.iter_mut().find(|x| x.name == t.name && x.mode == t.mode) { Some(x) => *x = t, None => v.push(t) },
            Err(e) => bad.push((name, e)),
        }
    }
    (v, bad)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn contrast(a: &str, b: &str) -> f64 { super::contrast(hex(a).unwrap(), hex(b).unwrap()) }
    #[test] fn readable() {
        let t = builtin();
        assert_eq!((t.iter().filter(|t| t.dark()).count(), t.len()), (9, 13));
        for t in t {
            assert!(t.ok());
            for s in [&t.bg, &t.panel, &t.raised] {
                assert!(contrast(&t.text, s) >= 7.0, "{}", t.name);
                for c in [&t.muted, &t.faint] { assert!(contrast(c, s) >= 4.5, "{}", t.name); }
            }
            for c in [&t.key, &t.str, &t.num, &t.com, &t.head, &t.accent] { assert!(contrast(c, &t.bg) >= 4.5, "{}", t.name); }
        }
    }
    #[test] fn any_accent_stays_readable() {
        for t in builtin() {
            for a in ACCENTS.iter().map(|a| a.1).chain(["#000", "#FFFFFF", "#808080", "#FFFF00", "#0000FF"]) {
                let x = t.with_accent(hex(a).unwrap());
                assert!(x.ok());
                for g in [&x.bg, &x.panel, &x.raised] { assert!(contrast(&x.accent, g) >= 4.5, "{a} on {}", t.name); }
                assert!(contrast(&x.text, &x.sel) >= 4.5 && contrast(&x.on_accent, &x.accent) >= 4.5, "{a} on {}", t.name);
            }
        }
        assert_eq!((hex("38f"), hex("#3388FF"), hex("blue"), hex("#12345")), (Some([0x33, 0x88, 0xFF]), Some([0x33, 0x88, 0xFF]), None, None));
    }
    #[test] fn theme_files() {
        let k = builtin();
        let t = parse(r##"{"base": "grey", "accent": "#f80"}"##, "Mine", &k).unwrap();
        assert_eq!((t.name.as_str(), t.bg.as_str(), t.accent.as_str(), t.on_accent.as_str()), ("Mine", "#323232", "#FF8800", "#000000"));
        assert!(!parse(r#"{"mode": "light"}"#, "x", &k).unwrap().dark());
        for (json, why) in [("{\n\"bg\": }", "line 2"), (r##"{"bgg": "#fff"}"##, "bgg"), (r#"{"bg": "blue"}"#, "bg"), (r#"{"bg": 3}"#, "quotes"), (r#"{"base": "Nope"}"#, "Nope"), ("[]", "{"), (r#"{"mode": "dim"}"#, "mode")] {
            assert!(parse(json, "x", &k).unwrap_err().contains(why), "{json}");
        }
        for t in &k { assert_eq!(format!("{:?}", parse(&t.file(&t.name), "x", &k).unwrap()), format!("{t:?}")); }
    }
}
