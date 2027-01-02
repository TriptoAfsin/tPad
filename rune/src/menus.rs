//! The menu bar. macOS shows it at the top of the screen, and Windows and Linux inside the window when it is switched on.
//! Both are made from the one list below.
use crate::{app::{App, Panel}, textops as t};
use rune::{AppHandle, El, MenuItem, Tx};
use rune_kit::{Kit, Menubar};
use std::cell::RefCell;

type Do = fn(&mut App, &mut Tx);
const LINE: (&str, &str, Do) = ("-", "", |_, _| {});
/// Undo, Cut and their neighbours, which macOS brings itself.
const BASICS: &[(&str, &str, Do)] = &[
    ("Undo", "Ctrl+Z", |s, tx| step(s, tx, |d| d.undo())),
    ("Redo", "Ctrl+Y", |s, tx| step(s, tx, |d| d.redo())), LINE,
    ("Cut", "Ctrl+X", |s, tx| s.cut(tx)),
    ("Copy", "Ctrl+C", |s, tx| { let x = s.cur().doc.selected().to_string(); if !x.is_empty() { tx.copy(x) } s.focus_editor(tx) }),
    ("Paste", "Ctrl+V", |s, tx| s.paste(tx)),
    ("Select all", "Ctrl+A", |s, tx| { let d = &mut s.cur_mut().doc; let n = d.text.len(); d.set_selection(0, n); s.focus_editor(tx) }), LINE];
const MENUS: &[(&str, &[(&str, &str, Do)])] = &[
    ("File", &[
        ("New note", "Ctrl+T", |s, tx| { s.new_note("", tx); }),
        ("Open\u{2026}", "Ctrl+O", |s, tx| s.open_dialog(tx)),
        ("All notes\u{2026}", "Ctrl+P", |s, tx| if s.panel != Some(Panel::History) { s.toggle_panel(Panel::History, tx) }), LINE,
        ("Save to file", "Ctrl+S", |s, tx| s.save(false, tx)),
        ("Save as\u{2026}", "Ctrl+Shift+S", |s, tx| s.save(true, tx)),
        ("Print\u{2026}", "", |s, tx| s.print(tx)), LINE,
        ("Close note", "Ctrl+W", |s, tx| s.close_ask(vec![s.active], tx)),
        ("Reopen closed note", "Ctrl+Shift+T", |s, tx| s.reopen(None, tx))]),
    ("Edit", &[
        ("Find\u{2026}", "Ctrl+F", |s, tx| s.open_find(false, tx)),
        ("Replace\u{2026}", "Ctrl+H", |s, tx| s.open_find(true, tx)),
        ("Go to line\u{2026}", "Ctrl+G", |s, tx| s.open_goto(tx)), LINE,
        ("Select next match", "Ctrl+J", |s, tx| { s.cur_mut().doc.add_next_occurrence(); s.focus_editor(tx) }),
        ("Comment lines", "Ctrl+/", |s, tx| { s.comment(tx); s.focus_editor(tx) }),
        ("Insert date and time", "F5", |s, tx| s.stamp(tx)),
        ("Format JSON", "Ctrl+Shift+J", |s, tx| s.apply(false, t::json_format, tx))]),
    ("View", &[
        ("Shelf", "Ctrl+Shift+E", |s, tx| { s.set.shelf ^= true; kept(s, tx) }),
        ("Split the window", "Ctrl+\\", |s, tx| s.split(tx)),
        ("Compare notes", "F8", |s, tx| s.compare_key(tx)), LINE,
        ("Compact", "", |s, tx| { s.set.compact ^= true; kept(s, tx) }),
        ("Word wrap", "Alt+Z", |s, tx| { s.set.wrap ^= true; kept(s, tx) }),
        ("Line numbers", "", |s, tx| { s.set.numbers ^= true; kept(s, tx) }), LINE,
        ("Always on top", "Ctrl+Shift+A", |s, tx| { s.set.on_top ^= true; kept(s, tx) }), LINE,
        ("Zoom in", "Ctrl+=", |s, tx| s.zoom(0.1, tx)),
        ("Zoom out", "Ctrl+-", |s, tx| s.zoom(-0.1, tx)),
        ("Actual size", "Ctrl+0", |s, tx| s.zoom(0.0, tx)), LINE,
        ("Full screen", "F11", |_, tx| tx.toggle_full_screen())]),
    ("Help", &[
        ("Keyboard shortcuts", "F1", |s, tx| show(s, Panel::Keys, tx)),
        ("Report a problem", "", |s, tx| crate::ui::visit(s, "/issues", tx))]),
];
fn show(s: &mut App, p: Panel, tx: &mut Tx) { if s.panel != Some(p) { s.toggle_panel(p, tx) } }
fn kept(s: &mut App, tx: &mut Tx) { s.mark_settings(tx); s.focus_editor(tx) }
/// Undo or redo, which only counts as a change when there was something to take back.
fn step(s: &mut App, tx: &mut Tx, f: fn(&mut rune::TextEdit)) {
    let d = &mut s.cur_mut().doc;
    let was = d.content_revision();
    f(d);
    if d.content_revision() != was { s.changed(tx) }
    s.focus_editor(tx)
}
fn about(s: &mut App, tx: &mut Tx) { show(s, Panel::About, tx) }
fn settings(s: &mut App, tx: &mut Tx) { show(s, Panel::Settings, tx) }

/// What is ticked, by name.
fn ticked(s: &App, name: &str) -> Option<bool> { Some(match name { "Shelf" => s.set.shelf, "Compact" => s.set.compact, "Word wrap" => s.set.wrap, "Line numbers" => s.set.numbers, "Always on top" => s.set.on_top, _ => return None }) }
type Shown = ([bool; 5], Vec<std::path::PathBuf>);
fn state(s: &App) -> Shown { ([s.set.shelf, s.set.compact, s.set.wrap, s.set.numbers, s.set.on_top], s.set.recent.clone()) }

fn items(s: Option<&App>, mac: bool) -> Vec<MenuItem<App>> {
    let mut all = vec![];
    for (menu, list) in MENUS {
        let basics = if *menu == "Edit" && !mac { BASICS } else { &[] };
        for (name, keys, f) in basics.iter().chain(list.iter()) {
            if name.starts_with("Print") && !crate::os::PRINTS { continue; }
            all.push(if *name == "-" { MenuItem::separator().menu(*menu) } else {
                let mut i = MenuItem::new(*name, *f).id(format!("{menu}-{name}")).menu(*menu);
                if let Some(on) = s.and_then(|s| ticked(s, name)) { i = i.checked(on); }
                keyed(i, keys, mac)
            });
            if name.starts_with("Open") && let Some(s) = s.filter(|s| !s.set.recent.is_empty()) {
                let files = s.recent().into_iter().enumerate().map(|(i, (name, p))| MenuItem::with_action(name, move |s: &mut App, tx| s.open_path(&p, tx)).id(format!("recent-{i}")));
                let clear = [MenuItem::separator(), MenuItem::new("Clear this list", |s: &mut App, tx| { s.set.recent.clear(); kept(s, tx) }).id("recent-clear")];
                all.push(MenuItem::submenu("Open recent", files.chain(clear)).id("recent").menu(*menu));
            }
        }
    }
    if mac {
        all.push(MenuItem::about("About tPad", about));
        all.push(keyed(MenuItem::new("Settings\u{2026}", settings), "Ctrl+,", true));
    } else {
        all.extend([MenuItem::separator().menu("File"), keyed(MenuItem::new("Settings\u{2026}", settings).menu("File"), "Ctrl+,", false), MenuItem::new("Exit", |_, tx| tx.close_window()).menu("File"),
            MenuItem::separator().menu("Help"), MenuItem::new("About tPad", about).menu("Help")]);
    }
    all
}
/// In the window the shortcut is only written beside the item: `App::key` already answers to it.
/// On a Mac the system writes it, and the key still comes to tPad first.
fn keyed(i: MenuItem<App>, keys: &str, mac: bool) -> MenuItem<App> {
    if keys.is_empty() { i } else if !mac { i.shortcut_hint(keys) } else { match mac_keys(keys).parse() { Ok(k) => i.key_equivalent(k), Err(_) => i } }
}
fn mac_keys(keys: &str) -> String { if keys == "Ctrl+H" { "super+shift+h".into() } else { keys.replace("Ctrl", "super") } }

/// A shortcut as Rune reads it, for this system or the others.
pub fn mac_keys_if(keys: &str, mac: bool) -> String { if mac { mac_keys(keys) } else { keys.into() } }
/// The bar inside the window.
pub fn bar(s: &App, k: &Kit, layer: &mut Vec<El>) -> El {
    Menubar::from_menu_items("menus", &items(Some(s), false), &s.bar, |s: &mut App| &mut s.bar).label("Menu bar").focus_return(format!("ed-{}", s.active)).build(k, layer)
}

thread_local! { static MAC: RefCell<Option<(AppHandle<App>, Option<Shown>)>> = const { RefCell::new(None) }; }
/// Puts the menus at the top of a Mac's screen. About, Hide and Quit, and Undo to Select All, are the system's own.
pub fn install(app: rune::App<App>) -> rune::App<App> {
    MAC.with(|m| *m.borrow_mut() = Some((app.handle(), None)));
    items(None, true).into_iter().fold(app.standard_menus(), |a, i| a.menu_item(i))
}
/// Keeps the Mac's ticks in step with the settings.
pub fn sync(s: &App) {
    MAC.with(|m| if let Some((app, last)) = &mut *m.borrow_mut() && !last.as_ref().is_some_and(|l| l.1 == s.set.recent && *l == state(s)) { *last = Some(state(s)); let _ = app.set_menu(items(Some(s), true)); })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A name or shortcut macOS can't use would leave its menus out without a word.
    #[test] fn every_menu_works_on_each_system() {
        for (_, list) in MENUS { for (name, keys, _) in *list { if !keys.is_empty() { assert!(mac_keys(keys).parse::<rune::Shortcut>().is_ok(), "{name}: {keys}"); } } }
        for k in crate::desk::HOTKEYS { for mac in [false, true] { assert!(mac_keys_if(k, mac).parse::<rune::Shortcut>().is_ok(), "{k}"); } }
        for mac in [false, true] {
            let ids: Vec<String> = items(None, mac).iter().filter(|i| !i.is_separator()).map(|i| i.item_id().to_string()).collect();
            let once: std::collections::HashSet<_> = ids.iter().collect();
            assert_eq!(ids.len(), once.len(), "{ids:?}");
            assert!(ids.iter().any(|i| i.contains("About")));
        }
    }
}
