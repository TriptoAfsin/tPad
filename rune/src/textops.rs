//! Text tools behind the right-click menu and the editor keys. Pure functions: text in, text out.
use std::ops::Range;

fn words(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
            continue;
        }
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1);
        let hump = c.is_uppercase()
            && prev.is_some_and(|p| p.is_lowercase() || p.is_numeric() || (p.is_uppercase() && next.is_some_and(|n| n.is_lowercase())));
        if hump && !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
        cur.push(c);
    }
    if !cur.is_empty() { out.push(cur); }
    out
}
fn cap(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())
}
/// Applies `f` to each line's content, leaving indentation and line breaks alone.
fn per_line(s: &str, f: impl Fn(&str) -> String) -> String {
    s.split('\n').map(|l| { let b = l.trim_start(); format!("{}{}", &l[..l.len() - b.len()], f(b)) }).collect::<Vec<_>>().join("\n")
}
pub fn title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '’' {
            if start { out.extend(c.to_uppercase()); } else { out.extend(c.to_lowercase()); }
            start = false;
        } else { out.push(c); start = true; }
    }
    out
}
pub fn camel(s: &str) -> String {
    per_line(s, |l| words(l).iter().enumerate().map(|(i, w)| if i == 0 { w.to_lowercase() } else { cap(w) }).collect())
}
pub fn snake(s: &str) -> String { per_line(s, |l| words(l).iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("_")) }
pub fn kebab(s: &str) -> String { per_line(s, |l| words(l).iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("-")) }

/// Runs a line tool, keeping the trailing line break where it was.
fn lines(s: &str, f: impl FnOnce(Vec<&str>) -> Vec<String>) -> String {
    let (body, tail) = s.strip_suffix('\n').map_or((s, ""), |b| (b, "\n"));
    f(body.split('\n').collect()).join("\n") + tail
}
fn own(v: Vec<&str>) -> Vec<String> { v.into_iter().map(String::from).collect() }
pub fn sort(s: &str) -> String {
    lines(s, |mut v| { v.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b))); own(v) })
}
pub fn reverse(s: &str) -> String { lines(s, |mut v| { v.reverse(); own(v) }) }
pub fn dedupe(s: &str) -> String {
    lines(s, |v| { let mut seen = std::collections::HashSet::new(); own(v.into_iter().filter(|l| seen.insert(*l)).collect()) })
}
pub fn drop_blank(s: &str) -> String { lines(s, |v| own(v.into_iter().filter(|l| !l.trim().is_empty()).collect())) }
pub fn trim_ends(s: &str) -> String { lines(s, |v| v.into_iter().map(|l| l.trim_end().to_string()).collect()) }
pub fn join(s: &str) -> String {
    lines(s, |v| vec![v.into_iter().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")])
}

/// Re-spaces JSON without touching its tokens, so numbers, escapes and key order stay exactly as written.
fn respace(s: &str, pretty: bool) -> Result<String, String> {
    if let Err(e) = serde_json::from_str::<serde::de::IgnoredAny>(s) {
        let msg = e.to_string();
        let what = msg.split(" at line ").next().unwrap_or("it can't be read");
        return Err(format!("Not valid JSON: {what}, line {}, column {}", e.line(), e.column()));
    }
    let b = s.as_bytes();
    let (mut out, mut depth, mut i) = (String::with_capacity(s.len() * 2), 0usize, 0);
    let nl = |out: &mut String, d: usize| if pretty { out.push('\n'); for _ in 0..d { out.push_str("  "); } };
    while i < b.len() {
        match b[i] {
            b'"' => {
                let st = i;
                i += 1;
                while b[i] != b'"' { i += if b[i] == b'\\' { 2 } else { 1 }; }
                out.push_str(&s[st..=i]);
            }
            c @ (b'{' | b'[') => {
                out.push(c as char);
                let mut j = i + 1;
                while b[j].is_ascii_whitespace() { j += 1; }
                if b[j] == c + 2 { out.push(b[j] as char); i = j; } else { depth += 1; nl(&mut out, depth); }
            }
            c @ (b'}' | b']') => { depth -= 1; nl(&mut out, depth); out.push(c as char); }
            b',' => { out.push(','); nl(&mut out, depth); }
            b':' => out.push_str(if pretty { ": " } else { ":" }),
            c if c.is_ascii_whitespace() => {}
            c => out.push(c as char),
        }
        i += 1;
    }
    Ok(out)
}
pub fn json_format(s: &str) -> Result<String, String> { respace(s, true) }
pub fn json_minify(s: &str) -> Result<String, String> { respace(s, false) }

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn b64_encode(s: &str) -> String {
    s.as_bytes().chunks(3).flat_map(|c| {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        (0..4).map(move |i| if i <= c.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' })
    }).collect()
}
pub fn b64_decode(s: &str) -> Result<String, String> {
    let bad = || "Not valid Base64".to_string();
    let t: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let body = t.strip_suffix(b"==").or_else(|| t.strip_suffix(b"=")).unwrap_or(&t);
    if body.is_empty() || body.len() % 4 == 1 || (body.len() != t.len() && t.len() % 4 != 0) { return Err(bad()); }
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for &b in body {
        let b = match b { b'-' => b'+', b'_' => b'/', b => b };
        acc = acc << 6 | B64.iter().position(|&x| x == b).ok_or_else(bad)? as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; }
    }
    String::from_utf8(out).map_err(|_| "That Base64 holds binary data, not text".into())
}
pub fn url_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
pub fn url_decode(s: &str) -> Result<String, String> {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        if b[i] == b'%' {
            let h = b.get(i + 1..i + 3).filter(|h| h.iter().all(u8::is_ascii_hexdigit)).ok_or(format!("Not valid URL encoding: a lone % at character {}", s[..i].chars().count() + 1))?;
            out.push(u8::from_str_radix(std::str::from_utf8(h).unwrap(), 16).unwrap());
            i += 3;
        } else { out.push(b[i]); i += 1; }
    }
    String::from_utf8(out).map_err(|_| "That decodes to binary data, not text".into())
}

pub fn code_block(s: &str, lang: &str) -> String {
    let longest = s.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}{lang}\n{}\n{fence}", s.trim_end_matches('\n'))
}
pub fn one_line(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
pub fn json_string(s: &str) -> String { serde_json::to_string(s).unwrap() }

pub fn quote(s: &str) -> String { lines(s, |v| v.into_iter().map(|l| if l.is_empty() { ">".into() } else { format!("> {l}") }).collect()) }
pub fn checklist(s: &str) -> String {
    lines(s, |v| v.into_iter().map(|l| {
        let body = l.trim_start();
        let pad = &l[..l.len() - body.len()];
        if body.is_empty() || box_at(body).is_some() { return l.to_string(); }
        let body = marker(body).map_or(body, |m| &body[m.len..]);
        format!("{pad}- [ ] {body}")
    }).collect())
}
/// Wraps in `mark`, or unwraps if it is already wrapped. Spaces at the ends stay outside.
pub fn wrap(s: &str, mark: &str) -> String {
    let t = s.trim();
    if t.is_empty() { return s.into(); }
    let at = s.find(t).unwrap();
    let inner = match t.strip_prefix(mark).and_then(|x| x.strip_suffix(mark)) {
        Some(x) if !x.is_empty() && !(mark == "*" && x.starts_with('*') && !x.starts_with("**")) => x.to_string(),
        _ => format!("{mark}{t}{mark}"),
    };
    format!("{}{inner}{}", &s[..at], &s[at + t.len()..])
}

struct Marker { len: usize, next: String }
/// The list marker at the start of `body`, and the one the next item gets.
/// What the spelling check should leave alone: links, and words in a script with no dictionary here.
pub fn unspelled(s: &str, has: impl Fn(&[&str]) -> bool) -> Vec<Range<usize>> {
    let script = |c: char| -> &'static [&'static str] { match c as u32 {
        0x370..=0x3FF => &["el"], 0x400..=0x52F => &["ru", "uk", "bg", "sr", "mk", "be", "kk"], 0x530..=0x58F => &["hy"], 0x590..=0x5FF => &["he"], 0x600..=0x77F => &["ar", "fa", "ur"],
        0x900..=0x97F => &["hi", "mr", "ne", "kok"], 0x980..=0x9FF => &["bn", "as"], 0xA00..=0xA7F => &["pa"], 0xA80..=0xAFF => &["gu"], 0xB80..=0xBFF => &["ta"], 0xC00..=0xC7F => &["te"], 0xC80..=0xCFF => &["kn"], 0xD00..=0xD7F => &["ml"],
        _ => &["none"],
    } };
    let mut out = vec![];
    if s.is_ascii() && !s.contains("://") { return out; }
    let mut at = 0;
    for w in s.split_inclusive(char::is_whitespace) {
        let word = w.trim_end();
        let skip = word.contains("://") || (!word.is_ascii() && word.chars().find(|c| c.is_alphabetic() && *c as u32 > 0x36F && !(0x1E00..=0x1EFF).contains(&(*c as u32))).is_some_and(|c| !has(script(c))));
        if skip { out.push(at..at + word.len()); }
        at += w.len();
    }
    out
}
/// The part of a match's line worth showing in a list, and where the match sits in it.
pub fn snippet(s: &str, line: Range<usize>, hit: Range<usize>) -> (String, Range<usize>) {
    let snap = |mut i: usize| { while !s.is_char_boundary(i) { i -= 1; } i };
    let lead = line.start + (s[line.clone()].len() - s[line.clone()].trim_start().len()).min(hit.start - line.start);
    let from = if hit.start - lead > 30 { let i = snap(hit.start - 24); s[i..hit.start].find(' ').map_or(i, |x| i + x + 1) } else { lead };
    let end = snap(hit.end.min(line.end).max(hit.start));
    let to = snap((from + 160).clamp(end, line.end.max(end)));
    let dots = if from > lead { "\u{2026}" } else { "" };
    (format!("{dots}{}", s[from..to].trim_end_matches(['\r', '\n'])), dots.len() + hit.start - from..dots.len() + end - from)
}
fn marker(body: &str) -> Option<Marker> {
    if let Some(c) = body.chars().next().filter(|c| "-*+".contains(*c)) {
        if body[1..].starts_with(' ') {
            return Some(if box_at(body).is_some() { Marker { len: 6, next: format!("{c} [ ] ") } } else { Marker { len: 2, next: format!("{c} ") } });
        }
    }
    let d = body.bytes().take_while(u8::is_ascii_digit).count();
    let sep = body[d..].chars().next().filter(|c| ".)".contains(*c))?;
    let n: u64 = body[..d].parse().ok().filter(|_| d < 10)?;
    body[d + 1..].starts_with(' ').then(|| Marker { len: d + 2, next: format!("{}{sep} ", n + 1) })
}
/// Byte offset of the character inside a task's box, when `body` is a task.
fn box_at(body: &str) -> Option<usize> {
    let b = body.as_bytes();
    (b.len() >= 6 && b"-*+".contains(&b[0]) && &b[1..3] == b" [" && b" xX".contains(&b[3]) && &b[4..6] == b"] ").then_some(3)
}
pub fn line_range(s: &str, at: usize) -> Range<usize> {
    s[..at].rfind('\n').map_or(0, |i| i + 1)..s[at..].find('\n').map_or(s.len(), |i| at + i)
}
pub struct Edit { pub range: Range<usize>, pub with: String }
/// What Enter does inside a list: start the next item, or end the list on an empty one.
pub fn list_enter(s: &str, caret: usize) -> Option<Edit> {
    let r = line_range(s, caret);
    let line = &s[r.clone()];
    let body = line.trim_start();
    let pad = line.len() - body.len();
    let m = marker(body)?;
    if caret < r.start + pad + m.len { return None; }
    if body[m.len..].trim().is_empty() { return Some(Edit { range: r, with: String::new() }); }
    Some(Edit { range: caret..caret, with: format!("\n{}{}", &line[..pad], m.next) })
}
/// Ticks or unticks the task on the caret's line, or makes the line a task.
pub fn toggle_task(s: &str, caret: usize) -> Edit {
    let r = line_range(s, caret);
    let line = &s[r.clone()];
    let pad = line.len() - line.trim_start().len();
    match box_at(&line[pad..]) {
        Some(i) => {
            let at = r.start + pad + i;
            Edit { range: at..at + 1, with: if s.as_bytes()[at] == b' ' { "x" } else { " " }.into() }
        }
        None => Edit { with: checklist(line), range: r },
    }
}
/// The whole lines a selection touches. A selection ending at a line's start doesn't take that line.
pub fn line_block(s: &str, sel: Range<usize>) -> Range<usize> {
    let end = if sel.end > sel.start && s[..sel.end].ends_with('\n') { sel.end - 1 } else { sel.end };
    line_range(s, sel.start).start..line_range(s, end).end
}
/// Moves the selected lines one line up or down. Returns the edit and how far the text moved.
pub fn move_lines(s: &str, sel: Range<usize>, up: bool) -> Option<(Edit, isize)> {
    let b = line_block(s, sel);
    if up {
        let p = line_range(s, b.start.checked_sub(1)?);
        Some((Edit { with: format!("{}\n{}", &s[b.clone()], &s[p.clone()]), range: p.start..b.end }, -(p.len() as isize + 1)))
    } else {
        if b.end == s.len() { return None; }
        let n = line_range(s, b.end + 1);
        Some((Edit { with: format!("{}\n{}", &s[n.clone()], &s[b.clone()]), range: b.start..n.end }, n.len() as isize + 1))
    }
}

pub fn find(s: &str, q: &str, case: bool, word: bool) -> Vec<Range<usize>> {
    if q.is_empty() { return vec![]; }
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let keep = |r: &Range<usize>| !word
        || !(s[..r.start].chars().next_back().is_some_and(is_word) && q.chars().next().is_some_and(is_word))
            && !(s[r.end..].chars().next().is_some_and(is_word) && q.chars().next_back().is_some_and(is_word));
    if case { return s.match_indices(q).map(|(i, m)| i..i + m.len()).filter(keep).collect(); }
    if s.is_ascii() && q.is_ascii() {
        let (l, q) = (s.to_ascii_lowercase(), q.to_ascii_lowercase());
        return l.match_indices(&q).map(|(i, m)| i..i + m.len()).filter(keep).collect();
    }
    // Lower-casing can change a character's length, so remember where each lowered byte came from.
    let (mut l, mut from) = (String::with_capacity(s.len()), Vec::with_capacity(s.len() + 1));
    for (i, c) in s.char_indices() { for d in c.to_lowercase() { l.push(d); from.resize(l.len(), i); } }
    from.push(s.len());
    let q = q.to_lowercase();
    l.match_indices(&q).map(|(i, m)| {
        let last = from[i + m.len() - 1];
        from[i]..last + s[last..].chars().next().map_or(0, char::len_utf8)
    }).filter(keep).collect()
}
/// The pattern someone typed into Find. `^` and `$` are the ends of a line.
pub fn pattern(q: &str, case: bool, word: bool) -> Option<regex::Regex> {
    let q = if word { format!(r"\b(?:{q})\b") } else { q.into() };
    regex::RegexBuilder::new(&q).case_insensitive(!case).multi_line(true).size_limit(4 << 20).build().ok()
}
/// Where a pattern matches. Matches of nothing, as `x*` has everywhere, are left out.
pub fn find_pattern(s: &str, re: &regex::Regex) -> Vec<Range<usize>> { re.find_iter(s).map(|m| m.range()).filter(|r| !r.is_empty()).collect() }
/// What a match is replaced with: `$1` is its first group, and `\n` and `\t` are a new line and a tab.
pub fn fill(re: &regex::Regex, s: &str, hit: &Range<usize>, with: &str) -> String {
    let Some(c) = re.captures_at(s, hit.start).filter(|c| c.get(0).is_some_and(|m| m.range() == *hit)) else { return s[hit.clone()].into() };
    let (mut out, mut w) = (String::new(), with.chars().peekable());
    while let Some(x) = w.next() {
        match (x, w.peek().copied()) {
            ('\\', Some('n')) => { w.next(); out.push('\n') }
            ('\\', Some('t')) => { w.next(); out.push('\t') }
            ('\\', Some(y @ ('\\' | '$'))) => { w.next(); out.push(y) }
            ('$', Some(d)) if d.is_ascii_digit() => { w.next(); out.push_str(c.get(d as usize - '0' as usize).map_or("", |m| m.as_str())) }
            _ => out.push(x),
        }
    }
    out
}
/// Puts comment marks on lines, or takes them off when every line has them. They line up at the smallest indent.
pub fn toggle_comment(s: &str, open: &str, close: &str) -> String {
    let full = |l: &&str| !l.trim().is_empty();
    let pad = |l: &str| l.len() - l.trim_start().len();
    let off = s.lines().filter(full).count() > 0 && s.lines().filter(full).all(|l| l.trim().starts_with(open) && l.trim_end().ends_with(close));
    let at = s.lines().filter(full).map(pad).min().unwrap_or(0);
    s.split('\n').map(|l| {
        if l.trim().is_empty() { return l.to_string(); }
        if !off { return if close.is_empty() { format!("{}{open} {}", &l[..at], &l[at..]) } else { format!("{}{open} {} {close}", &l[..at], &l[at..]) }; }
        let (space, rest) = l.split_at(pad(l));
        let rest = rest.strip_prefix(open).unwrap_or(rest);
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        let rest = if close.is_empty() { rest } else { let r = rest.trim_end(); let r = r.strip_suffix(close).unwrap_or(r); r.strip_suffix(' ').unwrap_or(r) };
        format!("{space}{rest}")
    }).collect::<Vec<_>>().join("\n")
}
pub fn count_words(s: &str) -> usize { s.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count() }

/// The web or mail link around `at`. Nothing else counts as a link, so nothing else can be opened.
pub fn link_at(s: &str, at: usize) -> Option<Range<usize>> {
    let stop = |c: char| c.is_whitespace() || "<>\"'`|".contains(c);
    let st = s[..at].rfind(stop).map_or(0, |i| i + s[i..].chars().next().unwrap().len_utf8());
    let en = s[at..].find(stop).map_or(s.len(), |i| at + i);
    let low = s[st..en].to_ascii_lowercase();
    let st = st + ["https://", "http://", "mailto:"].iter().filter_map(|p| low.find(p)).min()?;
    let mut link = &s[st..en];
    loop {
        let t = link.trim_end_matches(['.', ',', ';', ':', '!', '?', ']', '*', '_']);
        let t = if t.ends_with(')') && t.matches(')').count() > t.matches('(').count() { &t[..t.len() - 1] } else { t };
        if t.len() == link.len() { break; }
        link = t;
    }
    (st <= at && at <= st + link.len() && link.len() > 8).then(|| st..st + link.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cases() {
        assert_eq!(camel("user first-name"), "userFirstName");
        assert_eq!(snake("parseHTTPResponse v2"), "parse_http_response_v2");
        assert_eq!(kebab("  Hello World\nFooBar"), "  hello-world\nfoo-bar");
        assert_eq!(title("don't STOP"), "Don't Stop");
    }
    #[test] fn line_tools() {
        assert_eq!(sort("b\na\nB\n"), "a\nB\nb\n");
        assert_eq!(dedupe("a\nb\na"), "a\nb");
        assert_eq!(join("a \n\n b"), "a b");
        assert_eq!(reverse("1\n2\n3\n"), "3\n2\n1\n");
    }
    #[test] fn json_keeps_tokens() {
        let s = r#"{"n":1.10,"big":12345678901234567890123,"a":[],"n":"\u00e9 : , {","o":{ }}"#;
        let f = json_format(s).unwrap();
        assert!(f.contains("\"n\": 1.10") && f.contains("12345678901234567890123") && f.contains("\"a\": []") && f.contains(r"\u00e9 : , {"));
        assert_eq!(json_minify(&f).unwrap(), r#"{"n":1.10,"big":12345678901234567890123,"a":[],"n":"\u00e9 : , {","o":{}}"#);
        assert!(json_format("{\"a\":}").unwrap_err().contains("line 1, column 6"));
        assert!(json_format("").is_err());
        assert_eq!(json_format("\"বাংলা\"").unwrap(), "\"বাংলা\"");
    }
    #[test] fn codecs() {
        for s in ["", "f", "fo", "foo", "আমি ✓"] {
            if !s.is_empty() { assert_eq!(b64_decode(&b64_encode(s)).unwrap(), s); }
            assert_eq!(url_decode(&url_encode(s)).unwrap(), s);
        }
        assert_eq!(b64_encode("fo"), "Zm8=");
        assert!(b64_decode("a*b=").is_err() && b64_decode("/////w==").is_err() && url_decode("50% off").is_err());
    }
    #[test] fn lists() {
        let go = |s: &str| list_enter(s, s.len()).map(|e| format!("{}{}", &s[..e.range.start], e.with));
        assert_eq!(go("- a").unwrap(), "- a\n- ");
        assert_eq!(go("  9. a").unwrap(), "  9. a\n  10. ");
        assert_eq!(go("- [x] a").unwrap(), "- [x] a\n- [ ] ");
        assert_eq!(go("x\n- ").unwrap(), "x\n");
        assert!(go("plain").is_none() && go("-5 degrees").is_none());
        assert!(list_enter("- a", 0).is_none());
        let e = toggle_task("- [ ] a", 7);
        assert_eq!((e.range, e.with.as_str()), (3..4, "x"));
        assert_eq!(toggle_task("1. a", 4).with, "- [ ] a");
    }
    #[test] fn moving() {
        let (e, d) = move_lines("a\nbb\nc", 2..4, true).unwrap();
        assert_eq!((e.range, e.with.as_str(), d), (0..4, "bb\na", -2));
        let (e, d) = move_lines("a\nbb\nc", 0..0, false).unwrap();
        assert_eq!((e.range, e.with.as_str(), d), (0..4, "bb\na", 3));
        assert!(move_lines("a\nb", 0..0, true).is_none() && move_lines("a\nb", 2..2, false).is_none());
    }
    #[test] fn finding() {
        assert_eq!(find("Cat cat concat", "cat", false, true).len(), 2);
        assert_eq!(find("Cat cat", "Cat", true, false), vec![0..3]);
        assert_eq!(find("İx X", "x", false, false), vec![2..3, 4..5]);
        assert_eq!(find("আমি আমি", "আমি", false, false).len(), 2);
    }
    #[test] fn links() {
        let s = "see (https://a.dev/x_(y)). file:///c:/x.exe ms-settings:a";
        assert_eq!(&s[link_at(s, 10).unwrap()], "https://a.dev/x_(y)");
        assert!(link_at(s, 32).is_none() && link_at(s, 50).is_none());
    }
    #[test] fn wraps() {
        assert_eq!(wrap(" a ", "**"), " **a** ");
        assert_eq!(wrap("**a**", "**"), "a");
        assert_eq!(wrap("**a**", "*"), "***a***");
        assert_eq!(code_block("a```b", "md"), "````md\na```b\n````");
    }
    #[test] fn spelling_leaves_other_scripts_and_links() {
        let s = "helo \u{9ae}\u{9bf}\u{99f}\u{9bf} caf\u{e9} https://a.b x";
        let r: Vec<_> = unspelled(s, |_| false).into_iter().map(|r| &s[r]).collect();
        assert_eq!(r, ["\u{9ae}\u{9bf}\u{99f}\u{9bf}", "https://a.b"]);
        assert_eq!(unspelled(s, |l| l.contains(&"bn")).len(), 1);
    }
    #[test] fn patterns_find_and_fill() {
        let re = pattern(r"(\w+)@(\w+)", false, false).unwrap();
        let s = "ann@home, বাংলা@office";
        let h = find_pattern(s, &re);
        assert_eq!(h.len(), 2);
        assert_eq!(fill(&re, s, &h[0], r"$2:$1\n"), "home:ann\n");
        assert_eq!(fill(&re, s, &h[1], r"$2x \$1"), "officex $1");
        assert!(pattern("(", false, false).is_none());
        assert!(find_pattern("abc", &pattern("x*", false, false).unwrap()).is_empty());
        assert_eq!(find_pattern("a\nb\nab", &pattern("^a$", false, false).unwrap()), [0..1]);
        assert_eq!(find_pattern("cat category", &pattern("cat|dog", false, true).unwrap()), [0..3]);
    }
    #[test] fn comments_go_on_and_come_off() {
        let s = "  a\n\n    b";
        assert_eq!(toggle_comment(s, "//", ""), "  // a\n\n  //   b");
        assert_eq!(toggle_comment("  // a\n\n  //   b", "//", ""), s);
        assert_eq!(toggle_comment("#a\nb", "#", ""), "# #a\n# b", "one without a mark: all get one");
        assert_eq!(toggle_comment("<p>", "<!--", "-->"), "<!-- <p> -->");
        assert_eq!(toggle_comment("<!-- <p> -->", "<!--", "-->"), "<p>");
    }
}
