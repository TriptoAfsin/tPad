//! Which language a note is in, and colours for the formats Rune's highlighter leaves plain.
/// (id, label, name Rune's highlighter knows it by)
pub const LANGS: &[(&str, &str, Option<&str>)] = &[
    ("text", "Plain text", None), ("markdown", "Markdown", Some("markdown")), ("json", "JSON", Some("json")), ("yaml", "YAML", Some("yaml")),
    ("toml", "TOML", Some("toml")), ("ini", "INI", Some("ini")), ("env", ".env", Some("ini")), ("xml", "XML", Some("xml")), ("html", "HTML", Some("html")),
    ("css", "CSS", Some("css")), ("sh", "Shell", Some("bash")), ("powershell", "PowerShell", Some("powershell")), ("sql", "SQL", Some("sql")),
    ("js", "JavaScript", Some("javascript")), ("ts", "TypeScript", Some("typescript")), ("python", "Python", Some("python")), ("rust", "Rust", Some("rust")),
];
pub fn label(id: &str) -> &'static str { LANGS.iter().find(|l| l.0 == id).map_or("Plain text", |l| l.1) }
pub fn highlighter(id: &str) -> Option<&'static str> { LANGS.iter().find(|l| l.0 == id).and_then(|l| l.2) }
pub fn from_name(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    if n == ".env" || n.starts_with(".env.") || n.ends_with(".env") { return Some("env"); }
    Some(match n.rsplit('.').next()? {
        "md" | "markdown" => "markdown", "json" | "jsonc" | "webmanifest" => "json", "yml" | "yaml" => "yaml", "toml" | "lock" => "toml",
        "ini" | "cfg" | "conf" | "editorconfig" | "gitconfig" | "properties" => "ini", "xml" | "svg" | "csproj" | "xaml" | "config" => "xml",
        "html" | "htm" => "html", "css" | "scss" => "css", "sh" | "bash" | "zsh" | "bashrc" => "sh", "ps1" | "psm1" => "powershell", "sql" => "sql",
        "js" | "mjs" | "cjs" | "jsx" => "js", "ts" | "tsx" => "ts", "py" => "python", "rs" => "rust", "txt" | "log" => "text", _ => return None,
    })
}
/// What marks a comment, before and after. None where the format has no comments.
pub fn comment(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id { "js" | "ts" | "rust" => ("//", ""), "yaml" | "toml" | "env" | "sh" | "powershell" | "python" => ("#", ""), "ini" => (";", ""), "sql" => ("--", ""), "css" => ("/*", "*/"), "html" | "xml" | "markdown" => ("<!--", "-->"), _ => return None })
}
/// The usual file ending for a language.
pub fn ending(id: &str) -> &'static str { match id { "markdown" => "md", "env" | "ini" => "ini", "python" => "py", "rust" => "rs", "powershell" => "ps1", "text" => "txt", _ => LANGS.iter().find(|l| l.0 == id).map_or("txt", |l| l.0) } }
/// A careful guess from pasted text. Returns nothing unless the text gives itself away.
pub fn guess(s: &str) -> Option<&'static str> {
    let s: &str = &s[..s.char_indices().nth(4000).map_or(s.len(), |(i, _)| i)];
    let t = s.trim_start();
    let ls: Vec<&str> = s.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect();
    let n = ls.len();
    let count = |f: &dyn Fn(&str) -> bool| ls.iter().filter(|l| f(l)).count();
    let first = ls.first().copied().unwrap_or("").trim();
    if first.starts_with("#!") { return Some(if first.contains("python") { "python" } else { "sh" }); }
    if (t.starts_with('{') && t[1..].trim_start().starts_with(['"', '}'])) || (t.starts_with('[') && t[1..].trim_start().starts_with(['{', '"', '['])) { return Some("json"); }
    if t.starts_with("<?xml") { return Some("xml"); }
    let low = t.get(..15).unwrap_or(t).to_ascii_lowercase();
    if low.starts_with("<!doctype html") || low.starts_with("<html") { return Some("html"); }
    let env = |l: &str| l.split_once('=').is_some_and(|(k, _)| k.len() > 1 && k.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'));
    if count(&|l| env(l)) >= 1 && count(&|l| env(l) || l.starts_with('#')) == n { return Some("env"); }
    if count(&|l| l.starts_with('[') && l.ends_with(']')) >= 1 && count(&|l| l.contains(" = ")) >= 1 { return Some("toml"); }
    let up = first.to_ascii_uppercase();
    if ["SELECT ", "INSERT INTO ", "CREATE TABLE ", "UPDATE ", "ALTER TABLE "].iter().any(|k| up.starts_with(k)) && s.contains(['*', '(', ';', '=']) { return Some("sql"); }
    if count(&|l| ["fn ", "pub fn ", "use ", "impl ", "pub struct "].iter().any(|k| l.trim_start().starts_with(k)) && l.ends_with(['{', ';', '}'])) >= 1 && s.contains("fn ") { return Some("rust"); }
    if count(&|l| (l.trim_start().starts_with("def ") || l.trim_start().starts_with("class ")) && l.ends_with(':')) >= 1 { return Some("python"); }
    if count(&|l| ["const ", "let ", "import ", "export ", "function "].iter().any(|k| l.starts_with(k)) && (l.ends_with([';', '{', ')', ',']) || l.contains(" from "))) >= 1 { return Some("js"); }
    if count(&|l| { let b = l.trim_start_matches('#'); (b.len() < l.len() && b.starts_with(' ')) || l.starts_with("```") || l.trim_start().starts_with("- [") }) >= 1 { return Some("markdown"); }
    if n >= 2 && count(&|l| { let b = l.trim_start(); b.starts_with("- ") || b.split_once(':').is_some_and(|(k, v)| !k.is_empty() && !k.contains(' ') && (v.is_empty() || v.starts_with(' '))) }) == n && s.contains(':') { return Some("yaml"); }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn guesses() {
        for (s, l) in [("{\"a\":1}", Some("json")), ("API_KEY=x\n# c\nB_2=y", Some("env")), ("# Title\ntext", Some("markdown")), ("a: 1\nb:\n  - c", Some("yaml")), ("[pkg]\nname = \"x\"", Some("toml")),
            ("SELECT * FROM t;", Some("sql")), ("pub fn a() {\n}", Some("rust")), ("def a():\n  pass", Some("python")), ("#!/bin/sh\nls", Some("sh")), ("Call Nadia at 5\nbuy rice", None), ("Select a good one", None), ("[x] not json", None)] {
            assert_eq!(guess(s), l, "{s}");
        }
        assert_eq!((from_name(".env.local"), from_name("A.YML"), from_name("x.bin")), (Some("env"), Some("yaml"), None));
    }
}
