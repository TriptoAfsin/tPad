//! Puts the icon and version details into tpad.exe.
fn main() {
    println!("cargo:rerun-if-changed=../assets/tpad.ico");
    println!("cargo:rerun-if-changed=../assets/types");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let mut r = winresource::WindowsResource::new();
    // One for each kind in assoc.rs, in the same order.
    for (i, name) in ["text", "markdown", "json", "config", "log", "table", "code"].iter().enumerate() { r.set_icon_with_id(&format!("../assets/types/{name}.ico"), &(101 + i).to_string()); }
    r.set_icon_with_id("../assets/tpad.ico", "1").set("ProductName", "tPad").set("FileDescription", "tPad").set("LegalCopyright", "MIT licence").compile().expect("the Windows SDK's rc.exe adds the icon");
}
