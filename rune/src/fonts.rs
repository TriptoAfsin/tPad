//! The fonts installed on this computer.
#[cfg(windows)] #[path = "fonts_windows.rs"] mod sys;
#[cfg(not(windows))] #[path = "fonts_unix.rs"] mod sys;
pub use sys::installed;
