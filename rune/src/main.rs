#![cfg_attr(windows, windows_subsystem = "windows")]
//! tPad: a fast, light notepad for notes, code and quick thoughts.
mod app; mod assoc; mod desk; mod files; mod fonts; mod icons; mod lang; mod menus; mod os; mod store; mod textops; mod themes; mod ui;
use rune::{AppSpec, CpuFirst, Titlebar, WindowPlacement};
use store::Frame;

fn main() {
    if assoc::from_args(std::env::args().skip(1)) { return; }
    // A second launch hands its files to the window that's already open.
    let headless = std::env::args().any(|a| a == "--snap" || a == "--tree");
    let id = std::env::var("TPAD_HOME").map_or("tpad".into(), |h| format!("tpad-{:x}", files::hash(h.as_bytes())));
    if !headless && !rune::single_instance(&id) { return; }
    let spec = AppSpec {
        min_size: Some((420.0, 320.0)),
        families: (os::SANS, os::MONO),
        on_key: Some(|s: &mut app::App, e, tx| s.key(e, tx)),
        poll: Some(|s: &mut app::App, now, tx| s.poll(now, tx)),
        // States for `--snap out.png --scene name`, with TPAD_HOME pointing at sample notes.
        scenes: &[
            ("shelf", |s| s.set.shelf = true),
            ("menu", |s| { let n = s.cur().doc.text.find('\n').unwrap_or(0); s.cur_mut().doc.set_selection(0, n); s.open_menu((300.0, 90.0), app::MenuKind::Editor); s.menu.as_mut().unwrap().sub = Some("Change case"); }),
            ("tab-menu", |s| { let id = s.active; s.open_menu((120.0, 30.0), app::MenuKind::Tab(id)) }),
            ("find", |s| { s.find.open = true; s.find.replace = true; s.find.q = rune::TextEdit::new("the"); s.refresh() }),
            ("history", |s| { s.show_history(); s.query = rune::TextEdit::new("region"); s.search() }),
            ("settings", |s| s.panel = Some(app::Panel::Settings)),
            ("menu-bar", |s| { s.set.menu_bar = true; s.set.status.path = true; s.active = s.notes[1].meta.id; s.load_all(); s.cur_mut().meta.path = Some("D:/work/api/config.json".into()); s.bar.set_open_menu(Some("menus-menu-View")) }),
            ("on-top", |s| { s.set.on_top = true; s.set.bar.on_top = true }), ("more", |s| { s.set.on_top = true; s.open_menu((0.0, 0.0), app::MenuKind::More) }), ("ask", |s| { s.cur_mut().meta.path = Some("C:/work/release.md".into()); s.cur_mut().meta.dirty = true; s.asking = Some(app::Asking { ids: vec![s.active], files: 1, private: 0 }) }), ("ask-note", |s| s.asking = Some(app::Asking { ids: vec![s.active], files: 0, private: 0 })), ("menu-rows", |s| { let m = &mut s.set.menu; let mut r = std::mem::take(&mut m.top); r.push("-".into()); r.append(&mut m.rows); m.rows = r; s.cur_mut().doc.set_selection(0, 19); s.open_menu((300.0, 60.0), app::MenuKind::Editor) }), ("settings-menu", |s| { s.set.menu.rows.retain(|x| x != "Convert" && x != "Print" && x != "Open recent"); s.picked = Some("Search Google".into()); s.panel = Some(app::Panel::Menu) }),
            ("drag", |s| s.drag = Some(app::Dragging { id: s.notes[1].meta.id, by: 1.7 })), ("closed", |s| { s.notice = Some(app::Notice { text: "Closed 12 notes".into(), fixes: vec![("Undo", app::Fix::BringBack)], until: None }) }),
            ("pattern", |s| { s.find.open = true; s.find.replace = true; s.find.regex = true; s.find.q = rune::TextEdit::new("- \\[(.)\\]"); let n = s.cur().doc.text.len(); s.find.scope = Some((s.active, n / 3..n * 2 / 3, n)); s.refresh() }),
            ("history-delete", |s| { s.show_history(); s.doomed = s.closed.first().map(|m| m.id); }),
            ("window", |s| { s.set.on_top = true; s.set.opacity = 85; s.set.hotkey = desk::HOTKEYS[0].into(); s.panel = Some(app::Panel::Window) }),
            ("compact", |s| s.set.compact = true), ("compact-shelf", |s| { s.set.compact = true; s.set.shelf = true }),
            ("keys", |s| s.panel = Some(app::Panel::Keys)),
            ("about", |s| s.panel = Some(app::Panel::About)),
            ("settings-editor", |s| s.panel = Some(app::Panel::Editor)), ("settings-types", |s| { s.types = assoc::State::On; s.panel = Some(app::Panel::Types) }), ("settings-notes", |s| s.panel = Some(app::Panel::Notes)),
            ("split", |s| { let b = s.notes[2].meta.id; s.set.beside = Some(b); s.load_all() }),
            ("diff", |s| {
                let old = "service: web\nregion: ap-southeast-1\nreplicas: 2\n# scale later\nenv:\n  - LOG=debug\n  - PORT=80\n";
                let new = "service: web\nregion: ap-southeast-1\nreplicas: 3\nenv:\n  - LOG=info\n  - PORT=80\n  - CACHE=on\n";
                s.show_diff(("deploy.yaml, Monday", old), ("deploy.yaml", new), "deploy.yaml");
            }),
            ("goto", |s| s.goto = Some(rune::TextEdit::new("7"))),
            ("unsaved", |s| { s.cur_mut().meta.path = Some("C:/work/release.md".into()); s.cur_mut().meta.dirty = true; s.notes[2].temp = true }),
            ("theme", |s| { let p = s.themes_dir().join("My theme.json"); let i = s.notes[1].meta.id; s.active = i; s.load_all(); let t = s.themes.iter().find(|t| t.name == "Grey").cloned(); let n = s.cur_mut(); if let Some(t) = t { n.doc = rune::TextEdit::new(t.file("My theme")); } n.meta.path = Some(p); n.meta.name = None; n.meta.lang = Some("json".into()); s.recount(i) }),
            ("numbers", |s| { s.set.numbers = true; let b = s.notes[1].meta.id; s.active = b; s.load_all() }),
            ("empty", |s| { s.notes.truncate(1); s.cur_mut().doc = app::editor(String::new()); s.cur_mut().meta = store::Meta { id: s.active, ..Default::default() }; }),
        ],
        ..AppSpec::new("tPad", (960.0, 640.0), app::open, ui::view)
    };
    #[cfg(windows)] rune::set_app_icon_resource(1);
    #[cfg(target_os = "linux")] { let _ = rune::set_app_icon(include_bytes!("../../assets/tpad-128.png").to_vec()); }
    let mut app = rune::App::new(spec).app_id(os::ID).titlebar(Titlebar::new(ui::USUAL.bar))
        // Drawn on the processor: as quick as the graphics card here, for a third of the memory.
        .cpu_first(CpuFirst::Only)
        // Starts moving at once on a notch instead of easing in.
        .wheel_curve(rune::WheelCurve::FastStart)
        .on_placement(|s: &mut app::App, p, tx| {
            if p.minimized || p.full_screen { return false; }
            let now = Frame { at: p.position, size: p.content_size, scale: p.scale, max: p.maximized };
            s.remember_frame(now.or_restored(p.restore, s.set.frame), tx);
            false
        })
        .on_open_args(|s: &mut app::App, a, tx| s.open_args(a, tx))
        // Finder and Linux desktops hand files over this way.
        .on_open_files(|s: &mut app::App, files, tx| for f in files { s.open_path(f, tx) })
        .on_focus(|s, on, tx| { s.focused = on; if on { s.check_disk(tx) } else { s.drag = None; s.flush() } })
        .on_close(|s, _| s.finish()).on_quit(|s, _| s.finish());
    if !headless && let Some(f) = app::saved_frame() {
        // On the nearest screen when the one it was on is gone.
        app = app.offscreen_placement(rune::OffscreenPlacement::ClampToNearest).window_placement(WindowPlacement { position: f.at, content_position: f.at, content_size: f.size, scale: f.scale, maximized: f.max, ..WindowPlacement::default() });
    }
    app = desk::install(app);
    if os::MAC { app = menus::install(app); }
    app.run();
}

#[cfg(test)]
mod tests;
