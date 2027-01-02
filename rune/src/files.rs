//! Reading and writing files without changing what the user didn't change.
use std::{fs, io, path::Path};

#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Enc { #[default] Utf8, Utf8Bom, Utf16Le, Utf16Be }
impl Enc {
    pub const ALL: [Enc; 4] = [Enc::Utf8, Enc::Utf8Bom, Enc::Utf16Le, Enc::Utf16Be];
    pub fn label(self) -> &'static str { match self { Enc::Utf8 => "UTF-8", Enc::Utf8Bom => "UTF-8 BOM", Enc::Utf16Le => "UTF-16 LE", Enc::Utf16Be => "UTF-16 BE" } }
}
pub fn decode(b: &[u8]) -> Result<(String, Enc), &'static str> {
    const NO: &str = "tPad can only open text files in UTF-8 or UTF-16";
    let u16s = |b: &[u8], f: fn([u8; 2]) -> u16| -> Result<String, &'static str> {
        if b.len() % 2 != 0 { return Err(NO); }
        String::from_utf16(&b.chunks(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>()).map_err(|_| NO)
    };
    if let Some(r) = b.strip_prefix(b"\xFF\xFE") { return Ok((u16s(r, u16::from_le_bytes)?, Enc::Utf16Le)); }
    if let Some(r) = b.strip_prefix(b"\xFE\xFF") { return Ok((u16s(r, u16::from_be_bytes)?, Enc::Utf16Be)); }
    let (r, e) = b.strip_prefix(b"\xEF\xBB\xBF").map_or((b, Enc::Utf8), |r| (r, Enc::Utf8Bom));
    if r.contains(&0) { return Err(NO); }
    Ok((String::from_utf8(r.to_vec()).map_err(|_| NO)?, e))
}
pub fn encode(s: &str, e: Enc) -> Vec<u8> {
    match e {
        Enc::Utf8 => s.as_bytes().to_vec(),
        Enc::Utf8Bom => [b"\xEF\xBB\xBF", s.as_bytes()].concat(),
        Enc::Utf16Le => [0xFF, 0xFE].into_iter().chain(s.encode_utf16().flat_map(u16::to_le_bytes)).collect(),
        Enc::Utf16Be => [0xFE, 0xFF].into_iter().chain(s.encode_utf16().flat_map(u16::to_be_bytes)).collect(),
    }
}
/// How many bytes `s` takes as a file, without making the file.
pub fn size(s: &str, e: Enc, crlf: bool) -> usize {
    let ends = if crlf { s.bytes().filter(|b| *b == b'\n').count() } else { 0 };
    match e { Enc::Utf8 => s.len() + ends, Enc::Utf8Bom => 3 + s.len() + ends, Enc::Utf16Le | Enc::Utf16Be => 2 + 2 * (s.encode_utf16().count() + ends) }
}
/// A size in words, counted in 1024s like file managers on Windows do.
pub fn size_text(n: usize) -> String {
    match n { 1 => "1 byte".into(), 0..1024 => format!("{n} bytes"), 1024..1_048_576 => format!("{:.1} KB", n as f64 / 1024.0), _ => format!("{:.1} MB", n as f64 / 1_048_576.0) }
}
pub fn to_lf(s: &str) -> String { s.replace("\r\n", "\n") }
pub fn is_crlf(s: &str) -> bool { let c = s.matches("\r\n").count(); c > 0 && c * 2 >= s.matches('\n').count() }
/// `new` with the line endings of `old`. Lines before and after the edit keep their own ending,
/// edited lines take the file's usual one.
pub fn restore_eol(old: &str, new: &str, crlf: bool) -> String {
    if !old.contains("\r\n") && !crlf { return new.into(); }
    let split = |l: &str| -> (usize, bool) { if l.ends_with("\r\n") { (l.len() - 2, true) } else { (l.len() - usize::from(l.ends_with('\n')), false) } };
    let o: Vec<&str> = old.split_inclusive('\n').collect();
    let n: Vec<&str> = new.split_inclusive('\n').collect();
    let same = |a: &str, b: &str| a[..split(a).0] == b[..split(b).0] && a.ends_with('\n') == b.ends_with('\n');
    let head = o.iter().zip(&n).take_while(|(a, b)| same(a, b)).count();
    let tail = o[head..].iter().rev().zip(n[head..].iter().rev()).take_while(|(a, b)| same(a, b)).count();
    let mut out = String::with_capacity(new.len() + n.len());
    for (i, l) in n.iter().enumerate() {
        let own = if i < head { Some(o[i]) } else if i >= n.len() - tail { Some(o[o.len() - (n.len() - i)]) } else { None };
        match l.strip_suffix('\n') {
            Some(b) if own.map_or(crlf, |x| split(x).1) => { out.push_str(b); out.push_str("\r\n"); }
            _ => out.push_str(l),
        }
    }
    out
}
/// Writes beside the file, flushes, then renames over it: a failed save never leaves half a file.
pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    use io::Write;
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?.to_string_lossy().into_owned();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let r = (|| { let mut f = fs::File::create(&tmp)?; f.write_all(data)?;
        // The new file takes the old one's place, so it has to stay runnable, or private, as that was.
        #[cfg(unix)] if let Ok(m) = fs::metadata(&path) { f.set_permissions(m.permissions())?; }
        f.sync_all()?; drop(f); fs::rename(&tmp, &path) })();
    if r.is_err() { let _ = fs::remove_file(&tmp); }
    r
}
pub fn hash(b: &[u8]) -> u64 { b.iter().fold(0xcbf29ce484222325, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x100000001b3)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn encodings_round_trip() {
        for e in [Enc::Utf8, Enc::Utf8Bom, Enc::Utf16Le, Enc::Utf16Be] { assert_eq!(decode(&encode("a\r\nআ𝄞", e)).unwrap(), ("a\r\nআ𝄞".into(), e)); }
        assert!(decode(b"\x89PNG\0").is_err() && decode(b"caf\xe9").is_err());
    }
    #[test] fn endings_survive_an_edit() {
        let old = "a\r\nb\nc\r\nd\n";
        assert_eq!(restore_eol(old, &to_lf(old), true), old);
        assert_eq!(restore_eol(old, "a\nb\nNEW\nc\nd\n", true), "a\r\nb\nNEW\r\nc\r\nd\n");
        assert_eq!(restore_eol("x\n", "x\ny\n", false), "x\ny\n");
        assert_eq!(restore_eol("a\r\n", "a", true), "a");
    }
}
