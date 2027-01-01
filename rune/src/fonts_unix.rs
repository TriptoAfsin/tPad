/// Family names, monospaced ones first, each group in order.
pub fn installed() -> Vec<String> {
    let mut v = families();
    v.sort_by_key(|(wide, name)| (*wide, name.to_lowercase()));
    v.dedup_by(|a, b| a.1 == b.1);
    v.into_iter().map(|x| x.1).collect()
}
/// Asks fontconfig, which every Linux desktop has. Spacing 90 and up means every letter is as wide as the next.
#[cfg(not(any(windows, target_os = "macos")))]
fn families() -> Vec<(bool, String)> {
    let Ok(out) = std::process::Command::new("fc-list").args(["--format", "%{family[0]}\t%{spacing}\n"]).output() else { return vec![(false, crate::os::FONT.into())] };
    String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| {
        let (name, spacing) = l.split_once('\t')?;
        (!name.is_empty() && !name.starts_with('.')).then(|| (spacing.parse::<u32>().unwrap_or(0) < 90, name.to_string()))
    }).collect()
}
#[cfg(target_os = "macos")]
fn families() -> Vec<(bool, String)> {
    use std::ffi::{CStr, c_char, c_void};
    type Ref = *const c_void;
    #[link(name = "CoreText", kind = "framework")]
    unsafe extern "C" { fn CTFontManagerCopyAvailableFontFamilyNames() -> Ref; fn CTFontCreateWithName(name: Ref, size: f64, m: Ref) -> Ref; fn CTFontGetSymbolicTraits(f: Ref) -> u32; }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" { fn CFArrayGetCount(a: Ref) -> isize; fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref; fn CFStringGetCString(s: Ref, to: *mut c_char, room: isize, encoding: u32) -> u8; fn CFRelease(r: Ref); }
    const UTF8: u32 = 0x0800_0100;
    const MONOSPACED: u32 = 1 << 10;
    let mut v = vec![];
    // SAFETY: the array and each font are released once, after their last use. The names belong to the array.
    unsafe {
        let all = CTFontManagerCopyAvailableFontFamilyNames();
        if all.is_null() { return v; }
        for i in 0..CFArrayGetCount(all) {
            let name = CFArrayGetValueAtIndex(all, i);
            let mut b = [0 as c_char; 256];
            if CFStringGetCString(name, b.as_mut_ptr(), b.len() as isize, UTF8) == 0 { continue; }
            let text = CStr::from_ptr(b.as_ptr()).to_string_lossy().into_owned();
            // A dot marks the system's private fonts.
            if text.starts_with('.') { continue; }
            let f = CTFontCreateWithName(name, 12.0, std::ptr::null());
            if f.is_null() { continue; }
            v.push((CTFontGetSymbolicTraits(f) & MONOSPACED == 0, text));
            CFRelease(f);
        }
        CFRelease(all);
    }
    v
}
#[cfg(test)]
#[test] fn lists_fonts() {
    let v = installed();
    if crate::os::MAC {
        let at = |n: &str| v.iter().position(|f| f == n).unwrap_or_else(|| panic!("{n} missing"));
        assert!(at("Menlo") < at("Helvetica"));
    }
    assert!(!v.is_empty());
}
