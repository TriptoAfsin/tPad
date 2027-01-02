//! Settings: a list of sections beside the one that is open, laid out like Kitab Reader's.
use super::*;

/// A section, its name and picture, and what the search box finds in it.
const PAGES: [(Panel, &str, &Icon, &[&str]); 8] = [
    (Panel::Settings, "Appearance", &ic::SUN, &["Mode: System, Light or Dark", "Light theme", "Dark theme", "Accent colour", "New theme (JSON)", "Themes folder", "Tabs or shelf", "Interface size", "Spacing", "Compact mode", "Menu bar"]),
    (Panel::Editor, "Editor", &ic::CASE, &["Font", "Text size", "Zoom", "Word wrap", "Line numbers", "Check spelling", "Status bar", "File size", "File path", "Tab width", "Tabs or spaces", "Scrolling"]),
    (Panel::Window, "Window", &ic::TOP, &["Always on top", "Show or hide from anywhere", "Global shortcut"]),
    (Panel::Menu, "Right-click menu", &ic::LINES, &["Customise the right-click menu", "Cut, copy and paste as rows", "Context menu"]),
    (Panel::Notes, "Notes", &ic::NOTE, &["Where notes are saved", "Notes folder", "Clear history", "Reopen closed notes", "Ask before closing a tab"]),
    (Panel::Types, "File types", &ic::FOLDER, &["Open files with tPad", "Open with", "Default app for text files", "File icons"]),
    (Panel::Keys, "Shortcuts", &ic::KEYS, &["Keyboard shortcuts"]),
    (Panel::About, "About", &ic::INFO, &["Version", "Source code", "Report a problem", "Licence"]),
];
pub fn strong(l: &Look, s: &str, size: f32) -> El { text(s.to_string()).font(TextStyle { size, weight: 600.0, line_height: size * 1.4, ..l.k.ty.body }).color(l.text) }
fn title(l: &Look, s: &str) -> El { strong(l, s, 14.0) }
fn section(l: &Look, name: &str, body: impl IntoIterator<Item = El>) -> El {
    body.into_iter().fold(col().w_full().gap(10.0).child(title(l, name)), |c, e| c.child(e))
}
/// One setting: a picture, what it does in plain words, and its control.
fn card(l: &Look, i: &'static Icon, name: &str, what: impl Into<String>, control: Option<El>) -> El {
    let r = row().w_full().min_h(60.0).px(16.0).py(11.0).gap(14.0).center_y().radius(12.0).fill(l.panel).border(1.0, l.line)
        .child(rune::icon(i, 18.0).color(l.muted))
        .child(col().grow(1.0).min_w(0.0).gap(3.0).child(l.label(name)).child(l.note(what).wrap()));
    match control { Some(c) => r.child(c), None => r }
}
/// A setting that is on or off. The whole card turns it, so the whole card lights under the pointer.
fn toggle(l: &Look, i: &'static Icon, name: &'static str, what: &str, on: bool, f: fn(&mut App)) -> El {
    card(l, i, name, what, Some(switch(l, name, on, f))).key(format!("card-{name}")).hover_border(l.faint).on_press(move |s: &mut App, tx: &mut Tx| { f(s); s.mark_settings(tx) })
}
fn switch(l: &Look, name: &'static str, on: bool, f: fn(&mut App)) -> El {
    Switch::new(on).label(name).hide_label().key(name).on_toggle_tx(move |s: &mut App, tx| { f(s); s.mark_settings(tx) }).build(&l.k)
}
/// Two or three choices side by side. The highlight slides to the one that is picked.
fn choice(l: &Look, key: &str, all: &[(&'static str, bool, fn(&mut App))]) -> El {
    const ONE: f32 = 72.0;
    const GAP: f32 = 2.0;
    let mut r = row().key(key.to_string()).padding(3.0).gap(GAP).radius(9.0).fill(l.panel).border(1.0, l.line);
    if let Some(i) = all.iter().position(|c| c.1) { r = r.child(el().key("pill").absolute(3.0, 3.0).size(ONE, 26.0).radius(6.0).fill(l.hover).offset(i as f32 * (ONE + GAP), 0.0).offset_motion(SLIDE)); }
    all.iter().fold(r, |r, (name, on, f)| {
        let (on, f) = (*on, *f);
        r.child(row().key(format!("{key}-{name}")).size(ONE, 26.0).center().radius(6.0).role("radio").checked(on).label(*name).focusable(true).hover_group()
            .on_press(move |s: &mut App, tx: &mut Tx| { f(s); s.mark_settings(tx) }).child(l.label(*name).color(if on { l.text } else { l.muted }).group_color(l.text)))
    })
}
/// The parts of the status bar, each on or off.
fn parts(s: &App, l: &Look) -> El {
    let mut now = s.set.status.clone();
    store::StatusBar::PARTS.iter().fold(row().key("status-parts").w_full().flex_wrap().gap(8.0), |r, (name, part)| {
        let (on, part) = (*part(&mut now), *part);
        r.child(chip(l, name, on, move |s| *part(&mut s.set.status) ^= true))
    })
}
/// The rows of the right-click menu, each a chip that leaves it in or takes it out.
fn menu_parts(s: &App, l: &Look) -> El {
    MENU_PARTS.iter().filter(|n| **n != "Print" || os::PRINTS).fold(row().key("menu-parts").w_full().flex_wrap().gap(8.0), |r, name| {
        let on = !s.set.menu_hide.iter().any(|h| h == name);
        r.child(chip(l, name, on, move |s| if on { s.set.menu_hide.push(name.to_string()) } else { s.set.menu_hide.retain(|h| h != name) }))
    })
}
fn chip(l: &Look, name: &'static str, on: bool, f: impl Fn(&mut App) + 'static) -> El {
    row().key(format!("part-{name}")).hover_group().h(32.0).pl(9.0).pr(12.0).gap(7.0).center_y().radius(8.0).border(1.0, if on { l.accent } else { l.line }).fill(l.panel).hover_fill(l.hover).press_scale(0.97)
        .role("checkbox").checked(on).label(name).focusable(true).on_press(move |s: &mut App, tx: &mut Tx| { f(s); s.mark_settings(tx) })
        .child(rune::icon(if on { &ic::TICK } else { &ic::PLUS }, 14.0).color(if on { l.accent } else { l.muted })).child(l.label(name).color(if on { l.text } else { l.muted }).group_color(l.text))
}
fn right_click(s: &App, l: &Look) -> El {
    let all = s.set.menu_hide.is_empty() && s.set.menu_edit == EditRow::Icons;
    col().w_full().gap(26.0)
        .child(section(l, "Cut, copy, paste and select all", [card(l, &ic::CUT, "Shown as", "A row of icons at the top, or ordinary rows with their shortcuts.", Some(choice(l, "menu-edit", &[("Icons", s.set.menu_edit == EditRow::Icons, |s| s.set.menu_edit = EditRow::Icons), ("Rows", s.set.menu_edit == EditRow::Rows, |s| s.set.menu_edit = EditRow::Rows), ("Hidden", s.set.menu_edit == EditRow::Hidden, |s| s.set.menu_edit = EditRow::Hidden)])))]))
        .child(section(l, "Everything else", [l.note("Press one to take it out of the menu, or put it back. Each still shows up only where it can be used, such as on selected text.").wrap(), menu_parts(s, l)]))
        .children((!all).then(|| row().child(words(l, "Back to the usual menu", "menu-reset", |s, tx| { s.set.menu_hide.clear(); s.set.menu_edit = EditRow::Icons; s.mark_settings(tx) }))))
}
/// A theme as a small window wearing it.
fn theme_card(l: &Look, th: &Theme, on: bool, dark: bool) -> El {
    let bar = |w: f32, h: f32, colour: &str| el().size(w, h).radius(h / 2.0).fill(c(colour));
    let tabs = row().w_full().h(18.0).px(7.0).gap(5.0).center_y().child(bar(30.0, 6.0, &th.accent)).child(bar(20.0, 5.0, &th.faint)).child(bar(20.0, 5.0, &th.faint));
    let words = |a: (f32, &str), b: (f32, &str)| row().gap(4.0).child(bar(a.0, 4.0, a.1)).child(bar(b.0, 4.0, b.1));
    let page = col().w_full().grow(1.0).padding(9.0).gap(6.0).radius(6.0).fill(c(&th.bg)).border(1.0, c(&th.line))
        .child(bar(52.0, 5.0, &th.head)).child(words((26.0, &th.key), (58.0, &th.text))).child(words((70.0, &th.text), (24.0, &th.str))).child(words((34.0, &th.num), (40.0, &th.muted)));
    let mini = col().group_scale(1.02).w_full().h(88.0).px(5.0).pb(5.0).radius(8.0).fill(c(&th.panel)).child(tabs).child(page);
    let name = th.name.clone();
    let mut foot = row().w_full().h(30.0).px(6.0).center_y().child(l.label(&th.name).grow(1.0).min_w(0.0));
    if on { foot = foot.child(rune::icon(&ic::TICK, 14.0).color(l.accent)); }
    let e = col().key(format!("theme-{}", th.name)).w(198.0).padding(7.0).radius(12.0).border(if on { 1.5 } else { 1.0 }, if on { l.accent } else { l.line }).role("radio").checked(on).focusable(true).label(&th.name).press_scale(0.98)
        .on_press(move |s: &mut App, tx: &mut Tx| s.pick_theme(name.clone(), dark, tx)).child(mini).child(foot);
    if on { e } else { e.hover_group().hover_fill(l.hover).hover_border(l.faint) }
}
fn appearance(s: &App, cx: &mut Cx<App>, l: &Look) -> El {
    let (dark, windows) = (cx.system_dark(), rgb(cx.accent()));
    let themes = |dark: bool| {
        let want = if dark { &s.set.dark } else { &s.set.light };
        s.themes.iter().filter(|t| t.dark() == dark).fold(row().w_full().flex_wrap().gap(10.0), |r, th| r.child(theme_card(l, th, &th.name == want, dark)))
    };
    let mode = choice(l, "mode", &[("System", s.set.mode == Mode::System, |s| s.set.mode = Mode::System), ("Light", s.set.mode == Mode::Light, |s| s.set.mode = Mode::Light), ("Dark", s.set.mode == Mode::Dark, |s| s.set.mode = Mode::Dark)]);
    let view = choice(l, "view-as", &[("Tabs", !s.set.shelf, |s| s.set.shelf = false), ("Shelf", s.set.shelf, |s| s.set.shelf = true)]);
    let at = |up: bool| UI_SIZES.iter().any(|k| if up { *k > s.ui_size() + 0.01 } else { *k < s.ui_size() - 0.01 });
    let step = |i, help: &str, key: &str, up: bool| l.icon(i, help, "", false, move |s, tx| s.resize_ui(up, tx)).key(key.to_string()).opacity(if at(up) { 1.0 } else { 0.35 });
    let size = row().gap(4.0).center_y().child(step(&ic::MINUS, "Smaller interface", "ui-less", false)).child(row().w(44.0).center().child(l.label(format!("{:.0}%", s.ui_size() * 100.0)))).child(step(&ic::PLUS, "Larger interface", "ui-more", true));
    let own = row().gap(8.0).child(words(l, "New theme (JSON)", "new-theme", move |s, tx| s.new_theme(dark, windows, tx))).child(words(l, "Open themes folder", "themes", |s, tx| { let d = s.themes_dir(); let _ = std::fs::create_dir_all(&d); show_folder(s, &d, tx) }));
    // The themes in use now come first.
    let (light, night) = (section(l, "Light theme", [themes(false)]), section(l, "Dark theme", [themes(true)]));
    let on_dark = match s.set.mode { Mode::System => dark, m => m == Mode::Dark };
    let (first, second) = if on_dark { (night, light) } else { (light, night) };
    col().w_full().gap(26.0)
        .child(section(l, "Layout", [card(l, &ic::SUN, "Mode", format!("System follows {} between your light and dark theme.", os::NAME), Some(mode)), card(l, &ic::SHELF, "Open notes", "Tabs along the top, or a list down the side.", Some(view)), card(l, &ic::RESIZE, "Interface size", "Makes everything in the window larger or smaller, notes included.", Some(size)),
            card(l, &ic::LINES, "Spacing", "Compact makes the tabs, lists and bars slimmer, so more of your note fits.", Some(choice(l, "spacing", &[("Normal", !s.set.compact, |s| s.set.compact = false), ("Compact", s.set.compact, |s| s.set.compact = true)])))]
            .into_iter().chain((!os::MAC).then(|| toggle(l, &ic::MENUBAR, "Menu bar", "File, Edit, View and Help in a row above the tabs.", s.set.menu_bar, |s| s.set.menu_bar ^= true)))))
        .child(section(l, "Accent", [accent(s, windows, dark, l)]))
        .child(first).child(second)
        .child(section(l, "Your own themes", [l.note("A theme is a small JSON file. It changes the window as soon as you save it.").wrap(), own]))
}
fn editor(s: &App, l: &Look) -> El {
    let zoom = row().gap(4.0).center_y().child(l.note(format!("{:.0}%", s.set.zoom * 100.0))).child(words(l, "Reset", "zoom-reset", |s, tx| { s.set.zoom = 1.0; s.mark_settings(tx) }));
    col().w_full().gap(26.0)
        .child(section(l, "Font", [font(s, l), card(l, &ic::SEARCH, "Zoom", format!("The text of your notes: {0} with + or -, or {0} and the mouse wheel.", os::caps("Ctrl+S")[0]), Some(zoom))]))
        .child(section(l, "Writing", [
            toggle(l, &ic::JOIN, "Word wrap", "Long lines continue on the next row.", s.set.wrap, |s| s.set.wrap ^= true),
            toggle(l, &ic::SORT, "Line numbers", "Shown beside each line.", s.set.numbers, |s| s.set.numbers ^= true),
            toggle(l, &ic::SPELL, "Check spelling", if os::WINDOWS { "Uses the languages installed in Windows. Nothing is sent anywhere." } else { "Uses the dictionaries on this computer. Nothing is sent anywhere." }, s.set.spell, |s| s.set.spell ^= true)]))
        .child(section(l, "Indenting", [
            card(l, &ic::INDENT, "Tab width", "How far one Tab goes.", Some(choice(l, "tab", &[("2", s.set.tab == 2, |s| s.set.tab = 2), ("4", s.set.tab == 4, |s| s.set.tab = 4), ("8", s.set.tab == 8, |s| s.set.tab = 8)]))),
            card(l, &ic::KEYS, "The Tab key types", "Text that is already there stays as it is.", Some(choice(l, "tabs", &[("Spaces", !s.set.tabs, |s| s.set.tabs = false), ("Tabs", s.set.tabs, |s| s.set.tabs = true)])))]))
        .child(section(l, "Status bar", [l.note("What the bar at the bottom shows. Turn everything off and the bar goes too.").wrap(), parts(s, l)]))
        .child(section(l, "Scrolling", [
            toggle(l, &ic::SPEED, "Speed up on long scrolls", "Keep the wheel turning and each notch goes further, up to four times.", s.set.speed_up, |s| s.set.speed_up ^= true)].into_iter()
            // Linux pastes with the middle button, and Macs leave it alone.
            .chain(os::WINDOWS.then(|| card(l, &ic::MOUSE, "Middle button", "Click it and move the mouse to scroll, or hold it and drag. Any click stops.", None)))))
}
fn window(s: &App, l: &Look) -> El {
    let all = std::iter::once(("Off".to_string(), "")).chain(crate::desk::HOTKEYS.iter().map(|k| (os::keys(k), *k)));
    let keys = all.fold(row().key("hotkeys").w_full().flex_wrap().gap(8.0), |r, (name, k)| {
        let on = s.set.hotkey == k;
        r.child(row().key(format!("hotkey-{k}")).hover_group().h(32.0).px(12.0).center_y().radius(8.0).border(1.0, if on { l.accent } else { l.line }).fill(l.panel).hover_fill(l.hover).press_scale(0.97).role("radio").checked(on).label(&name).focusable(true)
            .on_press(move |s: &mut App, tx: &mut Tx| { s.set.hotkey = k.into(); crate::desk::hotkey(k); s.mark_settings(tx) }).child(l.label(name).color(if on { l.text } else { l.muted }).group_color(l.text)))
    });
    col().w_full().gap(26.0)
        .child(section(l, "Window", [toggle(l, &ic::TOP, "Always on top", if cfg!(target_os = "linux") { "tPad stays above other windows. Some Wayland desktops don't allow it." } else { "tPad stays above other windows." }, s.set.on_top, |s| s.set.on_top ^= true)]))
        .child(section(l, "Show or hide from anywhere", [l.note("These keys bring tPad to the front from any program, and put it away again. They work while tPad is open.").wrap(), keys]))
}
fn show_folder(s: &mut App, d: &std::path::Path, tx: &mut Tx) { if tx.reveal_path(d).is_err() { s.say("Couldn't open the folder", Some(tx)) } }
fn notes(s: &App, l: &Look) -> El {
    let n = s.closed.len();
    let closed = match n { 0 => "There are no closed notes.".to_string(), 1 => "1 closed note, kept until you clear it.".into(), _ => format!("{n} closed notes, kept until you clear them.") };
    let clear = (n > 0).then(|| words(l, if s.clear_armed { "Delete for good?" } else { "Clear history" }, "clear", |s, tx| s.clear_history(tx)));
    let open = words(l, "Open folder", "notes-folder", |s, tx| { let d = s.themes_dir(); let d = d.parent().unwrap_or(&d).to_path_buf(); show_folder(s, &d, tx) });
    col().w_full().gap(26.0)
        .child(section(l, "Saving", [
            card(l, &ic::CHECK, "Saved as you type", "A moment after you pause, on this computer only. You never have to press save.", None),
            card(l, &ic::FOLDER, "Notes folder", "One plain text file for each note.", Some(open))]))
        .child(section(l, "Closing a tab", [
            card(l, &ic::CLOSE, "Ask first", match s.set.ask { store::Ask::Notes => "For every note that isn't saved as a file, and for files with unsaved changes.", store::Ask::Files => "Only for files with unsaved changes, and private notes.", store::Ask::Never => "Never. Notes go to history, and private notes are gone." },
                Some(choice(l, "ask", &[("Notes", s.set.ask == store::Ask::Notes, |s| s.set.ask = store::Ask::Notes), ("Files", s.set.ask == store::Ask::Files, |s| s.set.ask = store::Ask::Files), ("Never", s.set.ask == store::Ask::Never, |s| s.set.ask = store::Ask::Never)])))]))
        .child(section(l, "History", [
            card(l, &ic::HISTORY, "Closed notes", closed, clear),
            card(l, &ic::GHOST, "Private notes", "Right-click a note and choose \u{201c}Don't remember this note\u{201d}. It is never written to disk.", None)]))
}
/// How to open files with tPad: a button on Windows, and a few words elsewhere, where installing it is enough.
#[cfg(windows)]
fn setup(s: &App, l: &Look) -> Vec<El> {
    use crate::assoc::State;
    let default = || card(l, &ic::CHECK, "Make it the default", "Windows asks you to choose: pick tPad for each kind of file, and its icon follows.", Some(words(l, "Open Windows settings", "types-default", |s, tx| if !crate::assoc::choose_defaults() { s.say("Couldn't open Windows settings", Some(tx)) })));
    if os::package().is_some() { return vec![card(l, &ic::OPEN, "Open files with tPad", "tPad is in \u{201c}Open with\u{201d} for the files below. The Microsoft Store set that up.", None), default()]; }
    let (what, name) = match s.types {
        State::Off => ("Adds tPad to \u{201c}Open with\u{201d} in Explorer, and to Windows' list of default apps. Only for you, and you can undo it here.".to_string(), "Set up"),
        State::On => ("tPad is in \u{201c}Open with\u{201d} for the files below.".into(), "Remove"),
        State::Elsewhere => (format!("Set up by a tPad in another folder. Use the one in {} instead?", crate::assoc::folder()), "Use this one"),
    };
    let mut setup = vec![card(l, &ic::OPEN, "Open files with tPad", what, Some(words(l, name, "types-setup", |s, tx| s.set_up_types(tx))))];
    if s.types == State::On {
        setup.push(default());
    }
    setup
}
#[cfg(not(windows))]
fn setup(_: &App, l: &Look) -> Vec<El> {
    let how = if os::MAC { "In Finder, right-click a file and choose Open With. To always use tPad, pick it under Get Info, then Change All." } else { "In your file manager, right-click a file and choose Open With. tPad is in that list once it is installed." };
    vec![card(l, &ic::OPEN, "Open files with tPad", how, None)]
}
fn types(s: &App, l: &Look) -> El {
    let list = crate::assoc::KINDS.iter().enumerate().fold(col().w_full().px(16.0).py(4.0).radius(12.0).fill(l.panel).border(1.0, l.line), |b, (i, k)| {
        let ends = k.ends.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join("  ");
        let r = row().w_full().py(9.0).gap(14.0).center_y().child(el().size(24.0, 24.0).pixels(picture(i))).child(col().grow(1.0).min_w(0.0).gap(3.0).child(l.label(k.name)).child(l.note(ends).wrap()));
        b.child(if i == 0 { r } else { r.border_sides([1.0, 0.0, 0.0, 0.0], l.line) })
    });
    col().w_full().gap(26.0).child(section(l, "Opening files", setup(s, l))).child(section(l, "Kinds of file", [list]))
}
fn picture(i: usize) -> &'static rune::Pixels {
    static ALL: std::sync::OnceLock<Vec<rune::Pixels>> = std::sync::OnceLock::new();
    &ALL.get_or_init(|| (0..crate::assoc::KINDS.len()).map(crate::assoc::picture).collect())[i]
}
fn shortcuts(l: &Look) -> El {
    KEYS.iter().fold(col().w_full().gap(22.0), |body, (group, rows)| body.child(section(l, group, [
        rows.iter().enumerate().fold(col().w_full().px(16.0).py(4.0).radius(12.0).fill(l.panel).border(1.0, l.line), |b, (i, (what, keys))| {
            let caps = os::caps(keys).into_iter().fold(row().gap(3.0), |r, k| r.child(row().h(20.0).px(6.0).center().radius(5.0).border(1.0, l.line).fill(l.raised).child(l.note(k))));
            let r = row().w_full().h(36.0).center_y().child(l.label(*what).grow(1.0).min_w(0.0)).child(caps);
            b.child(if i == 0 { r } else { r.border_sides([1.0, 0.0, 0.0, 0.0], l.line) })
        })])))
}
/// Opens one of tPad's pages in the browser.
pub fn visit(s: &mut App, page: &str, tx: &mut Tx) { if tx.open_url(&format!("{HOME}{page}")).is_err() { s.say("Couldn't open your browser", Some(tx)) } }
fn about(l: &Look) -> El {
    let open = |name: &str, key: &str, page: &'static str| words(l, name, key, move |s, tx| visit(s, page, tx));
    col().w_full().gap(26.0)
        .child(row().w_full().gap(18.0).center_y().child(el().key("mark").size(64.0, 64.0).pixels(mark()))
            .child(col().grow(1.0).min_w(0.0).gap(2.0).child(strong(l, "tPad", 22.0)).child(l.note(concat!("Version ", env!("CARGO_PKG_VERSION"))))))
        .child(col().w_full().gap(4.0).child(strong(l, TAGLINE, 15.0)).child(l.note(SUBTITLE).wrap()))
        .child(section(l, "Links", [
            card(l, &ic::CODE, "Source code", "Built with Rust and Rune.", Some(open("Open", "source", ""))),
            card(l, &ic::INFO, "Report a problem", "Opens the list of issues on GitHub.", Some(open("Report", "report", "/issues"))),
            card(l, &ic::BOOK, "Licence", "Free and open source, under the MIT licence.", Some(open("Read", "licence", "/blob/main/LICENSE")))]))
}
/// Every setting whose name has the words in the search box.
fn found(s: &App, l: &Look) -> El {
    let q = s.set_q.text.trim().to_lowercase();
    let mut list = col().w_full().gap(8.0);
    let mut any = false;
    for (page, name, i, has) in PAGES {
        for what in has.iter().filter(|w| w.to_lowercase().contains(&q) || name.to_lowercase().contains(&q)) {
            any = true;
            list = list.child(card(l, i, what, name, None).key(format!("found-{what}")).hover_fill(l.hover).hover_border(l.faint).role("button").label(*what).focusable(true).on_press(move |s: &mut App, _: &mut Tx| s.settings_page(page)));
        }
    }
    if any { list } else { list.child(l.note(format!("No setting matches \u{201c}{}\u{201d}", s.set_q.text.trim()))) }
}
pub fn dialog(s: &App, page: Panel, cx: &mut Cx<App>, l: &Look, layer: &mut Vec<El>) {
    let (w, h) = ((cx.window_width() * 0.94).min(900.0), (cx.window_height() * 0.9).min(600.0));
    let (slim, searching) = (w < 560.0, !s.set_q.text.trim().is_empty());
    let mut rail = col().key("rail").w(if slim { 52.0 } else { 208.0 }).h_full().padding(if slim { 8.0 } else { 10.0 }).gap(2.0).fill(l.panel).corners([15.0, 0.0, 0.0, 15.0]).border_sides([0.0, 1.0, 0.0, 0.0], l.line);
    if !slim {
        rail = rail.child(title(l, "Settings").px(10.0).pt(8.0).pb(10.0))
            .child(row().w_full().pb(8.0).child(field(l, &s.set_q, "settings-q", "Search settings", |s| &mut s.set_q, |_, _| {}, |_, _| {}).grow(1.0)));
    }
    let mut list = col().w_full().gap(2.0);
    if let Some(i) = PAGES.iter().position(|p| p.0 == page).filter(|_| !searching) { list = list.child(el().key("pill").pin(Some(0.0), Some(0.0), Some(0.0), None).h(34.0).radius(8.0).fill(l.raised).border(1.0, l.line).offset(0.0, i as f32 * 36.0).offset_motion(SLIDE)); }
    for (p, name, i, _) in PAGES {
        let on = p == page && !searching;
        let mut r = row().key(format!("page-{name}")).hover_group().w_full().h(34.0).px(10.0).gap(10.0).center_y().radius(8.0).role("tab").label(name).checked(on).focusable(true).on_press(move |s: &mut App, _: &mut Tx| s.settings_page(p))
            .child(rune::icon(i, 16.0).color(if on { l.accent } else { l.muted }).group_color(if on { l.accent } else { l.text }));
        if !slim { r = r.child(l.label(name).color(if on { l.text } else { l.muted }).group_color(l.text)); } else { r = r.help(name); }
        list = list.child(if on { r } else { r.hover_fill(l.hover) });
    }
    rail = rail.child(list);
    let name = PAGES.iter().find(|p| p.0 == page).map_or("Settings", |p| p.1);
    let body = if searching { found(s, l) } else { match page { Panel::Editor => editor(s, l), Panel::Notes => notes(s, l), Panel::Window => window(s, l), Panel::Menu => right_click(s, l), Panel::Types => types(s, l), Panel::Keys => shortcuts(l), Panel::About => about(l), _ => appearance(s, cx, l) } };
    let head = row().w_full().h(56.0).pl(24.0).pr(14.0).center_y().border_sides([0.0, 0.0, 1.0, 0.0], l.line).child(strong(l, if searching { "Search" } else { name }, 15.0).grow(1.0))
        .child(l.icon(&ic::CLOSE, "Close settings", "Esc", false, move |s, tx| s.toggle_panel(page, tx)).key("settings-close"));
    // Keyed by section, so each one starts at its top and rises in.
    let main = col().grow(1.0).min_w(0.0).h_full().child(head)
        .child(col().key(format!("body-{}", if searching { "Search" } else { name })).w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).scroll_edge_fade(16.0)
            .child(col().key("inner").w_full().px(24.0).py(22.0).child(body).transition(Transition::offset(0.0, 6.0))));
    Dialog::new("settings-box", "Settings").header(false).open(true).width(w).height(h).child(row().w_full().h(h).child(rail).child(main))
        .on_close_tx(move |s: &mut App, tx| if s.panel == Some(page) { s.toggle_panel(page, tx) }).build(&l.k, layer);
}
