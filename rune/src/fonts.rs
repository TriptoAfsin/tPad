//! The fonts installed in Windows.
use std::ffi::c_void;

#[repr(C)]
struct LogFont { size: [i32; 5], style: [u8; 8], face: [u16; 32] }
type Each = unsafe extern "system" fn(*const LogFont, *const c_void, u32, isize) -> i32;
#[link(name = "gdi32")]
unsafe extern "system" { fn EnumFontFamiliesExW(dc: isize, f: *const LogFont, each: Each, data: isize, flags: u32) -> i32; }
#[link(name = "user32")]
unsafe extern "system" { fn GetDC(w: isize) -> isize; fn ReleaseDC(w: isize, dc: isize) -> i32; }

unsafe extern "system" fn each(f: *const LogFont, _: *const c_void, _: u32, out: isize) -> i32 {
    // SAFETY: Windows passes a valid LOGFONTW, and `out` is the Vec that `installed` keeps alive for the call.
    let (f, out) = unsafe { (&*f, &mut *(out as *mut Vec<(bool, String)>)) };
    let n = f.face.iter().position(|c| *c == 0).unwrap_or(32);
    let name = String::from_utf16_lossy(&f.face[..n]);
    // Names starting with @ are the sideways versions for vertical writing. 2 is the symbol character set.
    if !name.starts_with('@') && f.style[3] != 2 { out.push((f.style[7] & 3 != 1, name)); }
    1
}
/// Family names, monospaced ones first, each group in order.
pub fn installed() -> Vec<String> {
    let mut v: Vec<(bool, String)> = vec![];
    let all = LogFont { size: [0; 5], style: [0, 0, 0, 1, 0, 0, 0, 0], face: [0; 32] };
    // SAFETY: `all` and `v` outlive the call, which runs `each` before it returns. The DC is released once.
    unsafe {
        let dc = GetDC(0);
        EnumFontFamiliesExW(dc, &all, each, &mut v as *mut _ as isize, 0);
        ReleaseDC(0, dc);
    }
    v.sort_by(|a, b| (a.0, a.1.to_lowercase()).cmp(&(b.0, b.1.to_lowercase())));
    v.dedup_by(|a, b| a.1 == b.1);
    v.into_iter().map(|x| x.1).collect()
}
#[cfg(test)]
#[test] fn lists_windows_fonts() {
    let v = installed();
    let at = |n: &str| v.iter().position(|f| f == n).unwrap_or_else(|| panic!("{n} missing"));
    assert!(at("Consolas") < at("Segoe UI"));
}
