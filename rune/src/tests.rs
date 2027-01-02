//! Drives the real window tree headlessly: presses, keys, and what ends up on disk.
use crate::icons as ic;
use crate::{app::{Answer, App, Group, MenuKind, Panel}, store::{self, Ask, Mode, Store}, ui};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use std::path::PathBuf;

fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("tpad-ui-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); d }
/// Most tests close tabs without being asked. Those about the question use `asking`.
fn start(d: &std::path::Path, files: Vec<PathBuf>) -> Runtime<App> { let mut rt = asking(d, files); rt.state.set.ask = Ask::Never; rt }
fn asking(d: &std::path::Path, files: Vec<PathBuf>) -> Runtime<App> {
    let mut rt = Runtime::new(App::new(Store::at(d), files), ui::view, (900.0, 600.0), Env { system_dark: false, scale: 1.0 });
    rt.poll = Some(|s, t, tx| s.poll(t, tx));
    rt.on_key = Some(|s, e, tx| s.key(e, tx));
    run(&mut rt, 30);
    rt
}
/// Waits for something outside tPad, ten seconds at most. The test then checks it as usual.
fn patiently(mut done: impl FnMut() -> bool) { for _ in 0..200 { if done() { return; } std::thread::sleep(std::time::Duration::from_millis(50)); } }
fn run(rt: &mut Runtime<App>, n: usize) { for _ in 0..n { rt.frame(1.0 / 60.0); } }
fn press(rt: &mut Runtime<App>, key: Key, mods: Mods) { rt.key(KeyEvent { key, mods }); run(rt, 2); }
fn ctrl() -> Mods { Mods { cmd: true, ctrl: !crate::os::MAC, logo: crate::os::MAC, ..Mods::default() } }
fn typed(rt: &mut Runtime<App>, s: &str) { for c in s.chars() { if c == '\n' { press(rt, Key::Enter, Mods::default()) } else { press(rt, Key::Text(c.to_string()), Mods::default()) } } }
fn body(rt: &Runtime<App>) -> String { rt.state.cur().doc.text.to_string() }

#[test] fn type_close_reopen_and_restart() {
    let d = dir("life");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "- আমি\nmilk\n\nend");
    assert_eq!(body(&rt), "- আমি\n- milk\nend");
    run(&mut rt, 60);
    press(&mut rt, Key::Command('t'), ctrl());
    typed(&mut rt, "second");
    assert_eq!(rt.state.live().count(), 2);
    press(&mut rt, Key::Command('w'), ctrl());
    run(&mut rt, 20);
    assert_eq!((rt.state.notes.len(), rt.state.closed.len()), (1, 1));
    press(&mut rt, Key::Command('t'), Mods { shift: true, ..ctrl() });
    assert_eq!(body(&rt), "second");
    rt.state.finish();
    let rt = start(&d, vec![]);
    assert_eq!((rt.state.notes.len(), body(&rt).as_str()), (2, "second"));
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn saved_within_a_second_without_closing() {
    let d = dir("crash");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "keep");
    run(&mut rt, 60);
    let id = rt.state.active;
    // tPad has had its second and gets no more. Only the disk may still be busy: a test machine's can be slow.
    patiently(|| Store::at(&d).text(id).is_ok());
    assert_eq!(Store::at(&d).text(id).unwrap(), "keep");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn private_notes_never_reach_the_disk() {
    let d = dir("temp");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "secret");
    run(&mut rt, 60);
    let id = rt.state.active;
    rt.state.finish();
    assert!(d.join(format!("notes/{id}.txt")).exists());
    let i = rt.state.ix(id).unwrap();
    rt.state.notes[i].temp = true;
    rt.state.notes[i].meta.pinned = false;
    typed(&mut rt, "!");
    press(&mut rt, Key::Command('w'), ctrl());
    rt.state.finish();
    assert!(!d.join(format!("notes/{id}.txt")).exists() && !std::fs::read_to_string(d.join("index.json")).unwrap().contains("secret"));
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn tabs_share_one_width_and_animate() {
    let d = dir("tabs");
    let mut rt = start(&d, vec![]);
    let width = |rt: &Runtime<App>, id: u64| rt.presented(&format!("tab-{id}")).unwrap().0[2];
    let first = rt.state.active;
    let full = width(&rt, first);
    press(&mut rt, Key::Command('t'), ctrl());
    typed(&mut rt, "a much longer title than the other tab has");
    let second = rt.state.active;
    run(&mut rt, 30);
    assert_eq!((width(&rt, first), width(&rt, second)), (full, full));
    press(&mut rt, Key::Command('w'), ctrl());
    run(&mut rt, 2);
    let mid = width(&rt, second);
    assert!(mid > 0.0 && mid < full, "shrinking: {mid} of {full}");
    run(&mut rt, 20);
    run(&mut rt, 10);
    assert!(rt.presented(&format!("tab-{second}")).is_none());
    for _ in 0..20 { press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "x"); }
    run(&mut rt, 30);
    let w: Vec<f32> = rt.state.live().map(|n| width(&rt, n.meta.id)).collect();
    assert!(w.iter().all(|x| (x - w[0]).abs() < 0.01) && w[0] < full, "{w:?}");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn find_replace_and_undo() {
    let d = dir("find");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "cat Cat dog");
    press(&mut rt, Key::Command('h'), ctrl());
    run(&mut rt, 10);
    typed(&mut rt, "cat");
    assert_eq!((rt.state.find.q.text.to_string().as_str(), rt.state.find.hits.len()), ("cat", 2));
    rt.state.find.with = rune::TextEdit::new("cow");
    run(&mut rt, 2);
    rt.click_by_role("button", "Replace all"); run(&mut rt, 2);
    assert_eq!(body(&rt), "cow cow dog");
    press(&mut rt, Key::Escape, Mods::default());
    run(&mut rt, 10);
    press(&mut rt, Key::Command('z'), ctrl());
    assert_eq!(body(&rt), "cat Cat dog");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn files_keep_endings_and_are_not_overwritten() {
    let d = dir("files");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.env");
    std::fs::write(&f, "\u{feff}A=1\r\nB=2\r\n").unwrap();
    let mut rt = start(&d.join("home"), vec![f.clone()]);
    assert_eq!((rt.state.notes.len(), body(&rt).as_str(), rt.state.cur().lang()), (1, "A=1\nB=2\n", "env"));
    rt.state.cur_mut().doc.set_caret(8);
    typed(&mut rt, "C=3\n");
    press(&mut rt, Key::Command('s'), ctrl());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "\u{feff}A=1\r\nB=2\r\nC=3\r\n");
    typed(&mut rt, "D");
    std::fs::write(&f, "theirs").unwrap();
    press(&mut rt, Key::Command('s'), ctrl());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "theirs");
    assert_eq!(rt.state.notice.as_ref().unwrap().fixes.len(), 2);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn right_click_menus_open_and_work() {
    let d = dir("menu");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "hello world");
    let end = body(&rt).len();
    rt.state.cur_mut().doc.set_selection(0, end);
    run(&mut rt, 2);
    let [x, y, w, _] = rt.presented(&format!("ed-{}", rt.state.active)).unwrap().0;
    rt.secondary_down(x + w * 0.1, y + 24.0); rt.secondary_up(x + w * 0.1, y + 24.0);
    run(&mut rt, 20);
    assert!(rt.state.menu.is_some());
    rt.click_by_role("menuitem", "Change case");
    run(&mut rt, 20);
    rt.click_by_role("menuitem", "snake_case");
    run(&mut rt, 20);
    assert_eq!(body(&rt), "hello_world");
    assert!(rt.state.menu.is_none());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn panels_and_views_switch() {
    let d = dir("panel");
    let mut rt = start(&d, vec![]);
    press(&mut rt, Key::Command('e'), Mods { shift: true, ..ctrl() });
    run(&mut rt, 30);
    assert!(rt.state.set.shelf && rt.presented("shelf").unwrap().0[2] > 200.0);
    press(&mut rt, Key::Command(','), ctrl());
    run(&mut rt, 20);
    assert!(rt.state.panel == Some(Panel::Settings));
    let _ = rt.update(|_, tx| tx.scroll_into_view("theme-Paper")); run(&mut rt, 60);
    rt.click_by_role("radio", "Paper"); run(&mut rt, 2);
    assert_eq!((rt.state.set.light.as_str(), rt.state.set.dark.as_str(), rt.state.set.mode), ("Paper", "tFiles", Mode::System));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.panel.is_none());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_keyboard_alone_is_enough() {
    let d = dir("keys");
    let mut rt = start(&d, vec![]);
    let (none, sh) = (Mods::default(), Mods { shift: true, ..Mods::default() });
    let csh = Mods { shift: true, ..ctrl() };
    typed(&mut rt, "one"); press(&mut rt, Key::Enter, none); typed(&mut rt, "two");
    // The right-click menu: opened, walked and used without a mouse.
    for open in [(Key::Function(10), sh), (Key::ContextMenu, none)] {
        press(&mut rt, open.0, open.1); run(&mut rt, 20);
        assert!(rt.state.menu.as_ref().is_some_and(|m| m.kind == MenuKind::Editor));
        press(&mut rt, Key::Escape, none); run(&mut rt, 20);
        assert!(rt.state.menu.is_none());
    }
    press(&mut rt, Key::Function(10), sh); run(&mut rt, 20);
    press(&mut rt, Key::Text("p".into()), none); run(&mut rt, 20);
    assert!(rt.state.cur().meta.pinned && rt.state.menu.is_none(), "P is Pin note");
    press(&mut rt, Key::Command('p'), csh); assert!(!rt.state.cur().meta.pinned);
    // Lines.
    press(&mut rt, Key::Command('d'), ctrl()); assert_eq!(body(&rt), "one\ntwo\ntwo");
    press(&mut rt, Key::Command('k'), csh); assert_eq!(body(&rt), "one\ntwo");
    press(&mut rt, Key::Command('g'), ctrl()); run(&mut rt, 20);
    typed(&mut rt, "1"); press(&mut rt, Key::Enter, none); run(&mut rt, 20);
    assert_eq!(rt.state.cur().doc.range(), (0, 0));
    press(&mut rt, Key::Command('l'), ctrl()); assert_eq!(rt.state.cur().doc.selected(), "one\n");
    press(&mut rt, Key::Command('u'), csh); assert_eq!(body(&rt), "ONE\ntwo");
    // Page to tabs, a tab's own menu, and back.
    press(&mut rt, Key::Command('t'), ctrl()); run(&mut rt, 20);
    press(&mut rt, Key::Function(6), none); run(&mut rt, 4);
    press(&mut rt, Key::Left, none); run(&mut rt, 20);
    assert_eq!(body(&rt), "ONE\ntwo");
    press(&mut rt, Key::Function(10), sh); run(&mut rt, 20);
    let at = (rt.state.menu.as_ref().map(|m| matches!(m.kind, MenuKind::Editor)), rt.state.active);
    assert!(rt.state.menu.as_ref().is_some_and(|m| matches!(m.kind, MenuKind::Tab(_))), "Shift+F10 on a tab: {at:?}");
    press(&mut rt, Key::Escape, none); run(&mut rt, 20);
    press(&mut rt, Key::Function(1), none); assert!(rt.state.panel == Some(Panel::Keys)); press(&mut rt, Key::Escape, none);
    let wrap = rt.state.set.wrap;
    press(&mut rt, Key::Text("z".into()), Mods { alt: true, ..none }); assert_ne!(rt.state.set.wrap, wrap);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn unsaved_files_show_a_dot_until_saved() {
    let d = dir("dot");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.txt");
    std::fs::write(&f, "hi").unwrap();
    let mut rt = start(&d, vec![f.clone()]);
    assert!(rt.presented("unsaved").is_none());
    typed(&mut rt, "x"); run(&mut rt, 90);
    assert!(rt.presented("unsaved").is_some());
    press(&mut rt, Key::Command('s'), ctrl()); run(&mut rt, 90);
    patiently(|| { run(&mut rt, 30); rt.presented("unsaved").is_none() });
    assert!(rt.presented("unsaved").is_none());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn every_menu_row_has_an_icon() {
    let src = include_str!("ui.rs");
    for f in ["item(\"", "tool(\"", "attempt(\"", "sub(m, \""] {
        for x in src.split(f).skip(1) { let name = x.split('"').next().unwrap(); assert!(ic::for_menu(name).is_some(), "{name}"); }
    }
}
#[test] fn split_panes_edit_their_own_note() {
    let d = dir("split");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "left"); let a = rt.state.active;
    press(&mut rt, Key::Command('\\'), ctrl()); run(&mut rt, 30);
    let b = rt.state.active;
    assert_eq!(rt.state.panes(), Some((a, b)));
    typed(&mut rt, "right");
    // Clicking the other pane and typing there changes only that note, and the panes stay put.
    let [x, y, w, h] = rt.presented(&format!("ed-{a}")).unwrap().0;
    rt.pointer_down(x + w * 0.5, y + h * 0.5); rt.pointer_up(x + w * 0.5, y + h * 0.5); run(&mut rt, 10);
    assert_eq!((rt.state.active, rt.state.panes()), (a, Some((a, b))));
    typed(&mut rt, "!");
    assert_eq!(body(&rt), "left!");
    press(&mut rt, Key::Function(6), Mods::default()); run(&mut rt, 10); typed(&mut rt, "!");
    assert_eq!((rt.state.active, body(&rt).as_str()), (b, "right!"));
    // Kept over a restart, and closing one pane's note leaves the other.
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    assert_eq!(rt.state.panes(), Some((a, b)));
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 30);
    assert_eq!((rt.state.active, rt.state.panes(), body(&rt).as_str()), (a, None, "left!"));
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn compares_notes_and_saved_files() {
    let d = dir("diff");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.txt");
    std::fs::write(&f, "one\r\ntwo\r\n").unwrap();
    let mut rt = start(&d, vec![f]);
    press(&mut rt, Key::End, ctrl());
    typed(&mut rt, "x");
    press(&mut rt, Key::Function(8), Mods::default()); run(&mut rt, 20);
    assert!(rt.state.compare.is_some());
    let c = &rt.state.diff.files()[0];
    assert_eq!((c.additions(), c.deletions()), (1, 0), "only the typed line differs, not the line endings");
    press(&mut rt, Key::Escape, Mods::default()); assert!(rt.state.compare.is_none());
    press(&mut rt, Key::Command('\\'), ctrl()); run(&mut rt, 20);
    typed(&mut rt, "other");
    press(&mut rt, Key::Function(8), Mods::default()); run(&mut rt, 20);
    assert_eq!(rt.state.compare.as_ref().unwrap().0, "a.txt");
    press(&mut rt, Key::Function(7), Mods::default());
    press(&mut rt, Key::Function(8), Mods::default()); assert!(rt.state.compare.is_none());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn a_word_longer_than_the_line_wraps() {
    let d = dir("wrap");
    let mut rt = start(&d, vec![]);
    let long = "x".repeat(400);
    let end = long.len();
    rt.state.cur_mut().doc.insert(&long); rt.state.cur_mut().doc.set_selection(end, end);
    run(&mut rt, 20);
    let n = rt.state.cur().doc.text.len();
    press(&mut rt, Key::Command('a'), ctrl());
    press(&mut rt, Key::Down, Mods::default());
    press(&mut rt, Key::Home, Mods::default());
    assert!((1..n).contains(&rt.state.cur().doc.range().1), "the last row starts part of the way through the word");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn a_theme_file_applies_when_saved() {
    let d = dir("theme");
    let mut rt = start(&d, vec![]);
    rt.state.set.mode = Mode::Dark;
    rt.state.set.dark = "Grey".into();
    press(&mut rt, Key::Command(','), ctrl());
    assert!(rt.state.panel == Some(Panel::Settings));
    let _ = rt.update(|s, tx| s.new_theme(false, [0; 3], tx));
    run(&mut rt, 5);
    assert_eq!((rt.state.theme(false).name.as_str(), rt.state.theme(false).bg.as_str()), ("My theme", "#323232"));
    let edit = |rt: &mut Runtime<App>, a: &str, b: &str| {
        let s = body(rt).replace(a, b);
        let n = rt.state.cur().doc.text.len();
        rt.state.cur_mut().doc.set_selection(0, n);
        rt.state.cur_mut().doc.insert(&s);
        press(rt, Key::Command('s'), ctrl());
    };
    edit(&mut rt, "#323232", "#303030");
    assert_eq!(rt.state.theme(false).bg, "#303030");
    edit(&mut rt, "\"#303030\"", "blue");
    assert!(rt.state.notice.as_ref().unwrap().text.contains("isn't a theme yet"));
    edit(&mut rt, "blue", "\"#313131\"");
    assert_eq!(rt.state.theme(false).bg, "#313131");
    rt.state.finish();
    let rt = start(&d, vec![]);
    assert_eq!(rt.state.theme(false).bg, "#313131", "still there after a restart");
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn opening_a_file_in_a_blank_tab_counts_its_words() {
    let d = dir("count");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("three.txt");
    std::fs::write(&f, "one two three").unwrap();
    let mut rt = start(&d.join("home"), vec![]);
    run(&mut rt, 20);
    let _ = rt.update(|s, tx| s.open_path(&f, tx));
    run(&mut rt, 20);
    assert_eq!((rt.state.notes.len(), rt.state.counts.words), (1, 3));
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn lines_separate_quiet_tabs() {
    let d = dir("sep");
    let mut rt = start(&d, vec![]);
    for _ in 0..4 { press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "x"); }
    run(&mut rt, 20);
    let ids: Vec<u64> = rt.state.live().map(|n| n.meta.id).collect();
    rt.state.active = ids[1];
    let lines = |s: &App| ids.iter().map(|id| ui::separated(s, *id)).collect::<Vec<_>>();
    assert_eq!(lines(&rt.state)[..4], [false, false, true, true]);
    rt.state.over = Some(ids[3]);
    assert_eq!(lines(&rt.state)[..4], [false, false, false, false]);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn settings_can_be_searched() {
    let d = dir("find-setting");
    let mut rt = start(&d, vec![]);
    press(&mut rt, Key::Command(','), ctrl()); run(&mut rt, 20);
    rt.state.set_q = rune::TextEdit::new("numbers");
    let _ = rt.update(|_, _| {}); run(&mut rt, 5);
    rt.click_by_role("button", "Line numbers"); run(&mut rt, 20);
    assert!(rt.state.panel == Some(Panel::Editor) && rt.state.set_q.text.is_empty());
    rt.click_by_role("switch", "Line numbers"); run(&mut rt, 5);
    assert!(rt.state.set.numbers);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_interface_size_steps_and_stays_in_range() {
    let d = dir("ui-size");
    let mut rt = start(&d, vec![]);
    press(&mut rt, Key::Command(','), ctrl()); run(&mut rt, 20);
    rt.click("ui-more"); run(&mut rt, 4);
    assert_eq!((rt.state.ui_size(), rt.state.set.ui), (1.1, 1.0), "the button stays put between two clicks");
    run(&mut rt, 60);
    assert_eq!(rt.state.set.ui, 1.1);
    for want in [1.25, 1.5, 1.75, 2.0, 2.0] { rt.update(|s, tx| s.resize_ui(true, tx)); run(&mut rt, 60); assert_eq!(rt.state.set.ui, want); }
    for _ in 0..9 { rt.update(|s, tx| s.resize_ui(false, tx)); run(&mut rt, 60); }
    assert_eq!(rt.state.set.ui, 0.8);
    rt.state.finish();
    assert_eq!(start(&d, vec![]).state.set.ui, 0.8, "kept for next time");
    std::fs::remove_dir_all(&d).unwrap();
}
/// Opens notes with these texts, each in its own tab, and gives their numbers.
fn several(rt: &mut Runtime<App>, texts: &[&str]) -> Vec<u64> {
    texts.iter().enumerate().map(|(i, t)| { if i > 0 { press(rt, Key::Command('t'), ctrl()); } typed(rt, t); run(rt, 20); rt.state.active }).collect()
}
fn order(rt: &Runtime<App>) -> Vec<u64> { rt.state.live().map(|n| n.meta.id).collect() }
/// Drags with the mouse from the middle of something, `by` a distance.
fn drag(rt: &mut Runtime<App>, key: &str, by: (f32, f32)) {
    let [x, y, w, h] = rt.presented(key).unwrap().0;
    let (x, y) = (x + w * 0.4, y + h * 0.5);
    rt.pointer_down(x, y);
    for i in 1..=8 { rt.pointer_move(x + by.0 * i as f32 / 8.0, y + by.1 * i as f32 / 8.0); run(rt, 2); }
    rt.pointer_up(x + by.0, y + by.1); run(rt, 30);
}
#[test] fn tabs_are_dragged_into_a_new_order_that_is_kept() {
    let d = dir("drag");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a", "b", "c", "d"]);
    let w = rt.presented(&format!("tab-{}", n[0])).unwrap().0[2];
    drag(&mut rt, &format!("tab-{}", n[0]), (w * 2.1, 0.0));
    assert_eq!(order(&rt), [n[1], n[2], n[0], n[3]]);
    drag(&mut rt, &format!("tab-{}", n[3]), (-w * 9.0, 0.0));
    assert_eq!(order(&rt), [n[3], n[1], n[2], n[0]], "past the edge is the first place");
    drag(&mut rt, &format!("tab-{}", n[1]), (3.0, 0.0));
    assert_eq!((order(&rt), rt.state.active), (vec![n[3], n[1], n[2], n[0]], n[1]), "a small slip is still a click");
    // Pinned tabs keep to their own end.
    press(&mut rt, Key::Command('p'), Mods { shift: true, ..ctrl() }); run(&mut rt, 20);
    drag(&mut rt, &format!("tab-{}", n[1]), (w * 3.0, 0.0));
    assert_eq!(order(&rt)[0], n[1]);
    rt.update(|s, tx| s.select(n[2], tx)); run(&mut rt, 20);
    press(&mut rt, Key::PageDown, Mods { shift: true, ..ctrl() });
    assert_eq!(order(&rt), [n[1], n[3], n[0], n[2]]);
    press(&mut rt, Key::Command('e'), Mods { shift: true, ..ctrl() }); run(&mut rt, 30);
    drag(&mut rt, &format!("row-{}", n[2]), (0.0, -35.0));
    assert_eq!(order(&rt), [n[1], n[3], n[2], n[0]], "the shelf too");
    rt.state.finish();
    let rt = start(&d, vec![]);
    assert_eq!(order(&rt), [n[1], n[3], n[2], n[0]]);
    assert_eq!(rt.state.live().count(), 4);
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn closing_many_can_be_undone() {
    let d = dir("undo-close");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a", "b", "c", "d"]);
    rt.update(|s, tx| { s.select(n[1], tx); let all = s.group(n[1], Group::Others); s.close_many(all, tx) }); run(&mut rt, 30);
    assert_eq!((order(&rt), rt.state.notice.as_ref().unwrap().text.as_str()), (vec![n[1]], "Closed 3 notes"));
    rt.click_by_role("button", "Undo"); run(&mut rt, 30);
    assert_eq!((order(&rt), rt.state.active, rt.state.closed.len()), (n.clone(), n[1], 0));
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    assert_eq!(order(&rt), n);
    for (id, t) in n.iter().zip(["a", "b", "c", "d"]) { rt.update(|s, tx| s.select(*id, tx)); run(&mut rt, 2); assert_eq!(body(&rt), t); }
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn one_closed_note_is_deleted_for_good() {
    let d = dir("delete-one");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("real.txt");
    std::fs::write(&f, "mine").unwrap();
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["stays", "goes", "open"]);
    rt.update(|s, tx| s.open_path(&f, tx)); run(&mut rt, 10);
    let file = rt.state.active;
    rt.update(|s, tx| for id in [n[0], n[1], file] { s.close(id, tx) }); run(&mut rt, 30);
    rt.state.flush();
    press(&mut rt, Key::Command('f'), Mods { shift: true, ..ctrl() }); run(&mut rt, 20);
    assert!(rt.state.panel == Some(Panel::History));
    rt.click(&format!("del-{}", n[1])); run(&mut rt, 4);
    assert_eq!((rt.state.closed.len(), rt.state.doomed), (3, Some(n[1])), "the first press only asks");
    rt.click(&format!("del-{}", n[1])); run(&mut rt, 4);
    rt.update(|s, tx| s.delete_closed(file, tx)); run(&mut rt, 4);
    assert_eq!(rt.state.closed.iter().map(|m| m.id).collect::<Vec<_>>(), [n[0]]);
    rt.state.finish();
    assert!(!d.join(format!("notes/{}.txt", n[1])).exists() && d.join(format!("notes/{}.txt", n[0])).exists());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "mine", "the file itself is never touched");
    assert_eq!(start(&d, vec![]).state.closed.len(), 1);
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn recent_files_are_kept_and_reopen() {
    let d = dir("recent");
    std::fs::create_dir_all(d.join("x")).unwrap();
    let (a, b) = (d.join("a.txt"), d.join("x").join("a.txt"));
    for f in [&a, &b] { std::fs::write(f, "hi").unwrap(); }
    let mut rt = start(&d.join("home"), vec![a.clone(), b.clone()]);
    assert_eq!(rt.state.set.recent, [b.clone(), a.clone()]);
    assert_eq!(rt.state.recent()[0].0, "a.txt (x)", "two of one name are told apart");
    rt.state.finish();
    let mut rt = start(&d.join("home"), vec![]);
    assert_eq!(rt.state.set.recent.len(), 2);
    std::fs::remove_file(&b).unwrap();
    for id in order(&rt) { rt.update(|s, tx| s.close(id, tx)); }
    run(&mut rt, 30);
    rt.update(|s, tx| s.open_path(&b, tx));
    assert_eq!(rt.state.set.recent, [a], "a file that is gone leaves the list");
    assert!(rt.state.notice.as_ref().unwrap().text.starts_with("Couldn't open"));
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn encoding_and_endings_change_on_the_next_save() {
    let d = dir("format");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.txt");
    std::fs::write(&f, "a\nb\n").unwrap();
    let mut rt = start(&d.join("home"), vec![f.clone()]);
    rt.click("st-line"); run(&mut rt, 20);
    rt.click_by_role("menuitemradio", "CRLF (Windows)"); run(&mut rt, 20);
    assert!(rt.state.cur().crlf && rt.state.cur().meta.dirty);
    assert_eq!(std::fs::read(&f).unwrap(), b"a\nb\n", "not before it is saved");
    rt.state.finish();
    let mut rt = start(&d.join("home"), vec![]);
    assert!(rt.state.cur().crlf, "the choice outlives a restart");
    press(&mut rt, Key::Command('s'), ctrl());
    assert_eq!(std::fs::read(&f).unwrap(), b"a\r\nb\r\n");
    rt.update(|s, tx| s.save_as_format(crate::files::Enc::Utf8Bom, false, tx)); press(&mut rt, Key::Command('s'), ctrl());
    assert_eq!(std::fs::read(&f).unwrap(), b"\xef\xbb\xbfa\nb\n");
    assert!(!rt.state.cur().meta.dirty && rt.state.cur().meta.wants.is_none());
    rt.click("st-at"); run(&mut rt, 20);
    assert!(rt.state.goto.is_some());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn find_takes_patterns_and_keeps_to_the_selection() {
    let d = dir("pattern");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "a1 b2 c3 d4");
    rt.state.cur_mut().doc.set_selection(3, 8); // b2 c3
    press(&mut rt, Key::Command('h'), ctrl()); run(&mut rt, 10);
    rt.click("f-pattern"); run(&mut rt, 4);
    rt.state.find.q = rune::TextEdit::new(r"([a-z])(\d)"); run(&mut rt, 4);
    assert_eq!(rt.state.find.hits.len(), 4);
    rt.update(|s, tx| s.find_step(false, tx)); run(&mut rt, 4);
    rt.click("f-within"); run(&mut rt, 4);
    assert_eq!(rt.state.find.hits, [3..5, 6..8], "what was selected when find opened");
    rt.state.find.with = rune::TextEdit::new("$2-$1-$2"); run(&mut rt, 2);
    rt.click_by_role("button", "Replace all"); run(&mut rt, 4);
    assert_eq!(body(&rt), "a1 2-b-2 3-c-3 d4");
    assert_eq!(rt.state.find.scope.as_ref().unwrap().1, 3..14, "grown with what was replaced");
    rt.state.find.q = rune::TextEdit::new("("); run(&mut rt, 4);
    assert!(rt.state.find.bad && rt.state.find.hits.is_empty());
    press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 10);
    assert!(rt.state.find.scope.is_none());
    press(&mut rt, Key::Command('z'), ctrl());
    assert_eq!(body(&rt), "a1 b2 c3 d4");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn several_cursors_from_the_keyboard() {
    let d = dir("cursors");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "- cat\ncat\ncat");
    rt.state.cur_mut().doc.set_selection(2, 5); run(&mut rt, 2);
    press(&mut rt, Key::Command('j'), ctrl()); press(&mut rt, Key::Command('j'), ctrl());
    typed(&mut rt, "dog");
    assert_eq!(body(&rt), "- dog\n- dog\n- dog");
    press(&mut rt, Key::Enter, Mods::default());
    assert_eq!(body(&rt).matches("dog\n").count(), 3, "Enter works at each: {:?}", body(&rt));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.cur().doc.has_extra_carets());
    rt.state.cur_mut().doc.set_caret(0); run(&mut rt, 2);
    press(&mut rt, Key::Down, Mods { alt: true, ..ctrl() });
    assert!(rt.state.cur().doc.has_extra_carets());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn comments_and_tabs_follow_the_settings() {
    let d = dir("comment");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.py");
    std::fs::write(&f, "x = 1\ny = 2").unwrap();
    let mut rt = start(&d.join("home"), vec![f]);
    rt.state.cur_mut().doc.set_selection(0, 11); run(&mut rt, 2);
    press(&mut rt, Key::Command('/'), ctrl()); assert_eq!(body(&rt), "# x = 1\n# y = 2");
    press(&mut rt, Key::Command('/'), ctrl()); assert_eq!(body(&rt), "x = 1\ny = 2");
    rt.state.cur_mut().doc.set_caret(3);
    press(&mut rt, Key::Command('/'), ctrl()); assert_eq!((body(&rt).as_str(), rt.state.cur().doc.range()), ("# x = 1\ny = 2", (5, 5)));
    rt.update(|s, _| { s.cur_mut().doc.set_caret(0); s.set.tab = 2 }); run(&mut rt, 4);
    press(&mut rt, Key::Tab, Mods::default()); assert!(body(&rt).starts_with("  # x"), "{:?} {:?}", body(&rt), rt.state.cur().doc.range());
    rt.update(|s, _| { s.cur_mut().doc.set_caret(0); s.set.tabs = true }); run(&mut rt, 4);
    press(&mut rt, Key::Tab, Mods::default()); assert!(body(&rt).starts_with("\t  # x"), "{:?}", body(&rt));
    press(&mut rt, Key::Command('a'), Mods { shift: true, ..ctrl() }); assert!(rt.state.set.on_top);
    press(&mut rt, Key::Command('t'), ctrl()); press(&mut rt, Key::Command('/'), ctrl());
    assert_eq!(rt.state.notice.as_ref().unwrap().text, "Plain text has no comments");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn notes_only_looked_at_leave_memory_and_come_back() {
    let d = dir("put-away");
    let mut rt = start(&d, vec![]);
    let names: Vec<String> = (0..9).map(|i| format!("note {i}\nবাংলা")).collect();
    let n = several(&mut rt, &names.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    let show = |rt: &mut Runtime<App>, id: u64| { rt.update(|s, tx| s.select(id, tx)); run(rt, 3); };
    show(&mut rt, n[0]); typed(&mut rt, "edited "); let edited = body(&rt);
    for id in &n[1..] { show(&mut rt, *id); }
    let loaded = rt.state.notes.iter().filter(|x| x.loaded).count();
    assert!(loaded <= 6, "{loaded} of 9 in memory");
    let i = rt.state.ix(n[0]).unwrap();
    assert!(rt.state.notes[i].loaded, "an edited note keeps its undo steps");
    show(&mut rt, n[1]); assert_eq!(body(&rt), names[1]);
    typed(&mut rt, "!"); let changed = body(&rt);
    for id in &n[2..] { show(&mut rt, *id); assert!(body(&rt).contains("বাংলা")); }
    show(&mut rt, n[1]); assert_eq!(body(&rt), changed);
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    for (i, id) in n.iter().enumerate() { show(&mut rt, *id); let want = match i { 0 => &edited, 1 => &changed, _ => &names[i] }; assert_eq!(&body(&rt), want); }
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_tab_bar_keeps_the_window_on_top() {
    let d = dir("on-top");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "a");
    // From the three dots, with a dot on them to say it's on.
    assert!(rt.presented("on-top").is_none() && rt.presented("settings").is_none() && rt.presented("history").is_some());
    rt.click("more"); run(&mut rt, 20); rt.click_by_role("menuitemcheckbox", "Always on top"); run(&mut rt, 20);
    assert!(rt.state.set.on_top && rt.state.menu.is_none() && rt.presented("more-dot").is_some());
    typed(&mut rt, "b"); assert_eq!(body(&rt), "ab", "typing goes on after the menu");
    rt.click("more"); run(&mut rt, 20); rt.click_by_role("menuitem", "About tPad"); run(&mut rt, 20);
    assert!(rt.state.panel == Some(Panel::About)); press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 20);
    // And its own button, once settings puts it there.
    rt.click("more"); run(&mut rt, 20); rt.click_by_role("menuitem", "Customise the tab bar"); run(&mut rt, 20);
    rt.click("part-Always on top"); rt.click("part-History"); rt.click("part-Settings"); run(&mut rt, 4);
    press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 20);
    assert!(rt.presented("history").is_none() && rt.presented("settings").is_some() && rt.presented("more-dot").is_none());
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    assert!(rt.state.set.on_top, "kept for next time");
    rt.click("on-top"); run(&mut rt, 4);
    assert!(!rt.state.set.on_top);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_window_can_be_see_through() {
    if !crate::os::SEE_THROUGH { return; }
    let d = dir("opacity");
    let mut rt = start(&d, vec![]);
    assert_eq!(rt.state.set.opacity, 100);
    press(&mut rt, Key::Command(','), ctrl()); run(&mut rt, 20); rt.update(|s, _| s.panel = Some(Panel::Window)); run(&mut rt, 30);
    let [x, y, w, h] = rt.presented("opacity").unwrap().0;
    let at = |rt: &mut Runtime<App>, k: f32| { let p = (x + w * k, y + h * 0.5); rt.pointer_move(p.0, p.1); rt.pointer_down(p.0, p.1); rt.pointer_up(p.0, p.1); run(rt, 10); rt.state.set.opacity };
    let mid = at(&mut rt, 0.5); assert!((70..=80).contains(&mid), "{mid}");
    press(&mut rt, Key::Left, Mods::default()); run(&mut rt, 4); assert_eq!(rt.state.set.opacity, mid - 5);
    assert_eq!(at(&mut rt, 0.001), 50, "never less than half");
    rt.state.finish();
    assert_eq!(start(&d, vec![]).state.set.opacity, 50, "kept for next time");
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn closing_asks_and_every_answer_does_what_it_says() {
    let d = dir("ask");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("a.txt");
    std::fs::write(&f, "old").unwrap();
    let (none, home) = (Mods::default(), d.join("home"));
    let mut rt = asking(&home, vec![]);
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    assert!(rt.state.asking.is_none(), "an empty note just closes");
    typed(&mut rt, "hello"); let a = rt.state.active;
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    assert!(rt.state.asking.is_some() && rt.state.closed.is_empty());
    typed(&mut rt, "zz"); press(&mut rt, Key::Command('t'), ctrl());
    assert_eq!((rt.state.live().count(), body(&rt).as_str()), (1, "hello"), "nothing works behind the question");
    press(&mut rt, Key::Escape, none); run(&mut rt, 20);
    assert!(rt.state.asking.is_none() && rt.state.active == a);
    typed(&mut rt, "!"); assert_eq!(body(&rt), "hello!", "and typing goes on");
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    press(&mut rt, Key::Enter, none); run(&mut rt, 20);
    assert_eq!(rt.state.closed.len(), 1, "Enter closes, and it's in history");
    typed(&mut rt, "q"); assert_eq!(body(&rt), "q", "the next note takes the typing"); press(&mut rt, Key::Backspace, none);
    // A file with edits: saved, or kept in history with the file left alone.
    rt.update(|s, tx| s.open_path(&f, tx)); run(&mut rt, 4); typed(&mut rt, "new ");
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    rt.click("ask-close"); run(&mut rt, 20);
    assert!(rt.state.asking.is_none());
    assert_eq!((std::fs::read_to_string(&f).unwrap().as_str(), rt.state.closed.len()), ("old", 2));
    press(&mut rt, Key::Command('t'), Mods { shift: true, ..ctrl() }); run(&mut rt, 20);
    assert_eq!(body(&rt), "new old", "the edits are still there");
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    press(&mut rt, Key::Enter, none); run(&mut rt, 20);
    assert_eq!((std::fs::read_to_string(&f).unwrap().as_str(), rt.state.closed.len()), ("new old", 2));
    // Changed by another program meanwhile: it stays open, and neither version is lost.
    rt.update(|s, tx| s.open_path(&f, tx)); typed(&mut rt, "mine "); let id = rt.state.active;
    std::fs::write(&f, "theirs").unwrap();
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20); press(&mut rt, Key::Enter, none); run(&mut rt, 20);
    assert_eq!((rt.state.active, std::fs::read_to_string(&f).unwrap().as_str(), rt.state.notice.as_ref().unwrap().fixes.len()), (id, "theirs", 2));
    // A private note: kept, or gone.
    for keep in [true, false] {
        press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "secret"); let id = rt.state.active;
        rt.update(|s, tx| s.set_temp(id, true, tx));
        press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
        rt.click(if keep { "ask-yes" } else { "ask-close" }); run(&mut rt, 20);
        assert_eq!(rt.state.closed.iter().any(|m| m.id == id), keep);
    }
    // "Don't ask again" is remembered, and files still ask.
    press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "x");
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    rt.click("ask-less"); run(&mut rt, 20);
    rt.state.finish();
    let mut rt = asking(&home, vec![]);
    assert_eq!(rt.state.set.ask, Ask::Files);
    press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "y");
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    assert!(rt.state.asking.is_none());
    rt.update(|s, tx| { s.select(id, tx); s.close_ask(vec![id], tx) });
    assert_eq!(rt.state.asking.as_ref().unwrap().files, 1);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn saving_many_files_on_close_writes_each_ones_own_text() {
    let d = dir("save-many");
    std::fs::create_dir_all(&d).unwrap();
    let f: Vec<PathBuf> = (0..7).map(|i| d.join(format!("{i}.txt"))).collect();
    for (i, f) in f.iter().enumerate() { std::fs::write(f, format!("file {i}")).unwrap(); }
    let mut rt = start(&d.join("home"), f.clone());
    for id in order(&rt) { rt.update(|s, tx| s.select(id, tx)); typed(&mut rt, "+"); }
    rt.state.finish();
    // After a restart only the active one is in memory.
    let mut rt = asking(&d.join("home"), vec![]); rt.state.set.ask = Ask::Files;
    let all = order(&rt);
    rt.update(|s, tx| s.close_ask(all, tx)); run(&mut rt, 20);
    assert_eq!(rt.state.asking.as_ref().unwrap().files, 7);
    rt.update(|s, tx| s.answer(Answer::Save, tx)); run(&mut rt, 30);
    for (i, f) in f.iter().enumerate() { assert_eq!(std::fs::read_to_string(f).unwrap().replace('+', ""), format!("file {i}")); assert!(std::fs::read_to_string(f).unwrap().contains('+')); }
    assert_eq!((rt.state.live().count(), rt.state.closed.len()), (1, 7));
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_tab_menu_closes_groups_and_leaves_pinned_ones() {
    let d = dir("groups");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a", "b", "c", "d", "e"]);
    rt.update(|s, tx| s.pin(n[0], tx)); run(&mut rt, 20);
    let of = |rt: &Runtime<App>, g| rt.state.group(n[2], g);
    assert_eq!((of(&rt, Group::Left), of(&rt, Group::Right), of(&rt, Group::Others), of(&rt, Group::All)), (vec![n[1]], vec![n[3], n[4]], vec![n[1], n[3], n[4]], n[1..].to_vec()));
    let menu = |rt: &mut Runtime<App>, id: u64, name: &str| {
        let [x, y, w, h] = rt.presented(&format!("tab-{id}")).unwrap().0;
        rt.secondary_down(x + w * 0.4, y + h * 0.5); rt.secondary_up(x + w * 0.4, y + h * 0.5); run(rt, 20);
        rt.click_by_role("menuitem", name); run(rt, 30);
    };
    menu(&mut rt, n[2], "Close to the left"); assert_eq!(order(&rt), [n[0], n[2], n[3], n[4]]);
    menu(&mut rt, n[3], "Close to the right"); assert_eq!(order(&rt), [n[0], n[2], n[3]]);
    menu(&mut rt, n[3], "Close all but pinned"); assert_eq!((order(&rt), rt.state.active), (vec![n[0]], n[0]));
    rt.click_by_role("button", "Undo"); run(&mut rt, 30); assert_eq!(order(&rt), [n[0], n[2], n[3]]);
    rt.update(|s, tx| s.pin(n[0], tx)); run(&mut rt, 20);
    menu(&mut rt, n[0], "Close all"); assert_eq!((rt.state.live().count(), body(&rt).as_str()), (1, ""), "a fresh note is left");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_next_close_button_comes_to_the_pointer() {
    let d = dir("hold");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a", "b", "c", "d", "e"]);
    run(&mut rt, 30);
    let x = |rt: &Runtime<App>, k: String| rt.presented(&k).unwrap().0;
    let (w, was) = (x(&rt, format!("tab-{}", n[0]))[2], x(&rt, format!("x-{}", n[1])));
    let (px, py) = (was[0] + was[2] * 0.5, was[1] + was[3] * 0.5);
    for (gone, next) in [(1, 2), (2, 3)] {
        rt.pointer_move(px, py); rt.pointer_down(px, py); rt.pointer_up(px, py); run(&mut rt, 30);
        assert!(rt.state.live().all(|m| m.meta.id != n[gone]));
        let now = x(&rt, format!("x-{}", n[next]));
        assert!((now[0] - was[0]).abs() < 1.0, "{now:?} should be at {was:?}");
    }
    assert!((x(&rt, format!("tab-{}", n[0]))[2] - w).abs() < 0.1);
    rt.pointer_move(px, 300.0); run(&mut rt, 30);
    assert!(x(&rt, format!("tab-{}", n[0]))[2] > w + 1.0, "they spread out once the pointer leaves");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn a_new_tab_stays_in_sight_in_a_full_row() {
    let d = dir("insight");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a"; 14]);
    let seen = |rt: &Runtime<App>, id: u64| { let ([x, _, w, _], [l, _, r, _]) = (rt.presented(&format!("tab-{id}")).unwrap().0, rt.presented("tabs").unwrap().0); x > l - 1.0 && x + w < l + r + 1.0 };
    assert!(seen(&rt, n[13]));
    rt.update(|s, tx| s.select(n[0], tx)); run(&mut rt, 60);
    assert!(seen(&rt, n[0]), "and so does one picked from history");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn a_maximised_window_remembers_what_it_goes_back_to() {
    let f = |at, size, max| store::Frame { at, size, scale: 1.5, max };
    let (small, big) = (f((-900, 40), (800, 600), false), f((0, 0), (2560, 1392), true));
    assert_eq!(small.or_restored(None, Some(big)), small);
    assert_eq!(big.or_restored(Some(((10, 20), (700, 500))), Some(small)), f((10, 20), (700, 500), true));
    assert_eq!(big.or_restored(None, Some(small)), f((-900, 40), (800, 600), true));
    assert_eq!(big.or_restored(None, None), big);
}
/// Opens the menu builder, and drags the middle of one piece to a point given from the builder's corner.
fn build_menu(rt: &mut Runtime<App>) { press(rt, Key::Command(','), ctrl()); run(rt, 20); rt.update(|s, _| s.panel = Some(Panel::Menu)); run(rt, 30); }
fn carry(rt: &mut Runtime<App>, key: &str, to: (f32, f32), drop: bool) {
    let ([x, y, w, h], [bx, by, _, _]) = (rt.presented(key).unwrap().0, rt.presented("menu-builder").unwrap().0);
    let (px, py) = (x + w * 0.5, y + h * 0.5);
    rt.pointer_move(px, py); rt.pointer_down(px, py); rt.pointer_move(px + 3.0, py + 6.0); run(rt, 2);
    rt.pointer_move(bx + to.0, by + to.1); run(rt, 20);
    if drop { rt.pointer_up(bx + to.0, by + to.1); run(rt, 30); }
}
#[test] fn the_right_click_menu_is_built_by_dragging() {
    let d = dir("menu-drag");
    let mut rt = start(&d, vec![]);
    build_menu(&mut rt);
    let usual = store::MenuSet::default();
    let rows = |rt: &Runtime<App>| rt.state.set.menu.rows.clone();
    // Held, it follows the pointer and the others make room; nothing changes until it is dropped.
    let was = rt.presented("part-Search Google").unwrap().0;
    carry(&mut rt, "part-Lines", (100.0, 50.0), false);
    assert_eq!(rt.state.set.menu, usual);
    assert!(rt.presented("part-Search Google").unwrap().0[1] > was[1] + 20.0);
    press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 20);
    let [bx, by, _, _] = rt.presented("menu-builder").map_or([0.0; 4], |p| p.0);
    rt.pointer_up(bx + 100.0, by + 50.0); run(&mut rt, 20);
    assert_eq!(rt.state.set.menu, usual, "Escape lets go of it");
    if rt.state.panel != Some(Panel::Menu) { build_menu(&mut rt); }
    carry(&mut rt, "part-Lines", (100.0, 50.0), true);
    assert_eq!((rows(&rt)[0].as_str(), rows(&rt).len()), ("Lines", usual.rows.len()));
    // Into the strip it becomes an icon; what opens a list can't.
    carry(&mut rt, "part-Search Google", (10.0, 20.0), true);
    assert_eq!(rt.state.set.menu.top, ["Search Google", "Cut", "Copy", "Paste", "Select all"]);
    carry(&mut rt, "part-Lines", (10.0, 20.0), true);
    assert_eq!((rt.state.set.menu.top.len(), rows(&rt)[0].as_str()), (5, "Lines"));
    // Out of the menu, and back in by a click.
    carry(&mut rt, "part-Convert", (420.0, 300.0), true);
    assert!(!rows(&rt).contains(&"Convert".to_string()));
    rt.click("part-Convert"); run(&mut rt, 30);
    assert_eq!(rows(&rt).last().unwrap(), "Convert");
    // A new line, moved past another one.
    let lines = |rt: &Runtime<App>| rows(rt).iter().filter(|n| *n == "-").count();
    rt.click("part-line-new"); run(&mut rt, 30); assert_eq!(lines(&rt), 3);
    carry(&mut rt, "part-line-1", (100.0, 50.0), true);
    assert_eq!((rows(&rt)[0].as_str(), lines(&rt)), ("-", 3));
    let set = rt.state.set.menu.clone();
    rt.state.finish();
    let mut rt = start(&d, vec![]);
    assert_eq!(rt.state.set.menu, set, "kept after a restart");
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_right_click_menu_can_be_changed() {
    let d = dir("menu-own");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "hello"); rt.state.cur_mut().doc.set_selection(0, 5); run(&mut rt, 2);
    let (none, sh) = (Mods::default(), Mods { shift: true, ..Mods::default() });
    build_menu(&mut rt);
    // By the buttons of the picked piece.
    rt.click("part-Cut"); run(&mut rt, 20); rt.click("menu-row-it"); run(&mut rt, 20);
    rt.click("menu-on"); run(&mut rt, 20);
    assert_eq!(rt.state.set.menu.rows[..2], ["Search Google", "Cut"]);
    rt.click("part-Change case"); run(&mut rt, 20); rt.click("menu-out"); run(&mut rt, 20);
    // And by keys alone.
    rt.click("part-Convert"); run(&mut rt, 20);
    press(&mut rt, Key::Up, Mods { alt: true, ..none }); run(&mut rt, 20);
    let at = |rt: &Runtime<App>, n: &str| rt.state.set.menu.rows.iter().position(|x| x == n);
    assert!(at(&rt, "Convert") < at(&rt, "Lines"));
    press(&mut rt, Key::Delete, none); run(&mut rt, 20); assert_eq!(at(&rt, "Convert"), None);
    press(&mut rt, Key::Escape, none); run(&mut rt, 20);
    press(&mut rt, Key::Function(10), sh); run(&mut rt, 20);
    assert!(rt.find_by_role("menuitem", "Change case").is_err() && rt.find_by_role("menuitem", "Copy as").is_ok());
    rt.click_by_role("menuitem", "Cut"); run(&mut rt, 20);
    assert_eq!(body(&rt), "");
    // With everything taken out there is still a way back.
    rt.update(|s, _| s.set.menu = store::MenuSet { top: vec![], rows: vec!["-".into(), "No such row".into()] });
    press(&mut rt, Key::Function(10), sh); run(&mut rt, 20);
    rt.click_by_role("menuitem", "Customise this menu"); run(&mut rt, 30);
    rt.click("menu-reset"); run(&mut rt, 4);
    assert_eq!(rt.state.set.menu, store::MenuSet::default());
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn the_taskbar_list_opens_notes() {
    let d = dir("flags");
    let mut rt = start(&d, vec![]);
    let n = several(&mut rt, &["a", "b"]);
    rt.update(|s, tx| s.close(n[0], tx)); run(&mut rt, 30);
    rt.update(|s, tx| s.flag(&format!("--note={}", n[0]), tx)); run(&mut rt, 10);
    assert_eq!((rt.state.active, body(&rt).as_str()), (n[0], "a"), "also one that was closed since");
    rt.update(|s, tx| { s.flag("--note=999999", tx); s.flag("--note=x", tx); s.flag("--new", tx) }); run(&mut rt, 10);
    assert_eq!((rt.state.live().count(), body(&rt).as_str()), (3, ""));
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
#[test] fn escape_closes_every_dialog() {
    let d = dir("escape");
    let mut rt = start(&d, vec![]);
    for name in ["Shortcuts", "About"] {
        press(&mut rt, Key::Command(','), ctrl()); run(&mut rt, 20);
        assert!(rt.state.panel == Some(Panel::Settings));
        rt.click_by_role("tab", name); run(&mut rt, 20);
        assert!(rt.state.panel == Some(if name == "About" { Panel::About } else { Panel::Keys }), "{name}");
        press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 20);
        assert!(rt.state.panel.is_none(), "Esc closes {name}");
    }
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}

/// Where the page is, in points from its top.
fn page(rt: &Runtime<App>) -> f64 { rt.scroll_offset_f64(&ui::page_key(rt.state.active)).expect("the page scrolls").1 }
#[test] fn the_wheel_scrolls_and_speeds_up() {
    let d = dir("wheel");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("long.txt");
    std::fs::write(&f, "a line of text\n".repeat(5000)).unwrap();
    let mut rt = start(&d, vec![f]);
    let notch = |rt: &mut Runtime<App>, n: usize| {
        let from = page(rt);
        for _ in 0..n { let mut e = rune::WheelEvent::new(0.0, -60.0); (e.x, e.y, e.notch, e.ticks) = (400.0, 300.0, true, Some(-1.0)); rt.pointer_move(400.0, 300.0); rt.wheel_event(e); rt.frame(1.0 / 60.0); }
        run(rt, 60);
        page(rt) - from
    };
    let one = notch(&mut rt, 1);
    assert!(one > 30.0, "one notch moved {one}");
    rt.state.wheel = Default::default();
    let few = notch(&mut rt, 8);
    assert!((few - one * 8.0).abs() < one, "eight notches moved {few}, one {one}");
    rt.state.wheel = Default::default();
    let many = notch(&mut rt, 40);
    assert!(many > one * 90.0, "forty notches moved {many}, one {one}");
    rt.state.set.speed_up = false;
    let plain = notch(&mut rt, 40);
    assert!((plain - one * 40.0).abs() < one * 2.0, "forty plain notches moved {plain}, one {one}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test] fn the_page_follows_the_cursor() {
    let d = dir("follow");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("long.txt");
    std::fs::write(&f, "a line of text\n".repeat(400)).unwrap();
    let mut rt = start(&d, vec![f]);
    assert_eq!((rt.state.cur().doc.range().0, page(&rt)), (0, 0.0), "a file opens at its top");
    press(&mut rt, Key::End, ctrl()); run(&mut rt, 60);
    let end = page(&rt);
    assert!(end > 5000.0, "the end is shown, at {end}");
    typed(&mut rt, "\n\n\nlast"); run(&mut rt, 60);
    assert!(page(&rt) > end + 40.0, "typing at the end keeps the cursor in view");
    press(&mut rt, Key::Home, ctrl()); run(&mut rt, 60);
    assert!(page(&rt) < 20.0, "back at the top, at {}", page(&rt));
    // Going to a line shows it.
    press(&mut rt, Key::Command('g'), ctrl()); run(&mut rt, 20); typed(&mut rt, "300\n"); run(&mut rt, 60);
    assert!(page(&rt) > 3000.0, "line 300 is shown, at {}", page(&rt));
    // The middle button: click, move down, and it scrolls until the next click. Linux pastes with it, and Macs leave it alone.
    if !crate::os::WINDOWS { return; }
    let from = page(&rt);
    rt.pointer_move(400.0, 200.0);
    rt.button_down(400.0, 200.0, rune::PointerButton::Middle); rt.button_up(400.0, 200.0, rune::PointerButton::Middle);
    rt.pointer_move(400.0, 330.0); run(&mut rt, 30);
    assert!(page(&rt) > from + 100.0, "the middle button moved it from {from} to {}", page(&rt));
    let _ = std::fs::remove_dir_all(&d);
}

#[test] fn a_whole_card_turns_its_setting_once() {
    let d = dir("cards");
    let mut rt = start(&d, vec![]);
    rt.state.panel = Some(Panel::Editor); run(&mut rt, 40);
    let on = rt.state.set.numbers;
    rt.click("card-Line numbers"); run(&mut rt, 4);
    assert_eq!(rt.state.set.numbers, !on, "the card turns it");
    rt.click_by_role("switch", "Line numbers"); run(&mut rt, 4);
    assert_eq!(rt.state.set.numbers, on, "the switch turns it once, not twice");
    let _ = std::fs::remove_dir_all(&d);
}

/// Where the row of tabs is, in points from its left end.
fn along(rt: &Runtime<App>) -> f64 { rt.scroll_offset_f64("tabs").map_or(0.0, |o| o.0) }
#[test] fn the_wheel_moves_along_the_tabs() {
    let d = dir("tab-wheel");
    let mut rt = start(&d, vec![]);
    several(&mut rt, &["note"; 40]);
    run(&mut rt, 60);
    let turn = |rt: &mut Runtime<App>, key: &str, dy: f32| {
        let ([x, y, w, h], from) = (rt.presented(key).unwrap_or_else(|| panic!("{key} is shown")).0, along(rt));
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        rt.pointer_move(x, y);
        for _ in 0..4 { let mut e = rune::WheelEvent::new(0.0, dy); (e.x, e.y, e.notch, e.ticks) = (x, y, true, Some(dy / 60.0)); rt.wheel_event(e); rt.frame(1.0 / 60.0); }
        run(rt, 60);
        along(rt) - from
    };
    let chosen = rt.state.active;
    let over_tabs = turn(&mut rt, "tabs", 60.0); turn(&mut rt, "tabs", -60.0);
    for key in ["tabs", "new", "all-notes", "history", "more"] {
        let (left, right) = (turn(&mut rt, key, 60.0), turn(&mut rt, key, -60.0));
        assert!(left < -100.0 && right > 100.0, "the wheel over {key} moved {left}, then {right}");
        assert!((left - over_tabs).abs() < 2.0, "as far over {key} as over the tabs: {left}, {over_tabs}");
    }
    assert_eq!(rt.state.active, chosen, "the wheel only looks along the row");
    let _ = std::fs::remove_dir_all(&d);
}
#[test] fn the_middle_button_closes_a_tab() {
    let d = dir("middle");
    let mut rt = asking(&d, vec![]);
    rt.state.set.ask = Ask::Never;
    let ids = several(&mut rt, &["one", "two", "three", "four", "five"]);
    run(&mut rt, 60);
    let middle = |rt: &mut Runtime<App>, key: String| {
        let [x, y, w, h] = rt.presented(&key).unwrap_or_else(|| panic!("{key} is shown")).0;
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        rt.pointer_move(x, y); rt.button_down(x, y, rune::PointerButton::Middle); rt.button_up(x, y, rune::PointerButton::Middle); run(rt, 60);
    };
    rt.update(|s, tx| s.select(ids[4], tx)); run(&mut rt, 30);
    middle(&mut rt, format!("tab-{}", ids[0]));
    assert!(!order(&rt).contains(&ids[0]) && rt.state.active == ids[4], "a tab in the background closes, and the note shown stays");
    middle(&mut rt, format!("x-{}", ids[1]));
    assert!(!order(&rt).contains(&ids[1]), "over its close button too");
    middle(&mut rt, format!("tab-{}", ids[4]));
    assert!(!order(&rt).contains(&ids[4]), "and the tab shown");
    rt.update(|s, _| s.set.shelf = true); run(&mut rt, 60);
    middle(&mut rt, format!("row-{}", ids[2]));
    assert!(!order(&rt).contains(&ids[2]), "and a note in the shelf");
    rt.update(|s, _| { s.set.shelf = false; s.set.ask = Ask::Notes }); run(&mut rt, 60);
    middle(&mut rt, format!("tab-{}", ids[3]));
    assert!(order(&rt).contains(&ids[3]) && rt.state.asking.is_some(), "a note with text still asks first");
    let _ = std::fs::remove_dir_all(&d);
}

#[test] fn many_notes_can_be_picked_with_the_arrows() {
    let d = dir("many");
    let mut rt = start(&d, vec![]);
    for i in 0..30 { press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, &format!("note {i} word")); }
    run(&mut rt, 60);
    rt.click("all-notes"); run(&mut rt, 30);
    assert!(rt.state.panel == Some(Panel::History) && rt.state.hits.len() >= 30);
    for _ in 0..3 { press(&mut rt, Key::Down, Mods::default()); }
    press(&mut rt, Key::Up, Mods::default());
    let want = rt.state.hits[2].id;
    press(&mut rt, Key::Enter, Mods::default()); run(&mut rt, 30);
    assert!(rt.state.panel.is_none() && rt.state.active == want);
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
/// Not a pass or fail: what keeps the window busy after a tab switch. `cargo test busy -- --ignored --nocapture`
#[test] #[ignore] fn busy_after_a_tab_switch() {
    let d = dir("busy");
    let mut rt = start(&d, vec![]);
    for _ in 0..30 { press(&mut rt, Key::Command('t'), ctrl()); typed(&mut rt, "some words"); }
    run(&mut rt, 120);
    for name in ["tab", "letter"] {
        if name == "tab" { rt.key(KeyEvent { key: Key::Tab, mods: Mods { ctrl: true, ..Mods::default() } }); } else { rt.key(KeyEvent { key: Key::Text("x".into()), mods: Mods::default() }); }
        let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
        let mut n = 1; rt.frame(1.0 / 160.0);
        while rt.animating() && n < 400 { for r in rt.animating_reasons() { *seen.entry(r.to_string()).or_default() += 1; } rt.frame(1.0 / 160.0); n += 1; }
        println!("{name}: {n} frames {seen:?}");
    }
    rt.state.finish();
    std::fs::remove_dir_all(&d).unwrap();
}
/// A slow disk: the newest text hasn't landed yet when the note is opened or searched again.
#[test] fn a_note_reopens_with_its_newest_text_before_the_disk_has_it() {
    let d = dir("slow");
    let mut rt = start(&d, vec![]);
    typed(&mut rt, "old words");
    let id = rt.state.active;
    press(&mut rt, Key::Command('w'), ctrl()); run(&mut rt, 20);
    rt.state.finish();
    assert!(rt.state.waiting(id).is_none(), "written, so nothing waits");
    rt.state.wait_for_disk(id, "newest words");
    press(&mut rt, Key::Command('p'), ctrl()); typed(&mut rt, "newest");
    assert_eq!(rt.state.hits.len(), 1);
    press(&mut rt, Key::Enter, Mods::default()); run(&mut rt, 20);
    assert_eq!(body(&rt), "newest words");
    let _ = std::fs::remove_dir_all(&d);
}
#[test] fn the_status_bar_shows_what_is_picked() {
    let d = dir("status");
    let f = d.join("sizes.txt"); std::fs::create_dir_all(&d).unwrap(); std::fs::write(&f, "one\r\ntwo\r\n").unwrap();
    let mut rt = start(&d.join("home"), vec![f.clone()]);
    assert_eq!(rt.state.counts.bytes as u64, std::fs::metadata(&f).unwrap().len());
    assert!(rt.presented("path").is_none(), "the path is off until picked");
    rt.state.set.status.path = true; let _ = rt.update(|_, _| {}); run(&mut rt, 2);
    assert!(rt.presented("path").is_some());
    for (_, part) in crate::store::StatusBar::PARTS { let s = &mut rt.state.set.status; *part(s) = false; }
    let _ = rt.update(|_, _| {}); run(&mut rt, 30);
    assert!(rt.presented("status").unwrap().0[3] < 10.0 && rt.presented("lang").is_none(), "no bar when nothing is picked");
    let _ = std::fs::remove_dir_all(&d);
}
#[test] fn sizes_match_the_file_that_would_be_saved() {
    use crate::files::{Enc, encode, size, size_text};
    for e in [Enc::Utf8, Enc::Utf8Bom, Enc::Utf16Le, Enc::Utf16Be] { for s in ["", "one\ntwo\n", "\u{986}\u{9ae}\u{9bf} \u{1f642}\n"] {
        assert_eq!(size(s, e, false), encode(s, e).len().max(size("", e, false)));
        assert_eq!(size(s, e, true), encode(&s.replace('\n', "\r\n"), e).len().max(size("", e, false)));
    } }
    assert_eq!([0, 1, 1023, 1536, 5 << 20].map(size_text), ["0 bytes", "1 byte", "1023 bytes", "1.5 KB", "5.0 MB"]);
}
/// The bar is off at first, and its items do what the keys do.
#[test] fn the_menu_bar_can_be_switched_on() {
    if crate::os::MAC { return; }
    let d = dir("menubar");
    let mut rt = start(&d, vec![]);
    assert!(rt.presented("menu-row").is_none());
    rt.state.set.menu_bar = true; let _ = rt.update(|_, _| {}); run(&mut rt, 4);
    assert!(rt.presented("menu-row").unwrap().0[1] < rt.presented("bar").unwrap().0[1], "the menus are above the tabs");
    typed(&mut rt, "words");
    rt.click_by_role("menuitem", "File"); run(&mut rt, 20);
    assert!(rt.state.bar.is_open());
    press(&mut rt, Key::Escape, Mods::default()); run(&mut rt, 20);
    assert!(!rt.state.bar.is_open());
    press(&mut rt, Key::Text("!".into()), Mods::default());
    assert_eq!(body(&rt), "words!", "typing goes on in the note afterwards");
    let _ = std::fs::remove_dir_all(&d);
}
#[test] fn compact_makes_the_bars_slimmer_and_is_remembered() {
    let d = dir("compact");
    let mut rt = start(&d, vec![]);
    let high = |rt: &Runtime<App>| ["bar", "status"].map(|k| rt.presented(k).unwrap().0[3]);
    let usual = high(&rt);
    press(&mut rt, Key::Command(','), ctrl()); run(&mut rt, 20);
    rt.click_by_role("radio", "Compact"); run(&mut rt, 20);
    let slim = high(&rt);
    assert!(slim[0] < usual[0] && slim[1] < usual[1], "{usual:?} to {slim:?}");
    rt.state.finish();
    assert!(start(&d, vec![]).state.set.compact);
    let _ = std::fs::remove_dir_all(&d);
}
