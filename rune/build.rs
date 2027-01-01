//! Puts the icon and version details into tpad.exe.
fn main() {
    println!("cargo:rerun-if-changed=../assets/tpad.ico");
    winresource::WindowsResource::new().set_icon_with_id("../assets/tpad.ico", "1").set("ProductName", "tPad").set("FileDescription", "tPad").set("LegalCopyright", "MIT licence").compile().expect("the Windows SDK's rc.exe adds the icon");
}
